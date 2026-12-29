use crate::engine::opendecider::batch::padded;
use mlx_rs::fast::{ScaledDotProductAttentionMask, layer_norm, rope, scaled_dot_product_attention};
use mlx_rs::nn::gelu;
use mlx_rs::ops::indexing::take_axis;
use mlx_rs::ops::{
    QuantizedMatmulOptions, add, concatenate, logical_and, matmul, multiply, quantized_matmul,
    select, split_equal,
};
use mlx_rs::{Array, Dtype};
use std::collections::HashMap;
use std::error::Error;
use std::path::Path;

struct Quantized {
    packed: Array,
    scales: Array,
    biases: Array,
}

struct Dense {
    weight: Array,
    bias: Array,
}

struct Layer {
    attn_norm: Option<Array>,
    qkv: Quantized,
    out: Quantized,
    mlp_norm: Array,
    up: Quantized,
    down: Quantized,
}

pub struct Model {
    embeddings: Array,
    embeddings_norm: Array,
    layers: Vec<Layer>,
    final_norm: Array,
    head_dense: Dense,
    head_norm: Dense,
    head_out: Dense,
}

fn tensor(
    weights: &mut HashMap<String, Array>,
    name: &str,
) -> Result<Array, Box<dyn Error + Send + Sync>> {
    weights.remove(name).ok_or_else(|| format!("model.safetensors has no '{name}'").into())
}

fn quantized(
    weights: &mut HashMap<String, Array>,
    prefix: &str,
) -> Result<Quantized, Box<dyn Error + Send + Sync>> {
    Ok(Quantized {
        packed: tensor(weights, &format!("{prefix}.weight.packed"))?,
        scales: tensor(weights, &format!("{prefix}.weight.scales"))?,
        biases: tensor(weights, &format!("{prefix}.weight.biases"))?,
    })
}

fn dense(
    weights: &mut HashMap<String, Array>,
    prefix: &str,
) -> Result<Dense, Box<dyn Error + Send + Sync>> {
    Ok(Dense {
        weight: tensor(weights, &format!("{prefix}.weight"))?,
        bias: tensor(weights, &format!("{prefix}.bias"))?,
    })
}

fn normalize(
    x: &Array,
    weight: &Array,
    bias: Option<&Array>,
) -> Result<Array, Box<dyn Error + Send + Sync>> {
    Ok(layer_norm(x, weight, bias, 1e-5)?)
}

impl Dense {
    fn apply(&self, x: &Array) -> Result<Array, Box<dyn Error + Send + Sync>> {
        Ok(add(matmul(x, self.weight.t())?, &self.bias)?)
    }
}

impl Quantized {
    fn apply(&self, x: &Array) -> Result<Array, Box<dyn Error + Send + Sync>> {
        let options = QuantizedMatmulOptions {
            group_size: Some(64),
            bits: Some(8),
            transpose: true,
            ..Default::default()
        };
        Ok(quantized_matmul(x, &self.packed, &self.scales, &self.biases, options)?)
    }
}

impl Model {
    pub fn load(base_path: &Path) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let mut weights = Array::load_safetensors(base_path.join("model.safetensors"))?;
        let embedding_parts = (0..)
            .map_while(|part| {
                weights.remove(&format!("embeddings.tok_embeddings.weight.part{part}"))
            })
            .collect::<Vec<_>>();
        for weight in weights.values_mut().filter(|weight| weight.dtype() == Dtype::Bfloat16) {
            *weight = weight.as_dtype(Dtype::Float32)?;
        }
        let layer_count = 28;
        let mut layers = Vec::with_capacity(layer_count);
        for index in 0..layer_count {
            let prefix = format!("layers.{index}");
            let attn_norm = match index {
                0 => None,
                _ => Some(tensor(&mut weights, &format!("{prefix}.attn_norm.weight"))?),
            };
            layers.push(Layer {
                attn_norm,
                qkv: quantized(&mut weights, &format!("{prefix}.attn.Wqkv"))?,
                out: quantized(&mut weights, &format!("{prefix}.attn.Wo"))?,
                mlp_norm: tensor(&mut weights, &format!("{prefix}.mlp_norm.weight"))?,
                up: quantized(&mut weights, &format!("{prefix}.mlp.Wi"))?,
                down: quantized(&mut weights, &format!("{prefix}.mlp.Wo"))?,
            });
        }
        Ok(Self {
            embeddings: concatenate(&embedding_parts, 0)?,
            embeddings_norm: tensor(&mut weights, "embeddings.norm.weight")?,
            layers,
            final_norm: tensor(&mut weights, "final_norm.weight")?,
            head_dense: dense(&mut weights, "head.0")?,
            head_norm: dense(&mut weights, "head.2")?,
            head_out: dense(&mut weights, "head.3")?,
        })
    }

    pub fn mask_logits(
        &self,
        batch: &[Vec<u32>],
        pad_id: u32,
        mask_id: u32,
    ) -> Result<Vec<f32>, Box<dyn Error + Send + Sync>> {
        let rows = batch.len() as i32;
        let (width, ids) = padded(batch, pad_id);
        let valid: Vec<bool> =
            batch.iter().flat_map(|row| (0..width).map(move |column| column < row.len())).collect();
        let half_window = 64;
        let band: Vec<bool> = (0..width)
            .flat_map(|row| (0..width).map(move |column| row.abs_diff(column) <= half_window))
            .collect();
        let width = width as i32;
        let valid = Array::from_slice(&valid, &[rows, 1, 1, width]);
        let band = Array::from_slice(&band, &[1, 1, width, width]);
        let (visible, hidden) = (Array::from(0f32), Array::from(f32::MIN));
        let global_mask = select(&valid, &visible, &hidden)?;
        let local_mask = select(&logical_and(&valid, &band)?, &visible, &hidden)?;

        let ids_array = Array::from_slice(&ids, &[rows, width]);
        let mut x = take_axis(&self.embeddings, &ids_array, 0)?.as_dtype(Dtype::Float32)?;
        x = normalize(&x, &self.embeddings_norm, None)?;
        for (index, layer) in self.layers.iter().enumerate() {
            let is_global = index % 3 == 0;
            let mask = if is_global { &global_mask } else { &local_mask };
            let attended = match &layer.attn_norm {
                Some(weight) => normalize(&x, weight, None)?,
                None => x.clone(),
            };
            x = add(&x, self.attention(layer, &attended, mask)?)?;
            let normed = normalize(&x, &layer.mlp_norm, None)?;
            let halves = split_equal(layer.up.apply(&normed)?, 2, -1)?;
            let activated = multiply(gelu(&halves[0])?, &halves[1])?;
            x = add(&x, layer.down.apply(&activated)?)?;
        }
        x = normalize(&x, &self.final_norm, None)?;

        let positions: Vec<i32> = (0..)
            .zip(&ids)
            .filter(|(_, id)| **id == mask_id)
            .map(|(position, _)| position)
            .collect();
        let positions = Array::from_slice(&positions, &[positions.len() as i32]);
        let marked = take_axis(&x.reshape(&[rows * width, -1])?, positions, 0)?;
        let activated = gelu(self.head_dense.apply(&marked)?)?;
        let head_norm = &self.head_norm;
        let normed = normalize(&activated, &head_norm.weight, Some(&head_norm.bias))?;
        let logits = self.head_out.apply(&normed)?;
        logits.eval()?;
        Ok(logits.as_slice::<f32>().to_vec())
    }

    fn attention(
        &self,
        layer: &Layer,
        x: &Array,
        mask: &Array,
    ) -> Result<Array, Box<dyn Error + Send + Sync>> {
        let (rows, width) = (x.shape()[0], x.shape()[1]);
        let head_count = 16;
        let heads = |part: &Array| -> Result<Array, Box<dyn Error + Send + Sync>> {
            let split = part.reshape(&[rows, width, head_count, -1])?;
            Ok(split.transpose_axes(&[0, 2, 1, 3])?)
        };
        let parts = split_equal(layer.qkv.apply(x)?, 3, -1)?;
        let head_dim = heads(&parts[0])?.shape()[3];
        let rotate = |part: &Array| -> Result<Array, Box<dyn Error + Send + Sync>> {
            Ok(rope(heads(part)?, head_dim, false, 160000.0, 1.0, 0, None)?)
        };
        let attended = scaled_dot_product_attention(
            rotate(&parts[0])?,
            rotate(&parts[1])?,
            heads(&parts[2])?,
            (head_dim as f32).powf(-0.5),
            ScaledDotProductAttentionMask::Array(mask),
            None,
        )?;
        let merged = attended.transpose_axes(&[0, 2, 1, 3])?.reshape(&[rows, width, -1])?;
        layer.out.apply(&merged)
    }
}

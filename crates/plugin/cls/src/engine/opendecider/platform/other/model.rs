use crate::engine::opendecider::batch::padded;
use ort::environment::Environment;
use ort::session::{Session, SessionInputValue};
use ort::value::Tensor;
use std::error::Error;
use std::path::Path;
use std::sync::{LazyLock, Mutex};

pub struct Model(Mutex<Session>);

impl Model {
    pub fn load(base_path: &Path) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let path = base_path.join("model.onnx");
        static ENVIRONMENT: LazyLock<Result<Environment, String>> =
            LazyLock::new(|| ort::init().build().map_err(|error| error.to_string()));
        let environment = ENVIRONMENT.as_ref().map_err(String::as_str)?;
        let session = Session::builder(environment)
            .and_then(|mut builder| builder.commit_from_file(&path))
            .map_err(|error| format!("{}: {error}", path.display()))?;
        Ok(Self(Mutex::new(session)))
    }

    pub fn mask_logits(
        &self,
        batch: &[Vec<u32>],
        pad_id: u32,
        mask_id: u32,
    ) -> Result<Vec<f32>, Box<dyn Error + Send + Sync>> {
        let (width, ids) = padded(batch, pad_id);
        let shape = [batch.len(), width];
        let input_ids: Vec<i64> = ids.iter().map(|&id| i64::from(id)).collect();
        let attention_mask: Vec<i64> = batch
            .iter()
            .flat_map(|row| (0..width).map(move |column| i64::from(column < row.len())))
            .collect();
        let inputs: Vec<(&str, SessionInputValue<'_>)> = vec![
            ("input_ids", Tensor::from_array((shape, input_ids))?.into()),
            ("attention_mask", Tensor::from_array((shape, attention_mask))?.into()),
        ];
        let mut session = self.0.lock().map_err(|_| "ONNX session lock poisoned")?;
        let outputs = session.run(inputs)?;
        let logits = outputs
            .get("logits")
            .ok_or("model.onnx has no 'logits' output")?
            .try_extract_tensor::<f32>()?
            .1;
        Ok(ids
            .iter()
            .zip(logits)
            .filter(|(id, _)| **id == mask_id)
            .map(|(_, logit)| *logit)
            .collect())
    }
}

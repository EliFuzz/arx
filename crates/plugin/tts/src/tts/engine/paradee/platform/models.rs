use crate::tts::engine::paradee::platform::Model;
use std::error::Error;
use std::path::Path;

pub enum Tensor<Integer, Float> {
    Int32(Integer),
    Float32(Float),
}

pub type ModelInput<'a> = (&'a str, &'a [usize], Tensor<&'a [i32], &'a [f32]>);
pub type ModelOutput<'a> = (&'a str, Tensor<&'a mut Vec<i32>, &'a mut Vec<f32>>);

pub struct Models {
    pub synthesis: Model,
    pub symbols: Model,
}

impl Models {
    pub fn load(directory: &Path) -> Result<Self, Box<dyn Error + Send + Sync>> {
        Ok(Self {
            synthesis: Model::load(directory, "paradee")?,
            symbols: Model::load(directory, "g2p")?,
        })
    }
}

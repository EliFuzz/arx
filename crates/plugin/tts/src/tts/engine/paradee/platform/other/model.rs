use crate::tts::engine::paradee::platform::models::{ModelInput, ModelOutput, Tensor};
use ort::environment::Environment;
use ort::session::{Session, SessionInputValue};
use ort::value::{Tensor as OrtTensor, TensorElementType, TensorRef};
use std::error::Error;
use std::path::Path;
use std::sync::{LazyLock, Mutex};

pub struct Model(Mutex<Session>);

impl Model {
    pub fn load(directory: &Path, name: &str) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let path = directory.join(format!("{name}.onnx"));
        static ENVIRONMENT: LazyLock<Result<Environment, String>> =
            LazyLock::new(|| ort::init().build().map_err(|error| error.to_string()));
        let environment = ENVIRONMENT.as_ref().map_err(String::as_str)?;
        let session = Session::builder(environment)
            .and_then(|mut builder| builder.commit_from_file(&path))
            .map_err(|error| format!("{}: {error}", path.display()))?;
        Ok(Self(Mutex::new(session)))
    }

    pub fn predict(
        &self,
        inputs: &[ModelInput<'_>],
        (name, destination): ModelOutput<'_>,
    ) -> Result<(), Box<dyn Error + Send + Sync>> {
        let mut session = self.0.lock().map_err(|_| "ONNX session lock poisoned")?;
        let inputs = inputs
            .iter()
            .map(|(name, shape, values)| {
                let input_type = session
                    .inputs()
                    .iter()
                    .find(|input| input.name() == *name)
                    .and_then(|input| input.dtype().tensor_type());
                let value = match (values, input_type) {
                    (Tensor::Int32(values), Some(TensorElementType::Int64)) => {
                        let values: Vec<_> = values.iter().copied().map(i64::from).collect();
                        OrtTensor::from_array((*shape, values))?.into()
                    }
                    (Tensor::Int32(values), Some(TensorElementType::Bool)) => {
                        let values: Vec<_> = values.iter().map(|&value| value != 0).collect();
                        OrtTensor::from_array((*shape, values))?.into()
                    }
                    (Tensor::Int32(values), _) => {
                        TensorRef::from_array_view((*shape, *values))?.into()
                    }
                    (Tensor::Float32(values), _) => {
                        TensorRef::from_array_view((*shape, *values))?.into()
                    }
                };
                Ok((*name, value))
            })
            .collect::<ort::Result<Vec<(_, SessionInputValue<'_>)>>>()?;
        let outputs = session.run(inputs)?;
        let output = outputs.get(name).ok_or_else(|| format!("missing model output '{name}'"))?;
        match destination {
            Tensor::Int32(values)
                if output.dtype().tensor_type() == Some(TensorElementType::Int64) =>
            {
                *values = output
                    .try_extract_tensor::<i64>()?
                    .1
                    .iter()
                    .copied()
                    .map(i32::try_from)
                    .collect::<Result<_, _>>()?;
            }
            Tensor::Int32(values) => *values = output.try_extract_tensor::<i32>()?.1.to_vec(),
            Tensor::Float32(values) => *values = output.try_extract_tensor::<f32>()?.1.to_vec(),
        }
        Ok(())
    }
}

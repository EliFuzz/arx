use crate::asr::asr_engine::engine::AsrEngine;
use crate::asr::asr_engine::phonon::platform::macos::transcriber::PhononAsr;
use std::error::Error;
use std::path::Path;

pub fn create_engine(model_dir: &Path) -> Result<Box<dyn AsrEngine>, Box<dyn Error + Send + Sync>> {
    Ok(Box::new(PhononAsr::new(model_dir)))
}

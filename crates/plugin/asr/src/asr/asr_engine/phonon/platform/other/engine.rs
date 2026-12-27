use crate::asr::asr_engine::engine::AsrEngine;
use std::error::Error;
use std::path::Path;

pub fn create_engine(_: &Path) -> Result<Box<dyn AsrEngine>, Box<dyn Error + Send + Sync>> {
    Err("Phonon is not supported on this platform".into())
}

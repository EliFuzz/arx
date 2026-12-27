use crate::asr::asr_engine::engine::AsrEngine;
use crate::asr::asr_engine::phonon_nano::platform::PhononNanoRuntime;
use std::error::Error;
use std::num::NonZeroUsize;
use std::path::Path;

pub fn create_engine(model_dir: &Path) -> Result<Box<dyn AsrEngine>, Box<dyn Error + Send + Sync>> {
    let model_dir = model_dir.canonicalize()?;
    let weights = model_dir.join("phonon_nano.fmn");
    let tokenizer = model_dir.join("tokenizer.model");
    Ok(Box::new(PhononNanoRuntime::load(&model_dir, &weights, &tokenizer)?))
}

impl AsrEngine for PhononNanoRuntime {
    fn max_chunk_samples(&self) -> NonZeroUsize {
        NonZeroUsize::MAX
    }

    fn transcribe_chunk(&mut self, audio: &[f32]) -> String {
        self.transcribe(audio, 5).unwrap_or_else(|error| {
            eprintln!("Phonon Nano transcription failed: {error}");
            String::new()
        })
    }
}

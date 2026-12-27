use crate::asr::asr_engine::engine::AsrEngine;
use std::num::NonZeroUsize;

pub(in crate::asr) struct Engine {
    engine: Box<dyn AsrEngine>,
}

impl Engine {
    pub(in crate::asr) fn new(engine: Box<dyn AsrEngine>) -> Self {
        Self { engine }
    }

    pub(in crate::asr) fn max_chunk_samples(&self) -> NonZeroUsize {
        self.engine.max_chunk_samples()
    }

    pub(in crate::asr) fn transcribe(&mut self, audio: &[f32]) -> String {
        if audio.is_empty() {
            return String::new();
        }
        let max = self.engine.max_chunk_samples().get();
        if audio.len() <= max {
            return self.engine.transcribe_chunk(audio);
        }
        audio
            .chunks(max)
            .map(|c| self.engine.transcribe_chunk(c))
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    }
}

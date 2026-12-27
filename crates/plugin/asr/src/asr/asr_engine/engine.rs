use std::num::NonZeroUsize;

pub trait AsrEngine: Send {
    fn max_chunk_samples(&self) -> NonZeroUsize;
    fn transcribe_chunk(&mut self, audio: &[f32]) -> String;
}

use std::num::NonZeroUsize;

pub trait VoiceActivityDetector: Send {
    fn chunk_samples(&self) -> NonZeroUsize;
    fn process(&mut self, audio: &[f32]) -> VadStatus;
    fn reset(&mut self);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VadStatus {
    Speech,
    Silence,
}

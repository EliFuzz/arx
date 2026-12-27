pub(in crate::asr) mod engine;
pub(in crate::asr) mod model;

pub(crate) mod settings;

#[cfg(feature = "plugin-asr_phonon")]
mod phonon;
#[cfg(feature = "plugin-asr_phonon_nano")]
mod phonon_nano;
#[cfg(feature = "plugin-asr_whistle")]
mod whistle;

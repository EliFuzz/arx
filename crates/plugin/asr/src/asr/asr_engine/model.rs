use crate::asr::asr_engine::engine::AsrEngine;
#[cfg(feature = "plugin-asr_phonon")]
use crate::asr::asr_engine::phonon;
#[cfg(feature = "plugin-asr_phonon_nano")]
use crate::asr::asr_engine::phonon_nano;
use crate::asr::asr_engine::settings::ModelId;
#[cfg(feature = "plugin-asr_whistle")]
use crate::asr::asr_engine::whistle;
use std::error::Error;
use std::path::Path;

pub fn create_engine(
    model_id: ModelId,
    base_path: &Path,
) -> Result<Box<dyn AsrEngine>, Box<dyn Error + Send + Sync>> {
    match model_id {
        #[cfg(feature = "plugin-asr_phonon")]
        ModelId::Phonon => phonon::create_engine(base_path),
        #[cfg(feature = "plugin-asr_phonon_nano")]
        ModelId::PhononNano => phonon_nano::create_engine(base_path),
        #[cfg(feature = "plugin-asr_whistle")]
        ModelId::Whistle => whistle::create_engine(base_path),
    }
}

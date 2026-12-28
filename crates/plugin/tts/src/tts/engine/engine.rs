#[cfg(feature = "plugin-tts_neutts")]
use crate::tts::engine::neutts::NeuTts;
#[cfg(feature = "plugin-tts_paradee")]
use crate::tts::engine::paradee::ParadeeTts;
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::path::Path;

pub trait Tts {
    fn languages(&self) -> Vec<Language>;
    fn change_voice(
        &mut self,
        language: &Language,
        voice: &str,
    ) -> Result<(), Box<dyn Error + Send + Sync>>;
    fn speak(&mut self, text: &str) -> Result<SpeechResponse, Box<dyn Error + Send + Sync>>;
    fn close(&mut self) -> Result<(), Box<dyn Error + Send + Sync>>;
}

pub struct SpeechResponse {
    pub audio_chunk: Box<dyn Iterator<Item = Result<Vec<u8>, Box<dyn Error + Send + Sync>>> + Send>,
    pub is_final: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Config {
    pub languages: Vec<Language>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Language {
    pub locale: String,
    pub voices: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TtsEngine {
    #[cfg(feature = "plugin-tts_paradee")]
    Paradee,
    #[cfg(feature = "plugin-tts_neutts")]
    NeuTts,
}

impl TtsEngine {
    pub fn all() -> &'static [TtsEngine] {
        &[
            #[cfg(feature = "plugin-tts_paradee")]
            TtsEngine::Paradee,
            #[cfg(feature = "plugin-tts_neutts")]
            TtsEngine::NeuTts,
        ]
    }

    pub fn name(&self) -> &'static str {
        match *self {
            #[cfg(feature = "plugin-tts_paradee")]
            TtsEngine::Paradee => "Paradee (ML)",
            #[cfg(feature = "plugin-tts_neutts")]
            TtsEngine::NeuTts => "NeuTTS (ML)",
        }
    }

    pub fn create(
        self,
        _base_path: &Path,
    ) -> Option<Result<Box<dyn Tts>, Box<dyn Error + Send + Sync>>> {
        match self {
            #[cfg(feature = "plugin-tts_paradee")]
            TtsEngine::Paradee => {
                Some(ParadeeTts::new(_base_path).map(|engine| Box::new(engine) as Box<dyn Tts>))
            }
            #[cfg(feature = "plugin-tts_neutts")]
            TtsEngine::NeuTts => {
                Some(NeuTts::new(_base_path).map(|engine| Box::new(engine) as Box<dyn Tts>))
            }
        }
    }
}

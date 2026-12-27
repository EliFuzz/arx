use serde::{Deserialize, Serialize};
use serde_json::{from_slice, to_vec_pretty};
use std::error::Error;
use std::fs::{create_dir_all, read, write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelId {
    #[cfg(feature = "plugin-asr_phonon")]
    Phonon,
    #[cfg(feature = "plugin-asr_phonon_nano")]
    PhononNano,
    #[cfg(feature = "plugin-asr_whistle")]
    Whistle,
}

impl ModelId {
    pub fn all() -> &'static [Self] {
        &[
            #[cfg(feature = "plugin-asr_phonon")]
            Self::Phonon,
            #[cfg(feature = "plugin-asr_phonon_nano")]
            Self::PhononNano,
            #[cfg(feature = "plugin-asr_whistle")]
            Self::Whistle,
        ]
    }

    pub fn name(self) -> &'static str {
        match self {
            #[cfg(feature = "plugin-asr_phonon")]
            Self::Phonon => "Phonon (EN)",
            #[cfg(feature = "plugin-asr_phonon_nano")]
            Self::PhononNano => "Phonon Nano (EN)",
            #[cfg(feature = "plugin-asr_whistle")]
            Self::Whistle => "Whistle (EN)",
        }
    }
}

#[derive(Deserialize, Serialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    PushToTalk,
    ToggleToTalk,
}

static SETTINGS_PATH: OnceLock<PathBuf> = OnceLock::new();

#[derive(Deserialize, Serialize, Clone, Default)]
pub struct Settings {
    pub model: Option<ModelId>,
    pub mode: Option<Mode>,
    pub language: Option<String>,
    pub input_device: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shortcut: Option<Vec<String>>,
}

impl Settings {
    pub fn new(base_path: &Path) -> Result<(), Box<dyn Error + Send + Sync>> {
        create_dir_all(base_path)?;
        SETTINGS_PATH.get_or_init(|| base_path.join("settings.json"));
        Ok(())
    }

    pub fn load() -> Result<Self, Box<dyn Error + Send + Sync>> {
        match read(Self::path()?) {
            Ok(bytes) => Ok(from_slice(&bytes)?),
            Err(error) => Err(error.into()),
        }
    }

    pub fn save(settings: &Settings) -> Result<(), Box<dyn Error + Send + Sync>> {
        write(Self::path()?, to_vec_pretty(settings)?)?;
        Ok(())
    }

    fn path() -> Result<&'static Path, Box<dyn Error + Send + Sync>> {
        SETTINGS_PATH
            .get()
            .map(PathBuf::as_path)
            .ok_or_else(|| "Failed to get settings path".into())
    }
}

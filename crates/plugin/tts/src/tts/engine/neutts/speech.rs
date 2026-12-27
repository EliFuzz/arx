use crate::tts::engine::neutts::locale::Locale;
use crate::tts::engine::neutts::model::{Model, Voice};
use crate::tts::engine::utterance::{pcm16, split_sentences};
use crate::{SpeechResponse, Tts};
use serde::{Deserialize, Serialize};
use serde_json::{from_slice, from_value, to_value};
use std::collections::HashMap;
use std::error::Error;
use std::fs::read;
use std::mem::take;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Deserialize, Serialize)]
struct Language {
    locale: Locale,
    voices: Vec<String>,
}

#[derive(Deserialize)]
struct Config {
    languages: Vec<Language>,
    transcripts: HashMap<String, String>,
}

pub struct NeuTts {
    directory: PathBuf,
    config: Config,
    model: Arc<Model>,
    voice: Arc<Voice>,
    stopped: Arc<AtomicBool>,
}

fn load_voice(
    config: &Config,
    model: &Arc<Model>,
    directory: &Path,
    locale: Locale,
    name: &str,
) -> Result<Arc<Voice>, Box<dyn Error + Send + Sync>> {
    let transcript = config.transcripts.get(name).ok_or("Failed to get transcripts")?;
    let language = to_value(locale).and_then(from_value::<String>)?;
    Voice::open(model, &directory.join(format!("voices/{name}.mtv")), transcript, &language)
        .map(Arc::new)
}

impl NeuTts {
    pub fn new(base_path: &Path) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let directory = base_path.join("models/tts/neutts");
        let path = directory.join("config.json");
        let bytes = read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        let config: Config =
            from_slice(&bytes).map_err(|error| format!("{}: {error}", path.display()))?;
        let (locale, name) = config
            .languages
            .iter()
            .find_map(|language| language.voices.first().map(|name| (language.locale, name)))
            .ok_or("config.json lists no voices")?;
        let model = Model::open(
            &directory.join("neutts-backbone-q8_0.gguf"),
            &directory.join("neutts-decoder-q8_0.gguf"),
            &directory.join("neutts-data"),
        )?;
        let voice = load_voice(&config, &model, &directory, locale, name)?;
        Ok(Self { directory, config, model, voice, stopped: Arc::default() })
    }
}

impl Tts for NeuTts {
    fn languages(&self) -> Vec<crate::Language> {
        to_value(&self.config.languages).and_then(from_value).unwrap_or_default()
    }

    fn change_voice(
        &mut self,
        language: &crate::Language,
        name: &str,
    ) -> Result<(), Box<dyn Error + Send + Sync>> {
        let locale: Locale = from_value(language.locale.clone().into())?;
        if !self
            .config
            .languages
            .iter()
            .any(|group| group.locale == locale && group.voices.iter().any(|voice| voice == name))
        {
            return Err(format!("voice '{name}' does not speak this language").into());
        }
        self.voice = load_voice(&self.config, &self.model, &self.directory, locale, name)?;
        Ok(())
    }

    fn speak(&mut self, text: &str) -> Result<SpeechResponse, Box<dyn Error + Send + Sync>> {
        let voice = self.voice.clone();
        let stopped = self.stopped.clone();
        let audio = split_sentences(text).into_iter().map_while(move |sentence| {
            let live = || !stopped.load(Ordering::Relaxed);
            live()
                .then(|| voice.synthesize(&sentence, 0).map(|samples| pcm16(&samples)))
                .filter(|_| live())
        });
        Ok(SpeechResponse { audio_chunk: Box::new(audio), is_final: true })
    }

    fn close(&mut self) -> Result<(), Box<dyn Error + Send + Sync>> {
        take(&mut self.stopped).store(true, Ordering::Relaxed);
        Ok(())
    }
}

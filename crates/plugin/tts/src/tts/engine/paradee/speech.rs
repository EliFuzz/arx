use crate::tts::engine::paradee::g2p::G2p;
use crate::tts::engine::paradee::locale::Locale;
use crate::tts::engine::paradee::misaki::{Lexicon, Misaki};
use crate::tts::engine::paradee::platform::models::{Models, Tensor};
use crate::tts::engine::utterance::{pcm16, split_sentences};
use crate::{SpeechResponse, Tts};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{from_slice, from_value, to_value};
use std::collections::HashMap;
use std::error::Error;
use std::fs::read;
use std::mem::take;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use text_processing_rs::{NormalizeOptions, tn_normalize_sentence_lang_with_options};

#[derive(Deserialize, Serialize)]
struct Language {
    locale: Locale,
    voices: Vec<String>,
}

#[derive(Deserialize)]
struct Config {
    max_phonemes: usize,
    voices: Vec<String>,
    languages: HashMap<String, Locale>,
    vocab: HashMap<char, i32>,
}

struct Runtime {
    models: Models,
    config: Config,
    g2p: G2p,
}

struct Speaker {
    runtime: Arc<Runtime>,
    lexicon: Option<Lexicon>,
    locale: Locale,
    voice: i32,
}

pub struct ParadeeTts {
    directory: PathBuf,
    speaker: Arc<Speaker>,
    stopped: Arc<AtomicBool>,
}

fn load_json<T: DeserializeOwned>(path: &Path) -> Result<T, Box<dyn Error + Send + Sync>> {
    let bytes = read(path).map_err(|error| format!("{}: {error}", path.display()))?;
    from_slice(&bytes).map_err(|error| format!("{}: {error}", path.display()).into())
}

impl Speaker {
    fn new(
        directory: &Path,
        runtime: Arc<Runtime>,
        name: &str,
    ) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let Config { voices, languages, vocab, .. } = &runtime.config;
        let voice = voices
            .iter()
            .position(|voice| voice == name)
            .ok_or_else(|| format!("unknown voice '{name}'"))? as i32;
        let locale =
            *languages.get(name).ok_or_else(|| format!("voice '{name}' has no language"))?;
        let file = match locale {
            Locale::EnUs => Some("lexicon_en-us.json"),
            Locale::EnGb => Some("lexicon_en-gb.json"),
            _ => None,
        };
        let mut lexicon: Option<Lexicon> =
            file.map(|file| load_json(&directory.join(file))).transpose()?;
        if let Some(lexicon) = &mut lexicon {
            lexicon.retain_vocab(vocab);
        }
        Ok(Self { runtime, lexicon, locale, voice })
    }

    fn tokens(&self, sentence: &str) -> Result<Vec<Vec<i32>>, Box<dyn Error + Send + Sync>> {
        let Runtime { models, config, g2p } = &*self.runtime;
        let phonemes = match &self.lexicon {
            Some(lexicon) => {
                let misaki =
                    Misaki { lexicon, vocab: &config.vocab, g2p, models, locale: self.locale };
                misaki
                    .phonemize(&tn_normalize_sentence_lang_with_options(
                        sentence,
                        "en",
                        NormalizeOptions::new().with_roman_enumerators(true),
                    ))?
                    .replace('ɾ', "T")
                    .replace('ʔ', "t")
            }
            None => g2p.phonemize(sentence, self.locale, models)?,
        };
        let ids: Vec<i32> =
            phonemes.chars().filter_map(|c| config.vocab.get(&c).copied()).collect();
        let boundaries: Vec<i32> =
            " ,.;:!?…—/".chars().filter_map(|c| config.vocab.get(&c).copied()).collect();
        let mut rest = ids.as_slice();
        let mut chunks = Vec::new();
        while !rest.is_empty() {
            let window = &rest[..rest.len().min(config.max_phonemes)];
            let end = window
                .iter()
                .rposition(|id| boundaries.contains(id))
                .filter(|_| window.len() < rest.len())
                .map_or(window.len(), |index| index + 1);
            let (chunk, tail) = rest.split_at(end);
            chunks.push([&[0], chunk, &[0]].concat());
            rest = tail;
        }
        Ok(chunks)
    }

    fn render(&self, ids: &[i32]) -> Result<Vec<u8>, Box<dyn Error + Send + Sync>> {
        let mut audio = Vec::new();
        self.runtime.models.synthesis.predict(
            &[
                ("input_ids", &[1, ids.len()], Tensor::Int32(ids)),
                ("speed", &[1][..], Tensor::Float32(&[1.0])),
                ("voice", &[1][..], Tensor::Int32(&[self.voice])),
            ],
            ("waveform", Tensor::Float32(&mut audio)),
        )?;
        Ok(pcm16(&audio))
    }
}

impl ParadeeTts {
    pub fn new(base_path: &Path) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let directory = base_path.join("models/tts/paradee");
        let config: Config = load_json(&directory.join("config.json"))?;
        let mut g2p: G2p = load_json(&directory.join("g2p.json"))?;
        g2p.lowercase_english();
        let voice = config.voices.first().ok_or("config.json lists no voices")?.clone();
        let runtime = Arc::new(Runtime { models: Models::load(&directory)?, config, g2p });
        let speaker = Arc::new(Speaker::new(&directory, runtime, &voice)?);
        Ok(Self { directory, speaker, stopped: Arc::default() })
    }
}

impl Tts for ParadeeTts {
    fn languages(&self) -> Vec<crate::Language> {
        let config = &self.speaker.runtime.config;
        let mut languages: Vec<Language> = Vec::new();
        for name in &config.voices {
            let Some(&locale) = config.languages.get(name) else {
                continue;
            };
            let voice = name.clone();
            match languages.iter_mut().find(|group| group.locale == locale) {
                Some(group) => group.voices.push(voice),
                None => languages.push(Language { locale, voices: vec![voice] }),
            }
        }
        to_value(languages).and_then(from_value).unwrap_or_default()
    }

    fn change_voice(
        &mut self,
        language: &crate::Language,
        voice: &str,
    ) -> Result<(), Box<dyn Error + Send + Sync>> {
        let runtime = self.speaker.runtime.clone();
        let speaker = Speaker::new(&self.directory, runtime, voice)?;
        if to_value(speaker.locale)? != language.locale.as_str() {
            return Err(format!("voice '{voice}' does not speak this language").into());
        }
        self.speaker = Arc::new(speaker);
        Ok(())
    }

    fn speak(&mut self, text: &str) -> Result<SpeechResponse, Box<dyn Error + Send + Sync>> {
        let speaker = self.speaker.clone();
        let tokenizer = speaker.clone();
        let stopped = self.stopped.clone();
        let sentences = split_sentences(text);
        let audio = sentences
            .into_iter()
            .flat_map(move |sentence| match tokenizer.tokens(&sentence) {
                Ok(chunks) => chunks.into_iter().map(Ok).collect(),
                Err(error) => vec![Err(error)],
            })
            .map_while(move |ids| {
                let live = || !stopped.load(Ordering::Relaxed);
                live().then(|| ids.and_then(|ids| speaker.render(&ids))).filter(|_| live())
            });
        Ok(SpeechResponse { audio_chunk: Box::new(audio), is_final: true })
    }

    fn close(&mut self) -> Result<(), Box<dyn Error + Send + Sync>> {
        take(&mut self.stopped).store(true, Ordering::Relaxed);
        Ok(())
    }
}

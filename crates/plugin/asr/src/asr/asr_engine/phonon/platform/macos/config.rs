use crate::asr::asr_engine::phonon::platform::macos::model_io::multi_array_i32_ptr;
use crate::asr::platform::macos::coreml;
use objc2::rc::Retained;
use objc2_core_ml::{MLComputeUnits, MLModel, MLMultiArray, MLMultiArrayDataType};
use serde_json::{Value, from_str};
use std::collections::HashMap;
use std::num::NonZeroUsize;
use std::path::Path;

pub(in crate::asr::asr_engine::phonon::platform::macos) const DURATION_BINS: [usize; 5] =
    [0, 1, 2, 3, 4];
pub(in crate::asr::asr_engine::phonon::platform::macos) const BUNDLE_NAMES: [&str; 4] =
    ["preprocessor.mlmodelc", "encoder.mlmodelc", "decoder.mlmodelc", "joint_decision.mlmodelc"];

#[derive(Clone, Copy)]

pub(in crate::asr::asr_engine::phonon::platform::macos) struct PhononConfig {
    pub encoder_hidden: usize,
    pub decoder_hidden: usize,
    pub decoder_layers: usize,
    pub max_audio_samples: NonZeroUsize,
    pub min_audio_samples: usize,
    pub max_encoder_frames: usize,
    pub blank_id: i32,
    pub encoder_output_name: &'static str,
    pub encoder_length_name: &'static str,
    pub encoder_mel_input_name: &'static str,
    pub encoder_length_input_name: &'static str,
}

impl PhononConfig {
    pub fn new() -> Self {
        Self {
            encoder_hidden: 1024,
            decoder_hidden: 640,
            decoder_layers: 2,
            max_audio_samples: NonZeroUsize::new(240_000).unwrap(),
            min_audio_samples: 16_000,
            max_encoder_frames: 188,
            blank_id: 1024,
            encoder_output_name: "encoder",
            encoder_length_name: "encoder_length",
            encoder_mel_input_name: "mel",
            encoder_length_input_name: "mel_length",
        }
    }
}

struct UnsafeSend<T>(T);
unsafe impl<T> Send for UnsafeSend<T> {}

pub(in crate::asr::asr_engine::phonon::platform::macos) struct AsrModels {
    pub(in crate::asr::asr_engine::phonon::platform::macos) preprocessor: Retained<MLModel>,
    pub(in crate::asr::asr_engine::phonon::platform::macos) encoder: Retained<MLModel>,
    pub(in crate::asr::asr_engine::phonon::platform::macos) decoder: Retained<MLModel>,
    pub(in crate::asr::asr_engine::phonon::platform::macos) joint: Retained<MLModel>,
}

pub(in crate::asr::asr_engine::phonon::platform::macos) fn load_models(
    model_dir: &Path,
) -> AsrModels {
    let (preprocessor, encoder, decoder, joint) = std::thread::scope(|s| {
        let mut it = BUNDLE_NAMES
            .iter()
            .map(|name| {
                s.spawn(move || {
                    UnsafeSend(coreml::load_model(&model_dir.join(name), MLComputeUnits::All))
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .map(|h| h.join().unwrap().0);
        (it.next().unwrap(), it.next().unwrap(), it.next().unwrap(), it.next().unwrap())
    });
    AsrModels { preprocessor, encoder, decoder, joint }
}

pub(in crate::asr::asr_engine::phonon::platform::macos) struct AsrBuffers {
    pub(in crate::asr::asr_engine::phonon::platform::macos) h_state: Retained<MLMultiArray>,
    pub(in crate::asr::asr_engine::phonon::platform::macos) c_state: Retained<MLMultiArray>,
    pub(in crate::asr::asr_engine::phonon::platform::macos) pre_audio_input: Retained<MLMultiArray>,
    pub(in crate::asr::asr_engine::phonon::platform::macos) pre_length_input:
        Retained<MLMultiArray>,
    pub(in crate::asr::asr_engine::phonon::platform::macos) enc_length_input:
        Retained<MLMultiArray>,
    pub(in crate::asr::asr_engine::phonon::platform::macos) dec_targets: Retained<MLMultiArray>,
    pub(in crate::asr::asr_engine::phonon::platform::macos) dec_target_length:
        Retained<MLMultiArray>,
    pub(in crate::asr::asr_engine::phonon::platform::macos) joint_encoder_step:
        Retained<MLMultiArray>,
}

pub(in crate::asr::asr_engine::phonon::platform::macos) fn create_buffers(
    cfg: &PhononConfig,
) -> AsrBuffers {
    let h_state = coreml::create_multi_array(
        &[cfg.decoder_layers, 1, cfg.decoder_hidden],
        MLMultiArrayDataType::Float32,
    );
    let c_state = coreml::create_multi_array(
        &[cfg.decoder_layers, 1, cfg.decoder_hidden],
        MLMultiArrayDataType::Float32,
    );
    let pre_audio_input = coreml::create_multi_array(
        &[1, cfg.max_audio_samples.get()],
        MLMultiArrayDataType::Float32,
    );
    let pre_length_input = coreml::create_multi_array(&[1], MLMultiArrayDataType::Int32);
    let enc_length_input = coreml::create_multi_array(&[1], MLMultiArrayDataType::Int32);
    let dec_targets = coreml::create_multi_array(&[1, 1], MLMultiArrayDataType::Int32);
    let dec_target_length = coreml::create_multi_array(&[1], MLMultiArrayDataType::Int32);
    unsafe { *multi_array_i32_ptr(&dec_target_length) = 1 };
    let joint_encoder_step =
        coreml::create_multi_array(&[1, cfg.encoder_hidden, 1], MLMultiArrayDataType::Float32);
    AsrBuffers {
        h_state,
        c_state,
        pre_audio_input,
        pre_length_input,
        enc_length_input,
        dec_targets,
        dec_target_length,
        joint_encoder_step,
    }
}

pub(in crate::asr::asr_engine::phonon::platform::macos) struct Vocab {
    pub(in crate::asr::asr_engine::phonon::platform::macos) tokens: HashMap<u32, String>,
}

#[allow(clippy::manual_strip)]
impl Vocab {
    pub(in crate::asr::asr_engine::phonon::platform::macos) fn load(path: &Path) -> Self {
        let data = std::fs::read_to_string(path).expect("failed to read vocab file");
        let json: Value = from_str(&data).expect("invalid vocab JSON");
        let obj = json.as_object().expect("vocab must be a JSON object");
        let mut tokens = HashMap::with_capacity(obj.len());
        for (key, value) in obj {
            let id: u32 = key.parse().expect("vocab key must be numeric");
            let token = value.as_str().expect("vocab value must be string").to_owned();
            tokens.insert(id, token);
        }
        Self { tokens }
    }
    pub(in crate::asr::asr_engine::phonon::platform::macos) fn decode(
        &self,
        token_ids: &[i32],
    ) -> String {
        token_ids
            .iter()
            .filter_map(|&id| self.tokens.get(&(id as u32)))
            .fold(String::with_capacity(token_ids.len() * 4), |mut text, token| {
                if token.starts_with('\u{2581}') {
                    text.push(' ');
                    text.push_str(&token[3..]);
                }
                if !token.starts_with('\u{2581}') {
                    text.push_str(token);
                }
                text
            })
            .trim()
            .to_owned()
    }
}

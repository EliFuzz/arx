use crate::asr::audio::device::TARGET_SAMPLE_RATE;
use crate::asr::vad::detector::{VadStatus, VoiceActivityDetector};
use ort::environment::Environment;
use ort::session::{Session, SessionInputValue};
use ort::value::Tensor;
use std::error::Error;
use std::num::NonZeroUsize;
use std::path::Path;
use std::sync::LazyLock;

const CHUNK_SAMPLES: NonZeroUsize = NonZeroUsize::new(4096).unwrap();
const CONTEXT_SAMPLES: usize = 64;
const INPUT_SAMPLES: usize = CONTEXT_SAMPLES + CHUNK_SAMPLES.get();
const STATE_SIZE: usize = 2 * 128;

pub struct Vad {
    session: Session,
    state: [f32; STATE_SIZE],
    input: [f32; INPUT_SAMPLES],
    speech_threshold: f32,
}

pub fn load_vad(
    model_dir: &Path,
) -> Result<Box<dyn VoiceActivityDetector>, Box<dyn Error + Send + Sync>> {
    Ok(Box::new(Vad::new(&model_dir.join("vad.onnx"), 0.5)?))
}

impl Vad {
    pub fn new(
        model_path: &Path,
        speech_threshold: f32,
    ) -> Result<Self, Box<dyn Error + Send + Sync>> {
        static ENVIRONMENT: LazyLock<Result<Environment, String>> =
            LazyLock::new(|| ort::init().build().map_err(|error| error.to_string()));
        let environment = ENVIRONMENT.as_ref().map_err(String::as_str)?;
        let session = Session::builder(environment)
            .and_then(|mut builder| builder.commit_from_file(model_path))
            .map_err(|error| format!("{}: {error}", model_path.display()))?;
        Ok(Self {
            session,
            state: [0.0; STATE_SIZE],
            input: [0.0; INPUT_SAMPLES],
            speech_threshold,
        })
    }

    fn infer(&mut self) -> ort::Result<f32> {
        let inputs: Vec<(&str, SessionInputValue<'_>)> = vec![
            ("input", Tensor::from_array(([1, INPUT_SAMPLES], self.input.to_vec()))?.into()),
            ("state", Tensor::from_array(([2, 1, STATE_SIZE / 2], self.state.to_vec()))?.into()),
            ("sr", Tensor::from_array(([0usize; 0], vec![i64::from(TARGET_SAMPLE_RATE)]))?.into()),
        ];
        let outputs = self.session.run(inputs)?;
        self.state.copy_from_slice(outputs["stateN"].try_extract_tensor::<f32>()?.1);
        Ok(outputs["output"].try_extract_tensor::<f32>()?.1[0])
    }
}

impl VoiceActivityDetector for Vad {
    fn chunk_samples(&self) -> NonZeroUsize {
        CHUNK_SAMPLES
    }

    fn process(&mut self, samples: &[f32]) -> VadStatus {
        let samples = &samples[..samples.len().min(CHUNK_SAMPLES.get())];
        self.input.copy_within(CHUNK_SAMPLES.get().., 0);
        let (audio, padding) = self.input[CONTEXT_SAMPLES..].split_at_mut(samples.len());
        audio.copy_from_slice(samples);
        padding.fill(0.0);
        match self.infer() {
            Ok(probability) if probability > self.speech_threshold => VadStatus::Speech,
            _ => VadStatus::Silence,
        }
    }

    fn reset(&mut self) {
        self.state.fill(0.0);
        self.input.fill(0.0);
    }
}

use crate::asr::asr_engine::model::create_engine;
use crate::asr::asr_engine::settings::{ModelId, Settings};
use crate::asr::audio::capture::AudioCapture;
use crate::asr::audio::device::list_input_devices;
use crate::asr::engine::Engine;
use crate::asr::processing::run;
use crate::asr::vad::detector::VoiceActivityDetector;
use crate::asr::vad::load_vad;
use serde_json::to_value;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Clone)]
pub struct Asr {
    models_dir: PathBuf,
    pub(in crate::asr) audio_capture: Arc<AudioCapture>,
    pub(in crate::asr) vad_holder: Arc<OnceLock<Mutex<Box<dyn VoiceActivityDetector>>>>,
    pub(in crate::asr) asr_holder: Arc<Mutex<Option<Engine>>>,
    pub(in crate::asr) is_recording: Arc<AtomicBool>,
    models_ready: Arc<AtomicBool>,
    pub(in crate::asr) should_quit: Arc<AtomicBool>,
    on_transcription: Arc<Mutex<Option<Box<dyn FnMut(String) + Send>>>>,
}

impl Asr {
    pub fn new(base_path: &Path) -> Self {
        let input_device = Settings::load()
            .ok()
            .and_then(|settings| settings.input_device)
            .or_else(|| list_input_devices().into_iter().next());
        let on_transcription: Arc<Mutex<Option<Box<dyn FnMut(String) + Send>>>> = Arc::default();
        let callback = on_transcription.clone();
        let asr = Self {
            models_dir: base_path.join("models").join("asr"),
            audio_capture: Arc::new(AudioCapture::new_with_device(input_device.as_deref())),
            vad_holder: Arc::default(),
            asr_holder: Arc::default(),
            is_recording: Arc::default(),
            models_ready: Arc::default(),
            should_quit: Arc::default(),
            on_transcription,
        };
        let worker = asr.clone();
        std::thread::spawn(move || {
            run(worker, move |text| {
                if let Some(on_transcription) = callback.lock().unwrap().as_mut() {
                    on_transcription(text);
                }
            });
        });
        asr
    }

    pub fn input_devices() -> Vec<String> {
        list_input_devices()
    }

    pub fn switch_model(&self, model_id: ModelId) -> Result<(), Box<dyn Error + Send + Sync>> {
        let model_dir = self.models_dir.join(to_value(model_id)?.as_str().unwrap_or_default());
        let (vad, asr) = std::thread::scope(|scope| {
            let vad = self.vad_holder.get().is_none().then(|| scope.spawn(|| load_vad(&model_dir)));
            let asr = create_engine(model_id, &model_dir);
            (vad.map(|handle| handle.join().expect("vad load panicked")), asr)
        });
        if let Some(vad) = vad.transpose()? {
            self.vad_holder.get_or_init(|| Mutex::new(vad));
        }
        *self.asr_holder.lock().unwrap() = Some(Engine::new(asr?));
        Settings::save(&Settings { model: Some(model_id), ..Settings::load()? })?;
        self.models_ready.store(true, Ordering::Release);
        Ok(())
    }

    pub fn switch_input_device(&self, input_device: Option<&str>) {
        self.audio_capture.switch_device(input_device);
        Settings::load()
            .and_then(|settings| {
                Settings::save(&Settings {
                    input_device: input_device.map(String::from),
                    ..settings
                })
            })
            .ok();
    }

    pub fn transcribe(&self, on_transcription: impl FnMut(String) + Send + 'static) -> bool {
        if self.is_recording.swap(false, Ordering::AcqRel) {
            self.audio_capture.stop();
            return false;
        }
        if !self.models_ready.load(Ordering::Acquire) {
            return false;
        }
        *self.on_transcription.lock().unwrap() = Some(Box::new(on_transcription));
        self.audio_capture.start();
        self.is_recording.store(true, Ordering::Release);
        true
    }
}

impl Drop for Asr {
    fn drop(&mut self) {
        self.should_quit.store(true, Ordering::Release);
    }
}

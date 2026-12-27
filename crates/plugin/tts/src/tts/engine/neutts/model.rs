use std::error::Error;
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::path::Path;
use std::ptr::null_mut;
use std::slice::from_raw_parts;
use std::sync::Arc;

#[repr(C)]
struct Options {
    n_threads: c_int,
    data_dir: *const c_char,
    neural_engine: c_int,
    telemetry: c_int,
    reserved: [c_int; 4],
}

unsafe extern "C" {
    fn neutts_last_error() -> *const c_char;
    fn neutts_options_default() -> Options;
    fn neutts_model_open(
        backbone_path: *const c_char,
        decoder_path: *const c_char,
        options: *const Options,
        out_model: *mut *mut c_void,
    ) -> c_int;
    fn neutts_model_close(model: *mut c_void);
    fn neutts_voice_open(
        model: *mut c_void,
        voice_path: *const c_char,
        transcript: *const c_char,
        language: *const c_char,
        out_voice: *mut *mut c_void,
    ) -> c_int;
    fn neutts_voice_close(voice: *mut c_void);
    fn neutts_synthesize(
        model: *mut c_void,
        voice: *const c_void,
        text: *const c_char,
        language: *const c_char,
        seed: u64,
        out_audio: *mut *mut c_void,
    ) -> c_int;
    fn neutts_audio_samples(audio: *const c_void, out_n_samples: *mut usize) -> *const f32;
    fn neutts_audio_free(audio: *mut c_void);
}

pub struct Model(*mut c_void);

pub struct Voice {
    model: Arc<Model>,
    raw: *mut c_void,
    language: CString,
}

unsafe impl Send for Model {}
unsafe impl Sync for Model {}
unsafe impl Send for Voice {}
unsafe impl Sync for Voice {}

fn check(status: c_int) -> Result<(), Box<dyn Error + Send + Sync>> {
    if status == 0 {
        return Ok(());
    }
    let message = unsafe { CStr::from_ptr(neutts_last_error()) };
    Err(message.to_string_lossy().into_owned().into())
}

fn c_path(path: &Path) -> Result<CString, Box<dyn Error + Send + Sync>> {
    let text = path.to_str().ok_or_else(|| format!("{}: not UTF-8", path.display()))?;
    Ok(CString::new(text)?)
}

impl Model {
    pub fn open(
        backbone: &Path,
        decoder: &Path,
        data_dir: &Path,
    ) -> Result<Arc<Self>, Box<dyn Error + Send + Sync>> {
        let (backbone, decoder, data_dir) =
            (c_path(backbone)?, c_path(decoder)?, c_path(data_dir)?);
        let mut options = unsafe { neutts_options_default() };
        options.data_dir = data_dir.as_ptr();
        let mut raw = null_mut();
        check(unsafe {
            neutts_model_open(backbone.as_ptr(), decoder.as_ptr(), &raw const options, &raw mut raw)
        })?;
        Ok(Arc::new(Self(raw)))
    }
}

impl Drop for Model {
    fn drop(&mut self) {
        unsafe { neutts_model_close(self.0) };
    }
}

impl Voice {
    pub fn open(
        model: &Arc<Model>,
        path: &Path,
        transcript: &str,
        language: &str,
    ) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let (path, transcript, language) =
            (c_path(path)?, CString::new(transcript)?, CString::new(language)?);
        let mut raw = null_mut();
        check(unsafe {
            neutts_voice_open(
                model.0,
                path.as_ptr(),
                transcript.as_ptr(),
                language.as_ptr(),
                &raw mut raw,
            )
        })?;
        Ok(Self { model: model.clone(), raw, language })
    }

    pub fn synthesize(
        &self,
        text: &str,
        seed: u64,
    ) -> Result<Vec<f32>, Box<dyn Error + Send + Sync>> {
        let text = CString::new(text)?;
        let mut audio = null_mut();
        check(unsafe {
            neutts_synthesize(
                self.model.0,
                self.raw,
                text.as_ptr(),
                self.language.as_ptr(),
                seed,
                &raw mut audio,
            )
        })?;
        let mut length = 0;
        let samples = unsafe {
            let pointer = neutts_audio_samples(audio, &raw mut length);
            let samples = from_raw_parts(pointer, length).to_vec();
            neutts_audio_free(audio);
            samples
        };
        Ok(samples)
    }
}

impl Drop for Voice {
    fn drop(&mut self) {
        unsafe { neutts_voice_close(self.raw) };
    }
}

use crate::asr::asr::Asr;
use crate::asr::normalization::normalize_with_punctuation;
use crate::asr::vad::detector::VadStatus;
use std::sync::atomic::Ordering;
use std::sync::{Condvar, Mutex};
use std::time::Duration;

pub fn run(asr: Asr, mut on_transcription: impl FnMut(String)) {
    let audio = asr.audio_capture.clone();
    let vad_holder = asr.vad_holder.clone();
    let is_recording = asr.is_recording.clone();
    let should_quit = asr.should_quit.clone();
    let data_signal = audio.data_ready_signal();
    let mut samples = Vec::new();
    let mut speech_buffer = Vec::new();
    let mut vad_buffer = Vec::new();
    let mut vad_chunk_samples = 0;
    let mut accumulated_text = Vec::new();
    let mut is_speech = false;
    let mut was_recording = false;
    loop {
        if should_quit.load(Ordering::Acquire) {
            break;
        }
        let currently_recording = is_recording.load(Ordering::Acquire);
        if was_recording && !currently_recording {
            was_recording = false;
            let dropped_samples = audio.dropped_samples();
            if dropped_samples > 0 {
                eprintln!("audio buffer overflow: dropped {dropped_samples} samples");
            }
            loop {
                audio.drain_into(vad_chunk_samples * 4, &mut samples);
                if samples.is_empty() {
                    break;
                }
                if is_speech {
                    speech_buffer.extend_from_slice(&samples);
                }
            }
            if is_speech {
                transcribe(&asr, &speech_buffer, &mut accumulated_text);
            }
            flush_text(&mut accumulated_text, &mut on_transcription);
            if let Some(vad) = vad_holder.get() {
                if let Ok(mut vad) = vad.lock() {
                    vad.reset();
                }
            }
            is_speech = false;
            speech_buffer.clear();
            vad_buffer.clear();
            continue;
        }
        if !currently_recording {
            was_recording = false;
            wait_for_data(&data_signal, 100);
            continue;
        }
        was_recording = true;
        let Some(vad) = vad_holder.get() else {
            continue;
        };
        vad_chunk_samples = vad.lock().unwrap().chunk_samples().get();
        audio.drain_into(vad_chunk_samples, &mut samples);
        if samples.is_empty() {
            wait_for_data(&data_signal, 5);
            continue;
        }
        speech_buffer.extend_from_slice(&samples);
        vad_buffer.extend_from_slice(&samples);
        let mut consumed = 0;
        while vad_buffer.len() - consumed >= vad_chunk_samples {
            let chunk = &vad_buffer[consumed..consumed + vad_chunk_samples];
            let status = vad.lock().unwrap().process(chunk);
            consumed += vad_chunk_samples;
            if status == VadStatus::Speech {
                is_speech = true;
                continue;
            }
            if !is_speech {
                let excess = speech_buffer.len().saturating_sub(vad_chunk_samples);
                speech_buffer.drain(..excess);
                continue;
            }
            transcribe(&asr, &speech_buffer, &mut accumulated_text);
            speech_buffer.clear();
            flush_text(&mut accumulated_text, &mut on_transcription);
            vad.lock().unwrap().reset();
            is_speech = false;
        }
        if consumed > 0 {
            vad_buffer.drain(..consumed);
        }
        let Some(stream_chunk_samples) =
            asr.asr_holder.lock().unwrap().as_ref().map(|engine| engine.max_chunk_samples().get())
        else {
            continue;
        };
        while is_speech && speech_buffer.len() >= stream_chunk_samples {
            let chunk: Vec<f32> = speech_buffer.drain(..stream_chunk_samples).collect();
            transcribe(&asr, &chunk, &mut accumulated_text);
        }
    }
}

fn transcribe(asr: &Asr, audio: &[f32], accumulated: &mut Vec<String>) {
    if let Some(engine) = asr.asr_holder.lock().unwrap().as_mut() {
        let text = engine.transcribe(audio);
        if !text.is_empty() {
            accumulated.push(text);
        }
    }
}

fn wait_for_data(signal: &(Mutex<()>, Condvar), timeout_ms: u64) {
    let _ =
        signal.1.wait_timeout(signal.0.lock().unwrap(), Duration::from_millis(timeout_ms)).unwrap();
}

fn flush_text(accumulated: &mut Vec<String>, on_transcription: &mut impl FnMut(String)) {
    if accumulated.is_empty() {
        return;
    }
    let text = normalize_with_punctuation(&accumulated.join(" "));
    accumulated.clear();
    on_transcription(text);
}

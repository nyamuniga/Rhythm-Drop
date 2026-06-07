use macroquad::audio::{load_sound_from_bytes, play_sound_once, Sound};
use crate::constants::*;

// ─── PCM Tone Generation ──────────────────────────────────────────────────────

/// Build a raw mono 16-bit PCM WAV buffer at SAMPLE_RATE Hz.
fn build_wav(samples: Vec<i16>) -> Vec<u8> {
    let num_samples = samples.len() as u32;
    let data_size = num_samples * 2;
    let file_size = 36 + data_size;

    let mut buf = Vec::with_capacity((file_size + 8) as usize);

    // RIFF header
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&file_size.to_le_bytes());
    buf.extend_from_slice(b"WAVE");

    // fmt  chunk
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes()); // chunk size
    buf.extend_from_slice(&1u16.to_le_bytes());  // PCM
    buf.extend_from_slice(&1u16.to_le_bytes());  // mono
    buf.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    buf.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes()); // byte rate
    buf.extend_from_slice(&2u16.to_le_bytes());  // block align
    buf.extend_from_slice(&16u16.to_le_bytes()); // bits per sample

    // data chunk
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_size.to_le_bytes());
    for s in &samples {
        buf.extend_from_slice(&s.to_le_bytes());
    }
    buf
}

/// Generate a sine tone with an exponential decay envelope.
fn sine_tone(hz: f32, duration: f32) -> Vec<i16> {
    let num_samples = (SAMPLE_RATE as f32 * duration) as usize;
    (0..num_samples)
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            let envelope = (-5.0 * t / duration).exp();
            let sample = (hz * 2.0 * std::f32::consts::PI * t).sin();
            (sample * envelope * i16::MAX as f32 * 0.6) as i16
        })
        .collect()
}

/// Overlay multiple sine tones (summed and clamped) for chord sounds.
fn chord_tone(frequencies: &[f32], duration: f32) -> Vec<i16> {
    let num_samples = (SAMPLE_RATE as f32 * duration) as usize;
    let mut result = vec![0.0f32; num_samples];

    for &hz in frequencies {
        for (i, s) in result.iter_mut().enumerate() {
            let t = i as f32 / SAMPLE_RATE as f32;
            let envelope = (-4.0 * t / duration).exp();
            *s += (hz * 2.0 * std::f32::consts::PI * t).sin() * envelope;
        }
    }

    // Normalise
    let scale = 0.5 / frequencies.len() as f32;
    result
        .iter()
        .map(|s| (s * scale * i16::MAX as f32) as i16)
        .collect()
}

// ─── Audio State ─────────────────────────────────────────────────────────────

pub struct AudioBank {
    pub perfect: Sound,
    pub miss: Sound,
}

impl AudioBank {
    pub async fn load() -> Self {
        // Perfect chord — bright C-maj7
        let chord_samples = chord_tone(PERFECT_CHORD_HZ, SFX_DURATION_SECS * 2.5);
        let chord_wav = build_wav(chord_samples);
        let perfect = load_sound_from_bytes(&chord_wav).await.unwrap();

        // Miss thud — low sine with fast decay
        let miss_samples = sine_tone(MISS_HZ, MISS_DURATION_SECS);
        let miss_wav = build_wav(miss_samples);
        let miss = load_sound_from_bytes(&miss_wav).await.unwrap();

        Self { perfect, miss }
    }

    pub fn play_perfect(&self, volume: f32) {
        play_sound_once(&self.perfect);
        // macroquad 0.4 play_sound_once doesn't take volume directly;
        // volume control is applied via play_sound with params.
        let _ = volume; // stored for future use with play_sound params
    }

    pub fn play_miss(&self, volume: f32) {
        if volume > 0.0 {
            play_sound_once(&self.miss);
        }
    }
}

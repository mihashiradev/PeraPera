//! Microphone → mono 16 kHz.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample};
use serde::Serialize;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::sync::Arc;

pub const RATE: u32 = 16_000;

#[derive(Serialize)]
pub struct Device {
    id: String,
    name: String,
}

pub fn devices() -> Vec<Device> {
    let Ok(list) = cpal::default_host().input_devices() else {
        return Vec::new();
    };
    list.filter_map(|d| {
        Some(Device {
            id: d.id().ok()?.to_string(),
            name: d.description().ok()?.name().to_string(),
        })
    })
    .collect()
}

/// Records for as long as the value lives.
pub struct Microphone {
    _stream: Option<cpal::Stream>,
    samples: Receiver<Vec<f32>>,
    resampler: Resampler,
}

impl Microphone {
    /// `level` gets the loudness, 0..1, straight from the audio thread for the wave on the overlay.
    pub fn open(id: &str, level: Arc<AtomicU32>) -> Result<Microphone, String> {
        if let Some(path) = crate::platform::wav() {
            return Microphone::from_wav(path.as_ref(), level);
        }
        let host = cpal::default_host();
        let device = id
            .parse()
            .ok()
            .filter(|_| !id.is_empty())
            .and_then(|id| host.device_by_id(&id))
            .or_else(|| host.default_input_device())
            .ok_or("no input device")?;
        let config = device.default_input_config().map_err(|e| e.to_string())?;

        let (tx, samples) = std::sync::mpsc::channel();
        let stream = match config.sample_format() {
            SampleFormat::F32 => stream::<f32>(&device, config, tx, level),
            SampleFormat::I16 => stream::<i16>(&device, config, tx, level),
            SampleFormat::I32 => stream::<i32>(&device, config, tx, level),
            SampleFormat::U16 => stream::<u16>(&device, config, tx, level),
            other => return Err(format!("unsupported sample format {other}")),
        }
        .map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(Microphone {
            _stream: Some(stream),
            samples,
            resampler: Resampler::new(config.sample_rate()),
        })
    }

    /// Feeds a WAV file (16-bit PCM, mono) at the speed of live speech.
    fn from_wav(path: &std::path::Path, level: Arc<AtomicU32>) -> Result<Microphone, String> {
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        let find = |tag: &[u8]| {
            bytes
                .windows(4)
                .position(|w| w == tag)
                .ok_or("not a WAV file")
        };
        let format = find(b"fmt ")?;
        let rate = u32::from_le_bytes(bytes[format + 12..format + 16].try_into().unwrap());
        let start = find(b"data")? + 8;
        let (tx, samples) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for chunk in bytes[start..].chunks(rate as usize / 50 * 2) {
                std::thread::sleep(std::time::Duration::from_millis(20));
                let mono: Vec<f32> = chunk
                    .as_chunks()
                    .0
                    .iter()
                    .map(|b| i16::from_le_bytes(*b) as f32 / 32768.0)
                    .collect();
                level.store(loudness(&mono).to_bits(), Ordering::Relaxed);
                if tx.send(mono).is_err() {
                    return;
                }
            }
        });
        Ok(Microphone {
            _stream: None,
            samples,
            resampler: Resampler::new(rate),
        })
    }

    /// Everything recorded since the previous call. `false`: there will be no more audio.
    pub fn read(&mut self, out: &mut Vec<f32>) -> bool {
        loop {
            match self.samples.try_recv() {
                Ok(chunk) => self.resampler.push(&chunk, out),
                Err(TryRecvError::Empty) => return true,
                Err(TryRecvError::Disconnected) => return false,
            }
        }
    }
}

fn stream<T>(
    device: &cpal::Device,
    config: cpal::SupportedStreamConfig,
    tx: Sender<Vec<f32>>,
    level: Arc<AtomicU32>,
) -> Result<cpal::Stream, cpal::Error>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = config.channels() as usize;
    device.build_input_stream(
        config.into(),
        move |data: &[T], _: &_| {
            let mono: Vec<f32> = data
                .chunks_exact(channels)
                .map(|f| f.iter().map(|&s| f32::from_sample(s)).sum::<f32>() / channels as f32)
                .collect();
            level.store(loudness(&mono).to_bits(), Ordering::Relaxed);
            let _ = tx.send(mono);
        },
        |e| eprintln!("microphone: {e}"),
        None,
    )
}

/// Maps a quiet room (−55 dB) to loud speech (−15 dB) onto 0..1.
fn loudness(x: &[f32]) -> f32 {
    let power = x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32;
    ((10.0 * (power + 1e-12).log10() + 55.0) / 40.0).clamp(0.0, 1.0)
}

/// Streaming resampler: a Hann-windowed sinc with precomputed phases.
struct Resampler {
    step: f64,
    taps: usize,
    table: Vec<f32>,
    buf: Vec<f32>,
    /// Position of the next output sample in `buf`.
    pos: f64,
}

const PHASES: usize = 512;
/// Sinc zero crossings on each side.
const ZEROS: f64 = 16.0;

impl Resampler {
    fn new(rate: u32) -> Resampler {
        let step = rate as f64 / RATE as f64;
        // When downsampling, cut everything above 8 kHz to avoid aliasing.
        let cutoff = 0.94 / step.max(1.0);
        let half = (ZEROS / cutoff).ceil();
        let taps = 2 * half as usize;
        let mut table = Vec::with_capacity((PHASES + 1) * taps);
        for p in 0..=PHASES {
            let frac = p as f64 / PHASES as f64;
            let row: Vec<f64> = (0..taps)
                .map(|i| {
                    let x = i as f64 - (half - 1.0) - frac;
                    let a = std::f64::consts::PI * x * cutoff;
                    let sinc = if a.abs() < 1e-9 { 1.0 } else { a.sin() / a };
                    let window = 0.5 + 0.5 * (std::f64::consts::PI * x / half).cos();
                    if x.abs() <= half {
                        sinc * window
                    } else {
                        0.0
                    }
                })
                .collect();
            let sum: f64 = row.iter().sum();
            table.extend(row.iter().map(|v| (v / sum) as f32));
        }
        Resampler {
            step,
            taps,
            table,
            buf: vec![0.0; taps / 2],
            pos: (taps / 2 - 1) as f64,
        }
    }

    fn push(&mut self, input: &[f32], out: &mut Vec<f32>) {
        self.buf.extend_from_slice(input);
        let half = self.taps / 2;
        while self.pos as usize + half < self.buf.len() {
            let i = self.pos as usize;
            let phase = ((self.pos - i as f64) * PHASES as f64).round() as usize;
            let row = &self.table[phase * self.taps..(phase + 1) * self.taps];
            let x = &self.buf[i + 1 - half..i + 1 + half];
            out.push(row.iter().zip(x).map(|(a, b)| a * b).sum());
            self.pos += self.step;
        }
        let drop = (self.pos as usize + 1)
            .saturating_sub(half)
            .min(self.buf.len());
        self.buf.drain(..drop);
        self.pos -= drop as f64;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(rate: u32, hz: f64, seconds: f64) -> Vec<f32> {
        (0..(rate as f64 * seconds) as usize)
            .map(|i| (2.0 * std::f64::consts::PI * hz * i as f64 / rate as f64).sin() as f32)
            .collect()
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
    }

    #[test]
    fn keeps_speech_and_removes_aliases() {
        for rate in [16_000, 44_100, 48_000, 96_000] {
            for (hz, expected) in [(440.0, 0.707), (3000.0, 0.707), (11_000.0, 0.0)] {
                if hz > rate as f64 / 2.0 {
                    continue;
                }
                let mut r = Resampler::new(rate);
                let mut out = Vec::new();
                // In uneven chunks, as a sound card delivers them.
                for chunk in tone(rate, hz, 1.0).chunks(441) {
                    r.push(chunk, &mut out);
                }
                assert!(
                    (out.len() as i64 - 16_000).abs() < 40,
                    "{rate}: {}",
                    out.len()
                );
                let got = rms(&out[200..out.len() - 200]);
                assert!((got - expected).abs() < 0.02, "{rate} Hz, tone {hz}: {got}");
            }
        }
    }

    #[test]
    fn loudness_range() {
        assert_eq!(loudness(&[0.0; 100]), 0.0);
        assert_eq!(loudness(&[0.5; 100]), 1.0);
        assert_eq!(loudness(&[]), 0.0);
    }
}

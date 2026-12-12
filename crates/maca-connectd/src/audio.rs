use serde::{Deserialize, Serialize};
use std::{
    f32::consts::PI,
    process::{Command as StdCommand, Stdio},
};
use tokio::{
    io::AsyncReadExt,
    process::Command,
    sync::watch,
};

pub const SAMPLE_RATE: f32 = 24_000.0;
pub const FRAME_SAMPLES: usize = 768; // ~31.25 FPS
pub const BAND_COUNT: usize = 24;

pub const BAND_FREQS: [f32; BAND_COUNT] = [
    55.0, 75.0, 100.0, 130.0, 170.0, 220.0, 280.0, 360.0,
    460.0, 580.0, 730.0, 920.0, 1150.0, 1450.0, 1800.0, 2250.0,
    2800.0, 3500.0, 4300.0, 5300.0, 6500.0, 7800.0, 9200.0, 10800.0,
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioSink {
    pub name: String,
    pub description: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SetSinkRequest {
    pub name: String,
}

pub struct SpectrumStreamHandle {
    pub rx: watch::Receiver<[u8; BAND_COUNT]>,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for SpectrumStreamHandle {
    fn drop(&mut self) {
        self.task.abort();
    }
}

pub fn compute_spectrum_bands(samples: &[f32]) -> [u8; BAND_COUNT] {
    let n = samples.len();
    if n < 16 {
        return [0u8; BAND_COUNT];
    }

    let mut windowed = Vec::with_capacity(n);
    let denom = (n - 1) as f32;
    let mut energy = 0.0_f32;
    for (i, &s) in samples.iter().enumerate() {
        let w = 0.5 * (1.0 - (2.0 * PI * (i as f32) / denom).cos());
        let v = s * w;
        energy += v * v;
        windowed.push(v);
    }
    if energy < 1e-8 {
        return [0u8; BAND_COUNT];
    }

    let mut out = [0u8; BAND_COUNT];
    let scale = (n as f32) * 0.5;
    for (idx, &freq) in BAND_FREQS.iter().enumerate() {
        let omega = 2.0 * PI * freq / SAMPLE_RATE;
        let coeff = 2.0 * omega.cos();
        let (mut q1, mut q2) = (0.0_f32, 0.0_f32);
        for &s in &windowed {
            let q0 = coeff * q1 - q2 + s;
            q2 = q1;
            q1 = q0;
        }
        let power = (q1 * q1 + q2 * q2 - q1 * q2 * coeff).max(0.0);
        let mag = power.sqrt() / scale;
        let tilt_db = (idx as f32) * 0.45;
        let db = 20.0 * (mag + 1e-6).log10() + tilt_db;
        let norm = ((db + 58.0) / 52.0).clamp(0.0, 1.0);
        out[idx] = (norm * 255.0).round() as u8;
    }
    out
}

fn default_sink_name() -> String {
    StdCommand::new("pactl")
        .arg("get-default-sink")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

pub fn list_audio_sinks() -> Vec<AudioSink> {
    let default_name = default_sink_name();

    if let Ok(out) = StdCommand::new("pactl").args(["-f", "json", "list", "sinks"]).output() {
        if out.status.success() {
            if let Ok(arr) = serde_json::from_slice::<Vec<serde_json::Value>>(&out.stdout) {
                let mut sinks = Vec::new();
                for item in arr {
                    let Some(name) = item.get("name").and_then(|v| v.as_str()) else {
                        continue;
                    };
                    let desc = item
                        .get("description")
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.trim().is_empty())
                        .unwrap_or(name);
                    sinks.push(AudioSink {
                        name: name.to_string(),
                        description: desc.to_string(),
                        is_default: name == default_name,
                    });
                }
                if !sinks.is_empty() {
                    return sinks;
                }
            }
        }
    }

    let Ok(out) = StdCommand::new("pactl").args(["list", "short", "sinks"]).output() else {
        return Vec::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|line| {
            let name = line.split('\t').nth(1)?.trim();
            if name.is_empty() {
                return None;
            }
            Some(AudioSink {
                name: name.to_string(),
                description: name.to_string(),
                is_default: name == default_name,
            })
        })
        .collect()
}

pub fn set_default_sink(target: &str) -> bool {
    let sinks = list_audio_sinks();
    if !sinks.iter().any(|s| s.name == target) {
        return false;
    }
    StdCommand::new("pactl")
        .args(["set-default-sink", target])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn spawn_spectrum_stream() -> Result<SpectrumStreamHandle, String> {
    let sink = default_sink_name();
    let monitor = if sink.is_empty() {
        "@DEFAULT_MONITOR@".to_string()
    } else {
        format!("{}.monitor", sink)
    };

    let mut child = Command::new("parec")
        .args([
            "--format=s16le",
            "--rate=24000",
            "--channels=1",
            "--latency-msec=25",
            "-d",
            &monitor,
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| format!("No se pudo iniciar parec: {}", e))?;

    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| "No se pudo abrir salida PCM de parec".to_string())?;

    let (tx, rx) = watch::channel::<[u8; BAND_COUNT]>([0u8; BAND_COUNT]);
    let task = tokio::spawn(async move {
        let _guard = child;
        let mut raw = vec![0u8; FRAME_SAMPLES * 2];
        let mut samples = vec![0.0_f32; FRAME_SAMPLES];
        let mut smooth = [0.0_f32; BAND_COUNT];

        loop {
            if stdout.read_exact(&mut raw).await.is_err() {
                break;
            }
            for i in 0..FRAME_SAMPLES {
                let v = i16::from_le_bytes([raw[i * 2], raw[i * 2 + 1]]);
                samples[i] = (v as f32) / 32768.0;
            }
            let target = compute_spectrum_bands(&samples);
            let mut out = [0u8; BAND_COUNT];
            for i in 0..BAND_COUNT {
                let t = target[i] as f32;
                smooth[i] = if t > smooth[i] {
                    smooth[i] * 0.28 + t * 0.72
                } else {
                    smooth[i] * 0.72 + t * 0.28
                };
                out[i] = smooth[i].round().clamp(0.0, 255.0) as u8;
            }
            if tx.send(out).is_err() {
                break;
            }
        }
    });

    Ok(SpectrumStreamHandle { rx, task })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_produces_zero_bands() {
        let bands = compute_spectrum_bands(&[0.0; FRAME_SAMPLES]);
        assert!(bands.iter().all(|&b| b == 0));
    }

    #[test]
    fn sine_waves_peak_in_matching_bands() {
        let bass: Vec<f32> = (0..FRAME_SAMPLES)
            .map(|i| 0.6 * (2.0 * PI * 130.0 * (i as f32) / SAMPLE_RATE).sin())
            .collect();
        let b_out = compute_spectrum_bands(&bass);
        let b_peak = b_out.iter().enumerate().max_by_key(|(_, &v)| v).unwrap().0;
        assert!(b_peak <= 6, "Pico grave fuera de rango: {}", b_peak);

        let treble: Vec<f32> = (0..FRAME_SAMPLES)
            .map(|i| 0.6 * (2.0 * PI * 4300.0 * (i as f32) / SAMPLE_RATE).sin())
            .collect();
        let t_out = compute_spectrum_bands(&treble);
        let t_peak = t_out.iter().enumerate().max_by_key(|(_, &v)| v).unwrap().0;
        assert!((16..=22).contains(&t_peak), "Pico agudo fuera de rango: {}", t_peak);
    }
}

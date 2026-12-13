use crate::input::query_screen_size;
use std::{env, process::Stdio, sync::Arc};
use tokio::{
    io::AsyncReadExt,
    process::{Child, Command},
    sync::watch,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamPreset {
    pub width: u16,
    pub fps: u8,
    pub quality: u8,
}

pub fn preset_from_name(name: Option<&str>) -> StreamPreset {
    match name.unwrap_or("balanced") {
        "fast" => StreamPreset { width: 800, fps: 15, quality: 10 },
        "hd" => StreamPreset { width: 1280, fps: 12, quality: 6 },
        _ => StreamPreset { width: 1024, fps: 15, quality: 8 },
    }
}

pub fn extract_jpeg_frames(buf: &mut Vec<u8>) -> Vec<Vec<u8>> {
    let mut frames = Vec::new();
    loop {
        let Some(soi) = buf.windows(2).position(|w| w == [0xFF, 0xD8]) else {
            if buf.len() > 2 {
                buf.clear();
            }
            break;
        };
        if soi > 0 {
            buf.drain(0..soi);
        }
        let Some(rel_eoi) = buf[2..].windows(2).position(|w| w == [0xFF, 0xD9]) else {
            if buf.len() > 4 * 1024 * 1024 {
                buf.clear();
            }
            break;
        };
        let end = 2 + rel_eoi + 2;
        frames.push(buf[..end].to_vec());
        buf.drain(0..end);
    }
    frames
}

pub struct ScreenStreamHandle {
    pub rx: watch::Receiver<Option<Arc<Vec<u8>>>>,
    pub screen_w: u16,
    pub screen_h: u16,
    child_task: tokio::task::JoinHandle<()>,
}

impl Drop for ScreenStreamHandle {
    fn drop(&mut self) {
        self.child_task.abort();
    }
}

pub fn spawn_screen_stream(preset: StreamPreset) -> Result<ScreenStreamHandle, String> {
    let disp = env::var("DISPLAY").unwrap_or_else(|_| ":0".to_string());
    let (screen_w, screen_h) = query_screen_size();
    let target_w = preset.width.min(screen_w).max(480);

    let mut cmd = Command::new("ffmpeg");
    cmd.env("DISPLAY", &disp)
        .args([
            "-loglevel", "error",
            "-fflags", "nobuffer",
            "-flags", "low_delay",
            "-f", "x11grab",
            "-draw_mouse", "1",
            "-framerate", &preset.fps.to_string(),
            "-video_size", &format!("{}x{}", screen_w, screen_h),
            "-i", &disp,
            "-vf", &format!("scale={}:-2", target_w),
            "-c:v", "mjpeg",
            "-q:v", &preset.quality.to_string(),
            "-f", "mjpeg",
            "pipe:1",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);

    let mut child: Child = cmd
        .spawn()
        .map_err(|e| format!("No se pudo iniciar ffmpeg para pantalla en vivo: {}", e))?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| "No se pudo abrir la salida de video de ffmpeg".to_string())?;

    let (tx, rx) = watch::channel::<Option<Arc<Vec<u8>>>>(None);
    let child_task = tokio::spawn(async move {
        let _child_guard = child;
        let mut buf: Vec<u8> = Vec::with_capacity(256 * 1024);
        let mut chunk = [0u8; 32 * 1024];
        loop {
            match stdout.read(&mut chunk).await {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    buf.extend_from_slice(&chunk[..n]);
                    let frames = extract_jpeg_frames(&mut buf);
                    if let Some(latest) = frames.into_iter().last() {
                        if tx.send(Some(Arc::new(latest))).is_err() {
                            break;
                        }
                    }
                }
            }
        }
    });

    Ok(ScreenStreamHandle {
        rx,
        screen_w,
        screen_h,
        child_task,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_complete_jpegs_and_keeps_tail() {
        let mut buf = vec![0x00, 0x01, 0xFF, 0xD8, 0x11, 0x22, 0xFF, 0xD9, 0xFF, 0xD8, 0x33];
        let frames = extract_jpeg_frames(&mut buf);
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0], vec![0xFF, 0xD8, 0x11, 0x22, 0xFF, 0xD9]);
        assert_eq!(buf, vec![0xFF, 0xD8, 0x33]);
    }

    #[test]
    fn selects_valid_presets() {
        let fast = preset_from_name(Some("fast"));
        assert_eq!(fast.width, 800);
        assert_eq!(fast.fps, 15);
        assert_eq!(fast.quality, 10);

        let balanced = preset_from_name(None);
        assert_eq!(balanced.width, 1024);
        assert_eq!(balanced.fps, 15);
        assert_eq!(balanced.quality, 8);

        let hd = preset_from_name(Some("hd"));
        assert_eq!(hd.width, 1280);
        assert_eq!(hd.fps, 12);
        assert_eq!(hd.quality, 6);
    }
}

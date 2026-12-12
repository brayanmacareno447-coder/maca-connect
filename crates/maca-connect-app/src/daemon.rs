use maca_connect_proto::{
    ClipboardEntry, ClipboardPayload, FileEntry, LocalFilesResponse, MediaActionRequest,
    MediaSeekRequest,
    MediaStatus, PairTicket, PhoneNotification, PhoneTelemetry, ShareFileRequest, StatusResponse,
    ThemeAccent, DEFAULT_PORT,
};
use std::{
    env, fs,
    io::{Read, Write},
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};

pub fn daemon_port() -> u16 {
    env::var("MACA_CONNECT_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_PORT)
}

pub fn percent_encode_segment(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for b in raw.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn local_http(method: &str, path: &str, body: Option<&str>) -> Result<(u16, String), String> {
    let addr = format!("127.0.0.1:{}", daemon_port());
    let mut stream = TcpStream::connect(&addr)
        .map_err(|_| "El servicio maca-connectd no está activo".to_string())?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(4)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(4)));

    let payload = body.unwrap_or("");
    let req = if body.is_some() {
        format!(
            "{} {} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            method,
            path,
            payload.len(),
            payload
        )
    } else {
        format!(
            "{} {} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
            method, path
        )
    };
    stream.write_all(req.as_bytes()).map_err(|e| e.to_string())?;

    let mut raw = String::new();
    stream.read_to_string(&mut raw).map_err(|e| e.to_string())?;
    let (head, resp_body) = raw
        .split_once("\r\n\r\n")
        .ok_or_else(|| "Respuesta HTTP inválida".to_string())?;
    let status: u16 = head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|c| c.parse().ok())
        .unwrap_or(500);
    Ok((status, resp_body.to_string()))
}

pub fn fetch_status() -> Result<StatusResponse, String> {
    let (code, body) = local_http("GET", "/local/status", None)?;
    if code != 200 {
        return Err(format!("Error {} al consultar estado", code));
    }
    serde_json::from_str(&body).map_err(|e| e.to_string())
}

pub fn create_pair_ticket() -> Result<PairTicket, String> {
    let (code, body) = local_http("POST", "/local/pair", Some("{}"))?;
    if code != 200 {
        return Err(format!("No se pudo generar QR ({})", code));
    }
    serde_json::from_str(&body).map_err(|e| e.to_string())
}

pub fn revoke_device(id: &str) -> Result<(), String> {
    let path = format!("/local/devices/{}", percent_encode_segment(id));
    let (code, body) = local_http("DELETE", &path, None)?;
    if code == 204 || code == 200 {
        Ok(())
    } else {
        Err(format!("Error ({}): {}", code, body))
    }
}

pub fn fetch_files() -> Result<LocalFilesResponse, String> {
    let (code, body) = local_http("GET", "/local/files", None)?;
    if code != 200 {
        return Err(format!("Error {} al listar archivos", code));
    }
    serde_json::from_str(&body).map_err(|e| e.to_string())
}

pub fn share_file(file_path: &Path) -> Result<FileEntry, String> {
    let abs = fs::canonicalize(file_path).map_err(|e| format!("Archivo inválido: {}", e))?;
    let req = ShareFileRequest {
        path: abs.to_string_lossy().to_string(),
    };
    let json = serde_json::to_string(&req).map_err(|e| e.to_string())?;
    let (code, body) = local_http("POST", "/local/share", Some(&json))?;
    if code != 200 {
        return Err(format!("No se pudo compartir: {}", body));
    }
    serde_json::from_str(&body).map_err(|e| e.to_string())
}

pub fn unshare_file(name: &str) -> Result<(), String> {
    let path = format!("/local/share/{}", percent_encode_segment(name));
    let (code, body) = local_http("DELETE", &path, None)?;
    if code == 204 || code == 200 {
        Ok(())
    } else {
        Err(format!("Error ({}): {}", code, body))
    }
}

pub fn fetch_telemetry() -> Result<Vec<PhoneTelemetry>, String> {
    let (code, body) = local_http("GET", "/local/telemetry", None)?;
    if code != 200 {
        return Ok(Vec::new());
    }
    serde_json::from_str(&body).map_err(|e| e.to_string())
}

pub fn fetch_notifications() -> Result<Vec<PhoneNotification>, String> {
    let (code, body) = local_http("GET", "/local/notifications", None)?;
    if code != 200 {
        return Ok(Vec::new());
    }
    serde_json::from_str(&body).map_err(|e| e.to_string())
}

pub fn clear_notifications() -> Result<(), String> {
    let (code, _) = local_http("DELETE", "/local/notifications", None)?;
    if code == 204 || code == 200 {
        Ok(())
    } else {
        Err("No se pudieron limpiar las notificaciones".to_string())
    }
}

pub fn fetch_clipboard_history() -> Result<Vec<ClipboardEntry>, String> {
    let (code, body) = local_http("GET", "/local/clipboard/history", None)?;
    if code != 200 {
        return Ok(Vec::new());
    }
    serde_json::from_str(&body).map_err(|e| e.to_string())
}

pub fn set_clipboard(text: &str) -> Result<(), String> {
    let json = serde_json::to_string(&ClipboardPayload {
        text: text.to_string(),
    })
    .map_err(|e| e.to_string())?;
    let (code, _) = local_http("POST", "/local/clipboard", Some(&json))?;
    if code == 204 || code == 200 {
        Ok(())
    } else {
        Err("No se pudo actualizar el portapapeles".to_string())
    }
}

pub fn fetch_theme() -> Result<ThemeAccent, String> {
    let (code, body) = local_http("GET", "/local/theme", None)?;
    if code != 200 {
        return Ok(ThemeAccent {
            primary: "#7aa2f7".into(),
            secondary: "#bb9af7".into(),
            cyan: "#7dcfff".into(),
        });
    }
    serde_json::from_str(&body).map_err(|e| e.to_string())
}

pub fn fetch_media() -> Result<MediaStatus, String> {
    let (code, body) = local_http("GET", "/local/media", None)?;
    if code != 200 {
        return Err("Sin estado multimedia".to_string());
    }
    serde_json::from_str(&body).map_err(|e| e.to_string())
}

pub fn run_media_action(action: &str) -> Result<(), String> {
    let json = serde_json::to_string(&MediaActionRequest {
        action: action.to_string(),
    })
    .map_err(|e| e.to_string())?;
    let (code, _) = local_http("POST", "/local/media", Some(&json))?;
    if code == 204 || code == 200 {
        Ok(())
    } else {
        Err("Acción multimedia inválida".to_string())
    }
}

pub fn start_daemon_service() -> bool {
    Command::new("systemctl")
        .args(["--user", "enable", "--now", "maca-connectd.service"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn open_folder(dir: &str) {
    if Path::new("/usr/local/bin/maca-files").is_file() {
        let _ = Command::new("/usr/local/bin/maca-files")
            .arg(dir)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    } else {
        let _ = Command::new("xdg-open")
            .arg(dir)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}

pub fn open_file(path: &str) {
    let _ = Command::new("xdg-open")
        .arg(path)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

pub fn pick_files_native() -> Vec<PathBuf> {
    if let Ok(out) = Command::new("zenity")
        .args([
            "--file-selection",
            "--multiple",
            "--separator=\n",
            "--title=Enviar archivos al teléfono",
        ])
        .output()
    {
        if out.status.success() {
            return String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter(|l| !l.trim().is_empty())
                .map(|l| PathBuf::from(l.trim()))
                .collect();
        }
        return Vec::new();
    }

    let py_dialog = r#"
import gi
gi.require_version("Gtk", "3.0")
from gi.repository import Gtk
dlg = Gtk.FileChooserDialog(title="Enviar archivos al teléfono", action=Gtk.FileChooserAction.OPEN)
dlg.add_buttons(Gtk.STOCK_CANCEL, Gtk.ResponseType.CANCEL, "Enviar", Gtk.ResponseType.OK)
dlg.set_select_multiple(True)
if dlg.run() == Gtk.ResponseType.OK:
    for p in dlg.get_filenames():
        print(p)
dlg.destroy()
"#;
    if let Ok(out) = Command::new("python3").args(["-c", py_dialog]).output() {
        if out.status.success() {
            return String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter(|l| !l.trim().is_empty())
                .map(|l| PathBuf::from(l.trim()))
                .collect();
        }
    }
    Vec::new()
}


pub fn seek_media(position_secs: f64) -> Result<(), String> {
    let json = serde_json::to_string(&MediaSeekRequest { position_secs })
        .map_err(|e| e.to_string())?;
    let (code, _) = local_http("POST", "/local/media/seek", Some(&json))?;
    if code == 204 || code == 200 {
        Ok(())
    } else {
        Err("No se pudo mover la posición".to_string())
    }
}

pub fn copy_image_to_clipboard(path: &str) -> Result<(), String> {
    let p = Path::new(path);
    if !p.is_file() {
        return Err("La imagen no existe".to_string());
    }
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    let png_bytes = if ext == "png" {
        fs::read(p).map_err(|e| format!("No se pudo leer la imagen: {}", e))?
    } else {
        let out = Command::new("ffmpeg")
            .args(["-v", "error", "-i", path, "-frames:v", "1", "-f", "image2pipe", "-vcodec", "png", "-"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()
            .map_err(|e| format!("No se pudo convertir imagen con ffmpeg: {}", e))?;
        if !out.status.success() || out.stdout.is_empty() {
            return Err("No se pudo preparar la imagen para el portapapeles".to_string());
        }
        out.stdout
    };

    let mut child = Command::new("xclip")
        .args(["-selection", "clipboard", "-t", "image/png", "-i"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("No se pudo ejecutar xclip: {}", e))?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(&png_bytes)
            .map_err(|e| format!("Error enviando imagen a xclip: {}", e))?;
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err("xclip rechazó la imagen".to_string())
    }
}

pub fn extract_otp_code(text: &str) -> Option<String> {
    let lower = text.to_lowercase();
    let has_hint = ["código", "codigo", "code", "otp", "pin", "verific", "clave", "token", "seguridad", "acceso"]
        .iter()
        .any(|k| lower.contains(k));
    if !has_hint {
        return None;
    }
    for raw in text.split(|c: char| !c.is_ascii_alphanumeric() && c != '-') {
        let cleaned = raw.trim_start_matches("G-").trim_matches('-');
        let len = cleaned.len();
        if (4..=8).contains(&len) && cleaned.chars().all(|c| c.is_ascii_digit()) {
            return Some(cleaned.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_url_segments_safely() {
        assert_eq!(percent_encode_segment("foto playa 2026.jpg"), "foto%20playa%202026.jpg");
        assert_eq!(percent_encode_segment("abc-123_ok.png"), "abc-123_ok.png");
    }

    #[test]
    fn extracts_verification_otp_codes() {
        assert_eq!(extract_otp_code("Tu código de verificación es 482910."), Some("482910".to_string()));
        assert_eq!(extract_otp_code("Google verification code: G-904128"), Some("904128".to_string()));
        assert_eq!(extract_otp_code("Nos vemos a las 2026 en casa"), None);
    }
}

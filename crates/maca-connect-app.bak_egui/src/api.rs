use eframe::egui;
use maca_connect_proto::{
    FileEntry, PairTicket, ShareFileRequest, StatusResponse, WsEvent, DEFAULT_PORT,
};
use serde::Deserialize;
use std::{
    collections::HashMap,
    env, fs,
    io::{Read, Write},
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc::Sender,
    thread,
    time::Duration,
};

#[derive(Debug, Clone)]
pub struct LocalFileItem {
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
}

#[derive(Debug)]
pub enum UiMsg {
    Status(Result<StatusResponse, String>),
    PairTicket(Result<PairTicket, String>),
    Files {
        shared: Vec<LocalFileItem>,
        incoming: Vec<LocalFileItem>,
    },
    Toast {
        text: String,
        is_err: bool,
    },
    WsActivity(String),
    NeedRefresh,
}

#[derive(Deserialize, Default)]
struct DaemonStateDisk {
    #[serde(default)]
    shared_files: HashMap<String, String>,
}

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

pub fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{} B", bytes)
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else if bytes < 1024 * 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.2} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    }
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

pub fn read_local_files(incoming_dir: &str) -> (Vec<LocalFileItem>, Vec<LocalFileItem>) {
    let mut shared = Vec::new();
    if let Ok(home) = env::var("HOME") {
        let p = PathBuf::from(home).join(".config/maca/connect/state.json");
        if let Ok(txt) = fs::read_to_string(p) {
            if let Ok(st) = serde_json::from_str::<DaemonStateDisk>(&txt) {
                for (name, path) in st.shared_files {
                    if let Ok(meta) = fs::metadata(&path) {
                        if meta.is_file() {
                            shared.push(LocalFileItem {
                                name,
                                path,
                                size_bytes: meta.len(),
                            });
                        }
                    }
                }
            }
        }
    }
    shared.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    let mut incoming = Vec::new();
    if let Ok(entries) = fs::read_dir(incoming_dir) {
        let mut with_mtime = Vec::new();
        for entry in entries.flatten() {
            if let Ok(meta) = entry.metadata() {
                if meta.is_file() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.ends_with(".maca_part") {
                        continue;
                    }
                    let mtime = meta.modified().ok();
                    with_mtime.push((
                        mtime,
                        LocalFileItem {
                            name,
                            path: entry.path().to_string_lossy().to_string(),
                            size_bytes: meta.len(),
                        },
                    ));
                }
            }
        }
        with_mtime.sort_by(|a, b| b.0.cmp(&a.0));
        incoming = with_mtime.into_iter().take(25).map(|(_, it)| it).collect();
    }

    (shared, incoming)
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

pub fn spawn_ws_listener(ctx: egui::Context, tx: Sender<UiMsg>) {
    thread::spawn(move || {
        let port = daemon_port();
        let url = format!("ws://127.0.0.1:{}/local/ws", port);
        loop {
            if let Ok(stream) = TcpStream::connect(format!("127.0.0.1:{}", port)) {
                if let Ok((mut socket, _)) = tungstenite::client(url.as_str(), stream) {
                    let _ = tx.send(UiMsg::NeedRefresh);
                    ctx.request_repaint();
                    while let Ok(msg) = socket.read() {
                        if let tungstenite::Message::Text(txt) = msg {
                            if let Ok(ev) = serde_json::from_str::<WsEvent>(txt.as_str()) {
                                let label = match ev {
                                    WsEvent::Paired { device_name, .. } => {
                                        Some(format!("Dispositivo conectado: {}", device_name))
                                    }
                                    WsEvent::DeviceRevoked { device_id, .. } => {
                                        Some(format!("Dispositivo desvinculado ({})", device_id))
                                    }
                                    WsEvent::FilesUpdated => {
                                        Some("Lista de archivos actualizada en vivo".to_string())
                                    }
                                    WsEvent::ClipboardUpdated { preview, source, .. } => {
                                        let origen = if source == "pc" { "PC" } else { "Teléfono" };
                                        Some(format!("Portapapeles ({}): {}", origen, preview))
                                    }
                                    WsEvent::MediaUpdated { title, status, .. } => {
                                        if title.is_empty() {
                                            None
                                        } else {
                                            Some(format!("Multimedia ({}): {}", status, title))
                                        }
                                    }
                                    WsEvent::TelemetryUpdated { telemetry } => {
                                        Some(format!("Estado de {} actualizado", telemetry.device_name))
                                    }
                                    WsEvent::PhoneNotification { notification } => {
                                        Some(format!("{}: {}", notification.app_name, notification.title))
                                    }
                                };
                                if let Some(text) = label {
                                    let _ = tx.send(UiMsg::WsActivity(text));
                                }
                                let _ = tx.send(UiMsg::NeedRefresh);
                                ctx.request_repaint();
                            }
                        } else if matches!(msg, tungstenite::Message::Close(_)) {
                            break;
                        }
                    }
                }
            }
            thread::sleep(Duration::from_secs(2));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_segments_and_formats_sizes() {
        assert_eq!(percent_encode_segment("mi foto 1.jpg"), "mi%20foto%201.jpg");
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(2048), "2.0 KB");
    }
}

use serde::{Deserialize, Serialize};
use maca_connect_proto::{
    ClipboardEntry, ClipboardPayload, FileEntry, LocalFilesResponse, MediaActionRequest,
    MediaSeekRequest,
    MediaStatus, PairTicket, PhoneNotification, PhoneTelemetry, ShareFileRequest, StatusResponse,
    NightLightRequest, PowerActionRequest, ScreenshotResponse, SystemStats, sanitize_filename, ThemeAccent, DEFAULT_PORT,
};
use std::{
    env, fs,
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioSinkInfo {
    pub name: String,
    pub description: String,
    pub is_default: bool,
}

#[derive(Serialize)]
struct SetAudioSinkBody<'a> {
    name: &'a str,
}

pub fn fetch_system_stats() -> Result<SystemStats, String> {
    let (status, body) = local_http("GET", "/local/system/stats", None)?;
    if status != 200 {
        return Err(format!("Error obteniendo telemetría del sistema ({})", status));
    }
    serde_json::from_str(&body).map_err(|e| format!("JSON inválido de stats: {}", e))
}

pub fn set_night_light(enabled: bool) -> Result<(), String> {
    let payload = serde_json::to_string(&NightLightRequest { enabled }).map_err(|e| e.to_string())?;
    let (status, _) = local_http("POST", "/local/system/night-light", Some(&payload))?;
    if status == 204 || status == 200 {
        Ok(())
    } else {
        Err(format!("No se pudo cambiar la luz nocturna ({})", status))
    }
}

pub fn run_power_action(action: &str) -> Result<(), String> {
    let payload = serde_json::to_string(&PowerActionRequest {
        action: action.to_string(),
    })
    .map_err(|e| e.to_string())?;
    let (status, _) = local_http("POST", "/local/system/power", Some(&payload))?;
    if status == 204 || status == 200 {
        Ok(())
    } else {
        Err(format!("Acción de energía rechazada ({})", status))
    }
}

pub fn fetch_audio_sinks() -> Result<Vec<AudioSinkInfo>, String> {
    let (status, body) = local_http("GET", "/local/audio/sinks", None)?;
    if status != 200 {
        return Err(format!("Error listando salidas de audio ({})", status));
    }
    serde_json::from_str(&body).map_err(|e| format!("JSON inválido de salidas de audio: {}", e))
}

pub fn set_audio_sink(name: &str) -> Result<(), String> {
    let payload = serde_json::to_string(&SetAudioSinkBody { name }).map_err(|e| e.to_string())?;
    let (status, _) = local_http("POST", "/local/audio/sinks", Some(&payload))?;
    if status == 204 || status == 200 {
        Ok(())
    } else {
        Err(format!("No se pudo activar la salida de audio ({})", status))
    }
}

pub fn take_screenshot() -> Result<ScreenshotResponse, String> {
    let (status, body) = local_http("POST", "/local/screenshot", Some("{}"))?;
    if status != 200 {
        return Err(format!("No se pudo capturar la pantalla ({}): {}", status, body.trim()));
    }
    serde_json::from_str(&body).map_err(|e| format!("JSON inválido de captura: {}", e))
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


#[derive(Debug, Clone, Serialize)]
pub struct ScrcpyStatus {
    pub scrcpy_installed: bool,
    pub adb_installed: bool,
    pub device_connected: bool,
    pub device_label: String,
}

pub fn parse_adb_devices_output(raw: &str) -> Option<String> {
    for line in raw.lines().skip(1) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let serial = parts.next()?;
        let state = parts.next().unwrap_or("");
        if state != "device" {
            continue;
        }
        for tok in parts {
            if let Some(model) = tok.strip_prefix("model:") {
                let clean = model.replace('_', " ");
                if !clean.is_empty() {
                    return Some(clean);
                }
            }
        }
        return Some(serial.to_string());
    }
    None
}

static SCRCPY_CACHE: OnceLock<Mutex<Option<(Instant, ScrcpyStatus)>>> = OnceLock::new();

pub fn invalidate_scrcpy_cache() {
    let lock = SCRCPY_CACHE.get_or_init(|| Mutex::new(None));
    if let Ok(mut guard) = lock.lock() {
        *guard = None;
    }
}

pub fn check_scrcpy_status_cached() -> ScrcpyStatus {
    let lock = SCRCPY_CACHE.get_or_init(|| Mutex::new(None));
    if let Ok(guard) = lock.lock() {
        if let Some((ts, ref cached)) = *guard {
            if ts.elapsed() < Duration::from_secs(25) {
                return cached.clone();
            }
        }
    }
    let fresh = check_scrcpy_status();
    if let Ok(mut guard) = lock.lock() {
        *guard = Some((Instant::now(), fresh.clone()));
    }
    fresh
}

pub fn check_scrcpy_status() -> ScrcpyStatus {
    let scrcpy_installed = Command::new("scrcpy")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    let adb_out = Command::new("adb").args(["devices", "-l"]).output().ok();
    let adb_installed = adb_out.as_ref().map(|o| o.status.success()).unwrap_or(false);
    let device_label = adb_out
        .as_ref()
        .filter(|o| o.status.success())
        .and_then(|o| parse_adb_devices_output(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default();

    ScrcpyStatus {
        scrcpy_installed,
        adb_installed,
        device_connected: !device_label.is_empty(),
        device_label,
    }
}

pub fn launch_scrcpy() -> Result<String, String> {
    let st = check_scrcpy_status();
    if !st.scrcpy_installed {
        return Err("scrcpy no está instalado (sudo pacman -Syu scrcpy)".to_string());
    }
    if !st.device_connected {
        return Err("Conecta tu teléfono por USB (depuración USB) o ADB Wi-Fi".to_string());
    }
    Command::new("scrcpy")
        .args([
            "--window-title",
            "Maca Phone Mirror",
            "--stay-awake",
            "--window-borderless",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("No se pudo abrir scrcpy: {}", e))?;
    Ok(st.device_label)
}

pub fn delete_incoming_file(name: &str) -> Result<(), String> {
    let clean = sanitize_filename(name).ok_or_else(|| "Nombre de archivo inválido".to_string())?;
    let st = fetch_status()?;
    let base = fs::canonicalize(&st.incoming_dir).map_err(|e| e.to_string())?;
    let target = fs::canonicalize(base.join(&clean)).map_err(|_| "Archivo no encontrado".to_string())?;
    if !target.starts_with(&base) || !target.is_file() {
        return Err("Ruta fuera de Descargas/MacaConnect".to_string());
    }
    fs::remove_file(&target).map_err(|e| format!("No se pudo eliminar: {}", e))
}


#[derive(Debug, Clone, Serialize)]
pub struct AudioVolumeState {
    pub percent: u8,
    pub muted: bool,
    pub available: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct InstallProgressEvent {
    pub stage: String,
    pub message: String,
    pub running: bool,
    pub success: Option<bool>,
}

pub fn parse_wpctl_volume(raw: &str) -> Option<(u8, bool)> {
    let idx = raw.find("Volume:")?;
    let rest = raw[idx + 7..].trim();
    let num_str = rest.split_whitespace().next()?;
    let val: f32 = num_str.parse().ok()?;
    let pct = (val * 100.0).round().clamp(0.0, 100.0) as u8;
    let muted = raw.to_ascii_uppercase().contains("MUTED");
    Some((pct, muted))
}

pub fn parse_pactl_volume(raw: &str) -> Option<u8> {
    for tok in raw.split_whitespace() {
        if let Some(num) = tok.strip_suffix('%') {
            if let Ok(v) = num.parse::<u16>() {
                return Some(v.min(100) as u8);
            }
        }
    }
    None
}

pub fn get_system_volume() -> AudioVolumeState {
    if let Ok(out) = Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .output()
    {
        if out.status.success() {
            if let Some((percent, muted)) =
                parse_wpctl_volume(&String::from_utf8_lossy(&out.stdout))
            {
                return AudioVolumeState {
                    percent,
                    muted,
                    available: true,
                };
            }
        }
    }

    if let Ok(out) = Command::new("pactl")
        .args(["get-sink-volume", "@DEFAULT_SINK@"])
        .output()
    {
        if out.status.success() {
            if let Some(percent) = parse_pactl_volume(&String::from_utf8_lossy(&out.stdout)) {
                let muted = Command::new("pactl")
                    .args(["get-sink-mute", "@DEFAULT_SINK@"])
                    .output()
                    .ok()
                    .filter(|o| o.status.success())
                    .map(|o| String::from_utf8_lossy(&o.stdout).to_lowercase().contains("yes"))
                    .unwrap_or(false);
                return AudioVolumeState {
                    percent,
                    muted,
                    available: true,
                };
            }
        }
    }

    AudioVolumeState {
        percent: 0,
        muted: false,
        available: false,
    }
}

pub fn set_system_volume(percent: u8) -> Result<AudioVolumeState, String> {
    let clamped = percent.min(100);
    let arg = format!("{}%", clamped);

    let ok_wpctl = Command::new("wpctl")
        .args(["set-volume", "-l", "1.0", "@DEFAULT_AUDIO_SINK@", &arg])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    let ok = if ok_wpctl {
        true
    } else {
        Command::new("pactl")
            .args(["set-sink-volume", "@DEFAULT_SINK@", &arg])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    };

    if !ok {
        return Err("No se pudo ajustar el volumen del sistema".to_string());
    }

    let mut st = get_system_volume();
    if !st.available {
        st.percent = clamped;
        st.available = true;
    }
    Ok(st)
}

pub fn toggle_system_mute() -> Result<AudioVolumeState, String> {
    let ok_wpctl = Command::new("wpctl")
        .args(["set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    let ok = if ok_wpctl {
        true
    } else {
        Command::new("pactl")
            .args(["set-sink-mute", "@DEFAULT_SINK@", "toggle"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    };

    if !ok {
        return Err("No se pudo alternar el silencio".to_string());
    }
    Ok(get_system_volume())
}

pub fn install_mirror_deps<F>(mut on_progress: F) -> Result<(), String>
where
    F: FnMut(&str, &str),
{
    let current = check_scrcpy_status();
    if current.scrcpy_installed && current.adb_installed {
        on_progress("done", "Complemento de pantalla ya instalado");
        return Ok(());
    }

    on_progress("auth", "Esperando autorización en Maca OS...");

    let mut child = Command::new("pkexec")
        .args([
            "/usr/bin/pacman",
            "-Syu",
            "--needed",
            "--noconfirm",
            "scrcpy",
            "android-tools",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("No se pudo lanzar el instalador gráfico (pkexec): {}", e))?;

    let stderr_handle = child.stderr.take().map(|err| {
        std::thread::spawn(move || {
            let mut buf = String::new();
            let mut r = err;
            let _ = r.read_to_string(&mut buf);
            buf
        })
    });

    if let Some(stdout) = child.stdout.take() {
        let reader = BufReader::new(stdout);
        for line in reader.lines().map_while(Result::ok) {
            let low = line.to_lowercase();
            if low.contains("sincronizando") || low.contains("synchronizing") {
                on_progress("sync", "Sincronizando repositorios de Maca OS...");
            } else if low.contains("descargando")
                || low.contains("downloading")
                || low.contains("obteniendo")
                || low.contains("retrieving")
            {
                on_progress("download", "Descargando scrcpy y herramientas ADB...");
            } else if low.contains("comprobando") || low.contains("checking") {
                on_progress("verify", "Verificando paquetes descargados...");
            } else if low.contains("instalando")
                || low.contains("installing")
                || low.contains("actualizando")
                || low.contains("upgrading")
            {
                on_progress("install", "Instalando complemento de pantalla...");
            }
        }
    }

    let status = child
        .wait()
        .map_err(|e| format!("Error esperando al instalador: {}", e))?;
    let err_txt = stderr_handle
        .and_then(|h| h.join().ok())
        .unwrap_or_default();

    if status.success() {
        invalidate_scrcpy_cache();
        let after = check_scrcpy_status();
        if after.scrcpy_installed {
            on_progress("done", "Complemento instalado · Pantalla lista");
            return Ok(());
        }
        return Err("La instalación terminó pero scrcpy no aparece disponible".to_string());
    }

    match status.code() {
        Some(126) | Some(127) => Err("Instalación cancelada por el usuario".to_string()),
        _ => {
            let detail = err_txt
                .lines()
                .rev()
                .find(|l| !l.trim().is_empty())
                .unwrap_or("No se pudo completar la instalación")
                .trim()
                .to_string();
            Err(detail)
        }
    }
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

    #[test]
    fn parses_adb_connected_device_model() {
        let sample = "List of devices attached
R5CX40ABCD1	device usb:1-2 product:a35x model:SM_A356E device:a35x
";
        assert_eq!(parse_adb_devices_output(sample), Some("SM A356E".to_string()));
        assert_eq!(parse_adb_devices_output("List of devices attached

"), None);
    }

    #[test]
    fn parses_wpctl_and_pactl_volume_outputs() {
        assert_eq!(parse_wpctl_volume("Volume: 0.65"), Some((65, false)));
        assert_eq!(parse_wpctl_volume("Volume: 0.42 [MUTED]"), Some((42, true)));
        assert_eq!(parse_wpctl_volume("Volume: 1.25"), Some((100, false)));
        assert_eq!(
            parse_pactl_volume("Volume: front-left: 42598 /  65% / -11.21 dB, front-right: 42598 /  65%"),
            Some(65)
        );
    }
}

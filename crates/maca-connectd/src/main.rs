mod phone;
use maca_connect_proto::{
    LocalFilesResponse, PhoneNotification, PhoneNotificationPush, PhoneTelemetry,
    PhoneTelemetryUpdate, UdpInfoResponse, DEFAULT_UDP_PORT,
};
mod audio;
mod input;
mod screen;
mod system;
mod web_ui;

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        ConnectInfo, DefaultBodyLimit, Multipart, Path, Query, State,
    },
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{Html, IntoResponse},
    routing::{delete, get, post},
    Json, Router,
};
use input::{press_key, run_gesture, type_text, InputEngine};
use maca_connect_proto::{
    hex_encode, is_valid_http_url, sanitize_filename, ClipboardEntry, ClipboardPayload, FileEntry,
    GestureRequest, KeyboardKeyRequest, KeyboardTextRequest, LevelRequest, MediaActionRequest,
    MacroItem, MediaSeekRequest, MediaStatus, NightLightRequest, NotifyRequest, OpenUrlRequest,
    PairExchangeRequest, PairExchangeResponse, PairTicket, PairedDevice, PowerActionRequest,
    PublicDevice, RunMacroRequest, ScreenshotResponse, ShareFileRequest, StatusResponse,
    SystemStats, ThemeAccent, UploadResponse,
    WsClientCommand, WsEvent, DEFAULT_PORT, MDNS_SERVICE_TYPE,
};
use mdns_sd::{ServiceDaemon, ServiceInfo};
use qrcode::{Color as QrColor, QrCode};
use screen::{preset_from_name, spawn_screen_stream};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    env, fs,
    io::Write,
    net::{SocketAddr, UdpSocket},
    os::unix::fs::PermissionsExt,
    path::{Path as StdPath, PathBuf},
    process::Stdio,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};
use system::{
    capture_screenshot, current_local_art_path, desktop_env_cmd, exec_media_action,
    exec_power_action, list_stream_deck_macros, open_url_in_browser, read_maca_theme_accent,
    read_media_status, read_pc_clipboard, ring_pc, run_stream_deck_macro, seek_media_position,
    send_desktop_notify, set_volume_percent, SystemMonitor,
};
use tokio::{
    io::AsyncWriteExt,
    net::TcpListener,
    sync::{broadcast, RwLock},
};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct PersistedState {
    devices: Vec<PairedDevice>,
    shared_files: HashMap<String, String>,
}

#[derive(Debug, Clone)]
struct PendingPair {
    code: String,
    pin: String,
    expires_at: u64,
}

struct AppState {
    port: u16,
    host_name: String,
    mdns_active: bool,
    state_path: PathBuf,
    incoming_dir: PathBuf,
    screenshot_path: PathBuf,
    data: RwLock<PersistedState>,
    pending_pair: RwLock<Option<PendingPair>>,
    clip_history: RwLock<Vec<ClipboardEntry>>,
    telemetry: RwLock<HashMap<String, PhoneTelemetry>>,
    phone_notifications: RwLock<Vec<PhoneNotification>>,
    events_tx: broadcast::Sender<String>,
    input: InputEngine,
    sys: SystemMonitor,
}

#[derive(Deserialize)]
struct TokenQuery {
    token: Option<String>,
    quality: Option<String>,
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn random_hex(len_bytes: usize) -> String {
    let mut buf = vec![0u8; len_bytes];
    let _ = getrandom::getrandom(&mut buf);
    hex_encode(&buf)
}

fn random_pin_6() -> String {
    let mut buf = [0u8; 4];
    let _ = getrandom::getrandom(&mut buf);
    let num = u32::from_le_bytes(buf) % 1_000_000;
    format!("{:06}", num)
}

fn build_qr_svg(data: &str) -> String {
    let Ok(code) = QrCode::new(data.as_bytes()) else {
        return String::new();
    };
    let w = code.width();
    let quiet = 3usize;
    let total = w + quiet * 2;
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {0} {0}\" width=\"260\" height=\"260\" shape-rendering=\"crispEdges\">\
         <rect width=\"{0}\" height=\"{0}\" rx=\"2\" fill=\"#ffffff\"/>",
        total
    );
    let colors = code.to_colors();
    for y in 0..w {
        for x in 0..w {
            if matches!(colors[y * w + x], QrColor::Dark) {
                svg.push_str(&format!(
                    "<rect x=\"{}\" y=\"{}\" width=\"1\" height=\"1\" fill=\"#0b1020\"/>",
                    x + quiet,
                    y + quiet
                ));
            }
        }
    }
    svg.push_str("</svg>");
    svg
}

fn start_mdns(host_name: &str, port: u16) -> Option<ServiceDaemon> {
    let mdns = ServiceDaemon::new().ok()?;
    let label: String = host_name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    let host_label = if label.is_empty() {
        "maca-os".to_string()
    } else {
        label.to_lowercase()
    };
    let mdns_host = format!("{}.local.", host_label);
    let props = HashMap::from([
        ("version".to_string(), env!("CARGO_PKG_VERSION").to_string()),
        ("host".to_string(), host_name.to_string()),
    ]);
    let info = ServiceInfo::new(MDNS_SERVICE_TYPE, host_name, &mdns_host, "", port, props)
        .ok()?
        .enable_addr_auto();
    mdns.register(info).ok()?;
    Some(mdns)
}

fn detect_lan_ip() -> String {
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("1.1.1.1:80").is_ok() {
            if let Ok(addr) = sock.local_addr() {
                if !addr.ip().is_loopback() {
                    return addr.ip().to_string();
                }
            }
        }
    }
    "127.0.0.1".to_string()
}

fn read_hostname() -> String {
    fs::read_to_string("/etc/hostname")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Maca OS".to_string())
}

fn default_dirs() -> (PathBuf, PathBuf) {
    let home = env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    let home_p = PathBuf::from(&home);
    let cfg_dir = home_p.join(".config/maca/connect");
    let _ = fs::create_dir_all(&cfg_dir);
    let state_path = cfg_dir.join("state.json");

    let dl_base = if home_p.join("Descargas").is_dir() {
        home_p.join("Descargas")
    } else {
        home_p.join("Downloads")
    };
    let incoming_dir = dl_base.join("MacaConnect");
    let _ = fs::create_dir_all(&incoming_dir);

    (state_path, incoming_dir)
}

fn load_state(path: &StdPath) -> PersistedState {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_state(path: &StdPath, data: &PersistedState) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("json.tmp");
    let text = serde_json::to_string_pretty(data).map_err(|e| e.to_string())?;
    fs::write(&tmp, text).map_err(|e| e.to_string())?;
    let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600));
    fs::rename(&tmp, path).map_err(|e| e.to_string())
}

fn broadcast_event(state: &AppState, ev: &WsEvent) {
    if let Ok(json) = serde_json::to_string(ev) {
        let _ = state.events_tx.send(json);
    }
}

fn broadcast_media(state: &AppState) {
    let m = read_media_status();
    broadcast_event(
        state,
        &WsEvent::MediaUpdated {
            status: m.status,
            title: m.title,
            artist: m.artist,
            art_url: m.art_url,
            has_local_art: m.has_local_art,
            volume_percent: m.volume_percent,
            muted: m.muted,
            position_secs: m.position_secs,
            length_secs: m.length_secs,
        },
    );
}

async fn push_clip_history(state: &AppState, text: &str, source: &str) {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return;
    }
    let stored: String = trimmed.chars().take(1000).collect();
    let mut hist = state.clip_history.write().await;
    if hist.first().map(|e| e.text.as_str()) == Some(stored.as_str()) {
        return;
    }
    hist.retain(|e| e.text != stored);
    hist.insert(
        0,
        ClipboardEntry {
            text: stored,
            source: source.to_string(),
            timestamp: now_unix(),
        },
    );
    hist.truncate(8);
}

fn extract_token(headers: &HeaderMap, q_token: Option<&str>) -> Option<String> {
    if let Some(auth) = headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()) {
        if let Some(tok) = auth.strip_prefix("Bearer ") {
            return Some(tok.trim().to_string());
        }
    }
    q_token.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

async fn authorized_device(
    state: &AppState,
    headers: &HeaderMap,
    q_token: Option<&str>,
) -> Option<PairedDevice> {
    let tok = extract_token(headers, q_token)?;
    let guard = state.data.read().await;
    guard.devices.iter().find(|d| d.token == tok).cloned()
}

async fn is_authorized(state: &AppState, headers: &HeaderMap, q_token: Option<&str>) -> bool {
    let Some(tok) = extract_token(headers, q_token) else {
        return false;
    };
    let guard = state.data.read().await;
    guard.devices.iter().any(|d| d.token == tok)
}

fn require_loopback(addr: SocketAddr) -> Result<(), (StatusCode, String)> {
    if addr.ip().is_loopback() {
        Ok(())
    } else {
        Err((StatusCode::FORBIDDEN, "Solo permitido desde localhost".to_string()))
    }
}

fn build_status(state: &AppState, data: &PersistedState) -> StatusResponse {
    let devices = data
        .devices
        .iter()
        .map(|d| PublicDevice {
            id: d.id.clone(),
            name: d.name.clone(),
            paired_at: d.paired_at,
        })
        .collect();
    StatusResponse {
        version: env!("CARGO_PKG_VERSION").to_string(),
        host_name: state.host_name.clone(),
        lan_ip: detect_lan_ip(),
        port: state.port,
        mdns_active: state.mdns_active,
        paired_count: data.devices.len(),
        devices,
        incoming_dir: state.incoming_dir.to_string_lossy().to_string(),
        shared_count: data.shared_files.len(),
    }
}

fn handle_binary_input(state: &AppState, b: &[u8]) {
    match b {
        [0x01, xh, xl, yh, yl] => {
            let dx = i16::from_be_bytes([*xh, *xl]) as i32;
            let dy = i16::from_be_bytes([*yh, *yl]) as i32;
            state.input.move_rel(dx, dy);
        }
        [0x02, xh, xl, yh, yl] => {
            let dx = i16::from_be_bytes([*xh, *xl]) as i32;
            let dy = i16::from_be_bytes([*yh, *yl]) as i32;
            state.input.scroll(dx, dy);
        }
        [0x03, btn] => state.input.click_code(*btn),
        [0x04, btn] => state.input.button_down_code(*btn),
        [0x05, btn] => state.input.button_up_code(*btn),
        [0x06, xh, xl, yh, yl] => {
            let nx = u16::from_be_bytes([*xh, *xl]);
            let ny = u16::from_be_bytes([*yh, *yl]);
            state.input.move_abs_norm(nx, ny);
        }
        [0x07, btn, xh, xl, yh, yl] => {
            let nx = u16::from_be_bytes([*xh, *xl]);
            let ny = u16::from_be_bytes([*yh, *yl]);
            state.input.click_abs_norm(*btn, nx, ny);
        }
        _ => {}
    }
}

async fn handle_text_command(state: &AppState, socket: &mut WebSocket, txt: &str) {
    if let Ok(cmd) = serde_json::from_str::<WsClientCommand>(txt) {
        match cmd {
            WsClientCommand::Move { dx, dy } => state.input.move_rel(dx, dy),
            WsClientCommand::Click { button } => state.input.click(&button),
            WsClientCommand::ButtonDown { button } => state.input.button_down(&button),
            WsClientCommand::ButtonUp { button } => state.input.button_up(&button),
            WsClientCommand::Scroll { dx, dy } => state.input.scroll(dx, dy),
            WsClientCommand::Key { key } => {
                let _ = press_key(&key);
            }
            WsClientCommand::Text { text } => {
                let _ = type_text(&text);
            }
            WsClientCommand::Gesture { gesture } => {
                let _ = run_gesture(&gesture);
            }
            WsClientCommand::Media { action } => {
                if exec_media_action(&action) {
                    broadcast_media(state);
                }
            }
            WsClientCommand::Volume { percent } => {
                set_volume_percent(percent);
                broadcast_media(state);
            }
            WsClientCommand::Ping => {
                let _ = socket.send(Message::text("{\"type\":\"pong\"}")).await;
            }
        }
    }
}

#[derive(Debug, Deserialize)]
struct PairLandingQuery {
    #[serde(default)]
    code: String,
    #[serde(default)]
    pin: String,
    #[serde(default)]
    pair: String,
}

fn locate_apk_path() -> Option<std::path::PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(home) = env::var("HOME") {
        let h = std::path::PathBuf::from(home);
        candidates.push(h.join(".local/share/maca-connect/maca-connect.apk"));
        candidates.push(h.join("dev/maca-connect/android/app/build/outputs/apk/debug/app-debug.apk"));
    }
    candidates.push(std::path::PathBuf::from("/usr/local/share/maca-connect/maca-connect.apk"));
    candidates.into_iter().find(|path| path.is_file())
}

async fn api_download_apk() -> Result<impl IntoResponse, (StatusCode, String)> {
    let Some(apk_path) = locate_apk_path() else {
        return Err((
            StatusCode::NOT_FOUND,
            "APK no encontrado en este equipo. Compílalo primero en Maca OS.".to_string(),
        ));
    };
    let bytes = tokio::fs::read(&apk_path)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("No se pudo leer APK: {}", e)))?;
    Ok((
        [
            (header::CONTENT_TYPE, "application/vnd.android.package-archive"),
            (header::CONTENT_DISPOSITION, "attachment; filename=\"maca-connect.apk\""),
        ],
        bytes,
    ))
}

async fn pair_landing_page(
    State(state): State<Arc<AppState>>,
    Query(q): Query<PairLandingQuery>,
) -> Html<String> {
    let host = detect_lan_ip();
    let port = state.port;
    let code = if !q.code.trim().is_empty() {
        q.code.trim().to_string()
    } else {
        q.pair.trim().to_string()
    };
    let pin = q.pin.trim().to_string();
    let has_apk = locate_apk_path().is_some();
    let intent_uri = format!(
        "intent://pair?host={host}&port={port}&code={code}#Intent;scheme=macaconnect;package=org.macaos.connect;end"
    );
    let custom_uri = format!("macaconnect://pair?host={host}&port={port}&code={code}");
    let web_uri = if code.is_empty() {
        "/".to_string()
    } else {
        format!("/?pair={code}")
    };
    let pin_html = if pin.is_empty() {
        String::new()
    } else {
        format!("<div class=\"pin\">PIN: <b>{pin}</b></div>")
    };
    let apk_btn = if has_apk {
        "<a class=\"btn sec\" href=\"/download/maca-connect.apk\">Descargar Maca Connect (.APK)</a>"
    } else {
        "<div class=\"note\">Compila el APK en tu PC para activar la descarga directa aquí.</div>"
    };

    let html = format!(r##"<!DOCTYPE html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
  <title>Maca Optical Deck · Enlace</title>
  <style>
    *{{box-sizing:border-box}}
    body{{margin:0;min-height:100vh;display:grid;place-items:center;padding:20px;font-family:Inter,system-ui,sans-serif;color:#f5f7fa;background:radial-gradient(circle at 20% 10%,#252b38,#0d1017 65%)}}
    .card{{width:100%;max-width:400px;padding:22px;border-radius:22px;background:linear-gradient(175deg,rgba(45,50,64,.88),rgba(18,21,28,.96));border:1px solid rgba(255,255,255,.22);box-shadow:0 24px 60px rgba(0,0,0,.6)}}
    .pill{{display:inline-flex;align-items:center;gap:8px;padding:6px 12px;border-radius:999px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);font-size:11px;font-weight:700;letter-spacing:.9px}}
    .dot{{width:8px;height:8px;border-radius:50%;background:#34d399;box-shadow:0 0 10px #34d399}}
    h1{{margin:16px 0 6px;font-size:21px}}
    p{{margin:0 0 16px;font-size:13px;color:#9aa3b5;line-height:1.45}}
    .oled{{background:#050608;border:1px solid rgba(255,255,255,.12);border-radius:14px;padding:12px 14px;margin-bottom:16px;font-family:ui-monospace,monospace;font-size:12px;color:#7dcfff}}
    .pin{{margin-top:6px;color:#f5f7fa;font-size:16px;letter-spacing:2px}}
    .btn{{display:block;width:100%;text-align:center;text-decoration:none;padding:13px 16px;border-radius:999px;font-size:14px;font-weight:700;margin-bottom:10px}}
    .btn.pri{{background:linear-gradient(180deg,#f5f7fa,#d5dce8);color:#090b10}}
    .btn.sec{{background:rgba(125,207,255,.14);color:#7dcfff;border:1px solid rgba(125,207,255,.45)}}
    .link{{display:block;text-align:center;margin-top:8px;font-size:12px;color:#8c94a6;text-decoration:none}}
    .note{{font-size:12px;color:#8c94a6;text-align:center;margin:8px 0}}
  </style>
</head>
<body>
  <div class="card">
    <div class="pill"><span class="dot"></span> MACA OPTICAL DECK</div>
    <h1>Enlazar con tu PC</h1>
    <p>Abre la app nativa de Maca Connect para conectar al instante por Wi-Fi, o descárgala directo desde tu laptop.</p>
    <div class="oled">
      <div>EQUIPO · {host}:{port}</div>
      {pin_html}
    </div>
    <a class="btn pri" id="open-app" href="{intent_uri}">Abrir en Maca Connect</a>
    {apk_btn}
    <a class="link" href="{web_uri}">Usar interfaz web sin instalar</a>
  </div>
  <script>
    if (/Android/i.test(navigator.userAgent) && "{code}" !== "") {{
      setTimeout(function() {{ window.location.href = "{custom_uri}"; }}, 350);
    }}
  </script>
</body>
</html>"##);
    Html(html)
}

async fn index_html() -> Html<&'static str> {
    Html(web_ui::MOBILE_HTML)
}

async fn pwa_manifest() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "application/manifest+json; charset=utf-8")],
        web_ui::PWA_MANIFEST,
    )
}

async fn app_css() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/css; charset=utf-8"),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        web_ui::APP_CSS,
    )
}

async fn app_js() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "application/javascript; charset=utf-8"),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        web_ui::APP_JS,
    )
}

async fn app_icon_svg() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "image/svg+xml; charset=utf-8")],
        web_ui::APP_ICON_SVG,
    )
}

async fn local_status(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<StatusResponse>, (StatusCode, String)> {
    require_loopback(addr)?;
    let data = state.data.read().await;
    Ok(Json(build_status(&state, &data)))
}

async fn local_system_stats(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<SystemStats>, (StatusCode, String)> {
    require_loopback(addr)?;
    let st = state.clone();
    let stats = tokio::task::spawn_blocking(move || st.sys.stats())
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(stats))
}

async fn local_set_night_light(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<AppState>>,
    Json(req): Json<NightLightRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    require_loopback(addr)?;
    state.sys.set_night_light(req.enabled);
    Ok(StatusCode::NO_CONTENT)
}

async fn local_power(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Json(req): Json<PowerActionRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    require_loopback(addr)?;
    if exec_power_action(&req.action) {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err((StatusCode::BAD_REQUEST, "Acción de energía inválida".to_string()))
    }
}

async fn local_list_audio_sinks(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
) -> Result<Json<Vec<audio::AudioSink>>, (StatusCode, String)> {
    require_loopback(addr)?;
    let sinks = tokio::task::spawn_blocking(audio::list_audio_sinks)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(sinks))
}

async fn local_set_audio_sink(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Json(req): Json<audio::SetSinkRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    require_loopback(addr)?;
    let name = req.name;
    let ok = tokio::task::spawn_blocking(move || audio::set_default_sink(&name))
        .await
        .unwrap_or(false);
    if ok {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err((StatusCode::BAD_REQUEST, "No se pudo cambiar la salida de audio".to_string()))
    }
}

async fn local_take_screenshot(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<ScreenshotResponse>, (StatusCode, String)> {
    require_loopback(addr)?;
    let path = state.screenshot_path.clone();
    let res = tokio::task::spawn_blocking(move || capture_screenshot(&path))
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(res))
}

async fn local_latest_screenshot(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<AppState>>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    require_loopback(addr)?;
    let bytes = tokio::fs::read(&state.screenshot_path)
        .await
        .map_err(|_| (StatusCode::NOT_FOUND, "Sin captura disponible".to_string()))?;
    let mut h = HeaderMap::new();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static("image/jpeg"));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok((h, bytes))
}

async fn local_create_pair(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<PairTicket>, (StatusCode, String)> {
    require_loopback(addr)?;
    let code = random_hex(12);
    let pin = random_pin_6();
    let ttl = 300u64;
    let host = detect_lan_ip();
    let url = format!("http://{}:{}/pair?code={}&pin={}", host, state.port, code, pin);
    let qr_svg = build_qr_svg(&url);

    let mut guard = state.pending_pair.write().await;
    *guard = Some(PendingPair {
        code: code.clone(),
        pin: pin.clone(),
        expires_at: now_unix() + ttl,
    });

    Ok(Json(PairTicket {
        code,
        pin,
        url,
        host,
        port: state.port,
        expires_in_secs: ttl,
        qr_svg,
    }))
}

async fn local_revoke_device(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<StatusCode, (StatusCode, String)> {
    require_loopback(addr)?;
    let mut data = state.data.write().await;
    let before = data.devices.len();
    data.devices.retain(|d| d.id != id);
    if data.devices.len() == before {
        return Err((StatusCode::NOT_FOUND, "Dispositivo no encontrado".to_string()));
    }
    let count = data.devices.len();
    save_state(&state.state_path, &data).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    drop(data);

    broadcast_event(
        &state,
        &WsEvent::DeviceRevoked {
            device_id: id,
            paired_count: count,
        },
    );
    Ok(StatusCode::NO_CONTENT)
}

async fn local_share_file(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<AppState>>,
    Json(req): Json<ShareFileRequest>,
) -> Result<Json<FileEntry>, (StatusCode, String)> {
    require_loopback(addr)?;
    let src = PathBuf::from(&req.path);
    let meta = fs::metadata(&src)
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("Archivo inválido: {}", e)))?;
    if !meta.is_file() {
        return Err((StatusCode::BAD_REQUEST, "La ruta no es un archivo regular".to_string()));
    }
    let clean_name = sanitize_filename(&req.path)
        .ok_or_else(|| (StatusCode::BAD_REQUEST, "Nombre de archivo inválido".to_string()))?;
    let abs = fs::canonicalize(&src).unwrap_or(src);

    let mut data = state.data.write().await;
    data.shared_files
        .insert(clean_name.clone(), abs.to_string_lossy().to_string());
    save_state(&state.state_path, &data).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    drop(data);

    broadcast_event(&state, &WsEvent::FilesUpdated);
    Ok(Json(FileEntry {
        name: clean_name,
        size_bytes: meta.len(),
        direction: "shared".to_string(),
    }))
}

async fn local_unshare_file(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<AppState>>,
    Path(name): Path<String>,
) -> Result<StatusCode, (StatusCode, String)> {
    require_loopback(addr)?;
    let clean = sanitize_filename(&name)
        .ok_or_else(|| (StatusCode::BAD_REQUEST, "Nombre inválido".to_string()))?;
    let mut data = state.data.write().await;
    if data.shared_files.remove(&clean).is_none() {
        return Err((StatusCode::NOT_FOUND, "Archivo no encontrado".to_string()));
    }
    save_state(&state.state_path, &data).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    drop(data);
    broadcast_event(&state, &WsEvent::FilesUpdated);
    Ok(StatusCode::NO_CONTENT)
}

async fn local_files(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<LocalFilesResponse>, (StatusCode, String)> {
    require_loopback(addr)?;
    let shared_map = {
        let data = state.data.read().await;
        data.shared_files.clone()
    };
    let incoming_dir = state.incoming_dir.clone();
    let res = tokio::task::spawn_blocking(move || phone::collect_local_files(&shared_map, &incoming_dir))
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(res))
}

async fn local_incoming_raw(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<AppState>>,
    Path(name): Path<String>,
) -> Result<impl IntoResponse, StatusCode> {
    if !addr.ip().is_loopback() {
        return Err(StatusCode::FORBIDDEN);
    }
    let clean = sanitize_filename(&name).ok_or(StatusCode::BAD_REQUEST)?;
    let target = state.incoming_dir.join(&clean);
    let bytes = tokio::fs::read(&target).await.map_err(|_| StatusCode::NOT_FOUND)?;
    let mut h = HeaderMap::new();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(phone::mime_for_filename(&clean)));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, max-age=30"));
    Ok((h, bytes))
}

async fn local_telemetry(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<PhoneTelemetry>>, (StatusCode, String)> {
    require_loopback(addr)?;
    let guard = state.telemetry.read().await;
    let mut list: Vec<PhoneTelemetry> = guard.values().cloned().collect();
    list.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    Ok(Json(list))
}

async fn local_notifications(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<PhoneNotification>>, (StatusCode, String)> {
    require_loopback(addr)?;
    let guard = state.phone_notifications.read().await;
    Ok(Json(guard.clone()))
}

async fn local_clear_notifications(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<AppState>>,
) -> Result<StatusCode, (StatusCode, String)> {
    require_loopback(addr)?;
    let mut guard = state.phone_notifications.write().await;
    guard.clear();
    Ok(StatusCode::NO_CONTENT)
}

async fn local_clip_history(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<ClipboardEntry>>, (StatusCode, String)> {
    require_loopback(addr)?;
    let hist = state.clip_history.read().await;
    Ok(Json(hist.clone()))
}

async fn local_set_clipboard(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<AppState>>,
    Json(payload): Json<ClipboardPayload>,
) -> Result<StatusCode, (StatusCode, String)> {
    require_loopback(addr)?;
    let text = payload.text.clone();
    tokio::task::spawn_blocking(move || {
        if let Ok(mut child) = desktop_env_cmd("xclip")
            .args(["-i", "-selection", "clipboard"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(text.as_bytes());
            }
            let _ = child.wait();
        }
    })
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    push_clip_history(&state, &payload.text, "pc").await;
    broadcast_event(
        &state,
        &WsEvent::ClipboardUpdated {
            preview: payload.text.chars().take(60).collect(),
            text: payload.text.chars().take(4000).collect(),
            source: "pc".to_string(),
        },
    );
    Ok(StatusCode::NO_CONTENT)
}

async fn local_theme(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
) -> Result<Json<ThemeAccent>, (StatusCode, String)> {
    require_loopback(addr)?;
    let theme = tokio::task::spawn_blocking(read_maca_theme_accent)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(theme))
}

async fn local_media(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
) -> Result<Json<MediaStatus>, (StatusCode, String)> {
    require_loopback(addr)?;
    let m = tokio::task::spawn_blocking(read_media_status)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(m))
}

async fn local_media_art(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
) -> Result<impl IntoResponse, StatusCode> {
    if !addr.ip().is_loopback() {
        return Err(StatusCode::FORBIDDEN);
    }
    let path = tokio::task::spawn_blocking(current_local_art_path)
        .await
        .ok()
        .flatten()
        .ok_or(StatusCode::NOT_FOUND)?;
    let bytes = tokio::fs::read(&path).await.map_err(|_| StatusCode::NOT_FOUND)?;
    let fname = path.file_name().and_then(|n| n.to_str()).unwrap_or("art.jpg");
    let mut h = HeaderMap::new();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(phone::mime_for_filename(fname)));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    Ok((h, bytes))
}

async fn local_media_seek(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<AppState>>,
    Json(req): Json<MediaSeekRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    require_loopback(addr)?;
    let pos = req.position_secs;
    let ok = tokio::task::spawn_blocking(move || seek_media_position(pos))
        .await
        .unwrap_or(false);
    if !ok {
        return Err((StatusCode::BAD_REQUEST, "Posición inválida".to_string()));
    }
    let st = state.clone();
    let _ = tokio::task::spawn_blocking(move || broadcast_media(&st)).await;
    Ok(StatusCode::NO_CONTENT)
}

async fn local_audio_spectrum_ws(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    ws: WebSocketUpgrade,
) -> Result<impl IntoResponse, StatusCode> {
    if !addr.ip().is_loopback() {
        return Err(StatusCode::FORBIDDEN);
    }
    Ok(ws.on_upgrade(handle_audio_spectrum_ws))
}

async fn local_media_action(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<AppState>>,
    Json(req): Json<MediaActionRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    require_loopback(addr)?;
    let act = req.action;
    let ok = tokio::task::spawn_blocking(move || exec_media_action(&act))
        .await
        .unwrap_or(false);
    if !ok {
        return Err((StatusCode::BAD_REQUEST, "Acción inválida".to_string()));
    }
    let st = state.clone();
    let _ = tokio::task::spawn_blocking(move || broadcast_media(&st)).await;
    Ok(StatusCode::NO_CONTENT)
}

async fn api_phone_telemetry(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<PhoneTelemetryUpdate>,
) -> Result<StatusCode, StatusCode> {
    let Some(dev) = authorized_device(&state, &headers, None).await else {
        return Err(StatusCode::UNAUTHORIZED);
    };
    let telemetry = PhoneTelemetry {
        device_id: dev.id.clone(),
        device_name: dev.name,
        battery_percent: req.battery_percent.map(|b| b.min(100)),
        charging: req.charging,
        wifi_ssid: req.wifi_ssid.chars().take(64).collect(),
        signal_level: req.signal_level.map(|s| s.min(100)),
        updated_at: now_unix(),
    };
    {
        let mut map = state.telemetry.write().await;
        map.insert(dev.id, telemetry.clone());
    }
    broadcast_event(&state, &WsEvent::TelemetryUpdated { telemetry });
    Ok(StatusCode::NO_CONTENT)
}

async fn api_phone_notifications(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<PhoneNotificationPush>,
) -> Result<StatusCode, StatusCode> {
    let Some(dev) = authorized_device(&state, &headers, None).await else {
        return Err(StatusCode::UNAUTHORIZED);
    };
    let app_name: String = if req.app_name.trim().is_empty() {
        "Teléfono".to_string()
    } else {
        req.app_name.trim().chars().take(48).collect()
    };
    let title: String = req.title.trim().chars().take(120).collect();
    let body: String = req.body.trim().chars().take(400).collect();
    if title.is_empty() && body.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let notif = PhoneNotification {
        id: random_hex(6),
        device_name: dev.name,
        app_name: app_name.clone(),
        title: title.clone(),
        body: body.clone(),
        timestamp: now_unix(),
    };
    {
        let mut list = state.phone_notifications.write().await;
        list.insert(0, notif.clone());
        list.truncate(40);
    }
    let summary = if title.is_empty() {
        app_name.clone()
    } else {
        format!("{} · {}", app_name, title)
    };
    send_desktop_notify(&summary, &body, false);
    broadcast_event(&state, &WsEvent::PhoneNotification { notification: notif });
    Ok(StatusCode::NO_CONTENT)
}

async fn api_udp_info(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<UdpInfoResponse>, StatusCode> {
    let Some(dev) = authorized_device(&state, &headers, None).await else {
        return Err(StatusCode::UNAUTHORIZED);
    };
    let udp_port: u16 = env::var("MACA_CONNECT_UDP_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_UDP_PORT);
    let tag = phone::token_tag_8(&dev.token);
    Ok(Json(UdpInfoResponse {
        udp_port,
        tag_hex: hex_encode(&tag),
    }))
}

async fn udp_input_loop(state: Arc<AppState>) {
    let udp_port: u16 = env::var("MACA_CONNECT_UDP_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_UDP_PORT);
    let Ok(sock) = tokio::net::UdpSocket::bind(("0.0.0.0", udp_port)).await else {
        eprintln!("Aviso: no se pudo abrir puerto UDP {}", udp_port);
        return;
    };
    let mut buf = [0u8; 64];
    while let Ok((len, _)) = sock.recv_from(&mut buf).await {
        let Some((tag, payload)) = phone::split_udp_packet(&buf[..len]) else {
            continue;
        };
        let authorized = {
            let guard = state.data.read().await;
            guard.devices.iter().any(|d| phone::token_tag_8(&d.token) == tag)
        };
        if authorized {
            handle_binary_input(&state, payload);
        }
    }
}

async fn local_ws(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<AppState>>,
    ws: WebSocketUpgrade,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    require_loopback(addr)?;
    Ok(ws.on_upgrade(move |socket| handle_ws(socket, state, false)))
}

async fn api_ws(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<TokenQuery>,
    ws: WebSocketUpgrade,
) -> Result<impl IntoResponse, StatusCode> {
    if !is_authorized(&state, &headers, q.token.as_deref()).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    Ok(ws.on_upgrade(move |socket| handle_ws(socket, state, true)))
}

async fn api_list_audio_sinks(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<Vec<audio::AudioSink>>, StatusCode> {
    if !is_authorized(&state, &headers, None).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let sinks = tokio::task::spawn_blocking(audio::list_audio_sinks)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(sinks))
}

async fn api_set_audio_sink(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<audio::SetSinkRequest>,
) -> Result<StatusCode, StatusCode> {
    if !is_authorized(&state, &headers, None).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let name = req.name;
    let ok = tokio::task::spawn_blocking(move || audio::set_default_sink(&name))
        .await
        .unwrap_or(false);
    if ok { Ok(StatusCode::NO_CONTENT) } else { Err(StatusCode::BAD_REQUEST) }
}

async fn api_audio_spectrum_ws(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<TokenQuery>,
    ws: WebSocketUpgrade,
) -> Result<impl IntoResponse, StatusCode> {
    if !is_authorized(&state, &headers, q.token.as_deref()).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    Ok(ws.on_upgrade(handle_audio_spectrum_ws))
}

async fn handle_audio_spectrum_ws(mut socket: WebSocket) {
    let mut handle = match audio::spawn_spectrum_stream() {
        Ok(h) => h,
        Err(_) => return,
    };
    loop {
        tokio::select! {
            changed = handle.rx.changed() => {
                if changed.is_err() {
                    break;
                }
                let bands = *handle.rx.borrow_and_update();
                if socket.send(Message::Binary(bands.to_vec().into())).await.is_err() {
                    break;
                }
            }
            incoming = socket.recv() => {
                match incoming {
                    Some(Ok(Message::Close(_))) | None => break,
                    _ => {}
                }
            }
        }
    }
}

async fn api_screen_ws(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<TokenQuery>,
    ws: WebSocketUpgrade,
) -> Result<impl IntoResponse, StatusCode> {
    if !is_authorized(&state, &headers, q.token.as_deref()).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let quality = q.quality.clone();
    Ok(ws.on_upgrade(move |socket| handle_screen_ws(socket, state, quality)))
}

async fn handle_screen_ws(mut socket: WebSocket, state: Arc<AppState>, quality: Option<String>) {
    let preset = preset_from_name(quality.as_deref());
    let mut handle = match spawn_screen_stream(preset) {
        Ok(h) => h,
        Err(e) => {
            let err_json = serde_json::json!({"type": "error", "message": e}).to_string();
            let _ = socket.send(Message::text(err_json)).await;
            return;
        }
    };

    let info = serde_json::json!({
        "type": "screen_info",
        "width": handle.screen_w,
        "height": handle.screen_h
    })
    .to_string();
    if socket.send(Message::text(info)).await.is_err() {
        return;
    }

    loop {
        tokio::select! {
            changed = handle.rx.changed() => {
                if changed.is_err() {
                    break;
                }
                let frame = handle.rx.borrow_and_update().clone();
                if let Some(jpeg) = frame {
                    if socket.send(Message::Binary(jpeg.as_ref().clone().into())).await.is_err() {
                        break;
                    }
                }
            }
            incoming = socket.recv() => {
                match incoming {
                    Some(Ok(Message::Binary(bin))) => handle_binary_input(&state, bin.as_ref()),
                    Some(Ok(Message::Text(txt))) => handle_text_command(&state, &mut socket, txt.as_str()).await,
                    Some(Ok(Message::Close(_))) | None => break,
                    _ => {}
                }
            }
        }
    }
}

async fn handle_ws(mut socket: WebSocket, state: Arc<AppState>, allow_commands: bool) {
    let mut rx = state.events_tx.subscribe();
    loop {
        tokio::select! {
            ev = rx.recv() => {
                match ev {
                    Ok(msg) => {
                        if socket.send(Message::text(msg)).await.is_err() {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(_) => break,
                }
            }
            incoming = socket.recv() => {
                match incoming {
                    Some(Ok(Message::Binary(bin))) => {
                        if allow_commands {
                            handle_binary_input(&state, bin.as_ref());
                        }
                    }
                    Some(Ok(Message::Text(txt))) => {
                        if allow_commands {
                            handle_text_command(&state, &mut socket, txt.as_str()).await;
                        }
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    _ => {}
                }
            }
        }
    }
}

async fn api_pair_exchange(
    State(state): State<Arc<AppState>>,
    Json(req): Json<PairExchangeRequest>,
) -> Result<Json<PairExchangeResponse>, (StatusCode, String)> {
    let mut pending = state.pending_pair.write().await;
    let Some(ticket) = pending.as_ref() else {
        return Err((
            StatusCode::BAD_REQUEST,
            "No hay un emparejamiento activo. Abre Maca Connect en tu PC.".to_string(),
        ));
    };
    if now_unix() > ticket.expires_at {
        *pending = None;
        return Err((
            StatusCode::BAD_REQUEST,
            "El código expiró. Genera uno nuevo en tu PC.".to_string(),
        ));
    }
    let input_code = req.code_or_pin.trim();
    if input_code != ticket.code && input_code != ticket.pin {
        return Err((StatusCode::UNAUTHORIZED, "Código o PIN incorrecto.".to_string()));
    }
    *pending = None;
    drop(pending);

    let dev_name = req.device_name.trim();
    let dev_name = if dev_name.is_empty() {
        "Teléfono".to_string()
    } else {
        dev_name.chars().take(60).collect()
    };

    let dev = PairedDevice {
        id: random_hex(6),
        name: dev_name.clone(),
        token: random_hex(24),
        paired_at: now_unix(),
    };

    let mut data = state.data.write().await;
    data.devices.push(dev.clone());
    let count = data.devices.len();
    save_state(&state.state_path, &data).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    drop(data);

    send_desktop_notify("Dispositivo enlazado", &format!("{} se conectó a Maca OS", dev.name), false);
    broadcast_event(
        &state,
        &WsEvent::Paired {
            device_id: dev.id.clone(),
            device_name: dev.name.clone(),
            paired_count: count,
        },
    );

    Ok(Json(PairExchangeResponse {
        device_id: dev.id,
        device_name: dev.name,
        token: dev.token,
        host_name: state.host_name.clone(),
    }))
}

async fn api_status(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<StatusResponse>, StatusCode> {
    if !is_authorized(&state, &headers, None).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let data = state.data.read().await;
    Ok(Json(build_status(&state, &data)))
}

async fn api_system_stats(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<SystemStats>, StatusCode> {
    if !is_authorized(&state, &headers, None).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let st = state.clone();
    let stats = tokio::task::spawn_blocking(move || st.sys.stats())
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(stats))
}

async fn api_set_volume(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<LevelRequest>,
) -> Result<StatusCode, StatusCode> {
    if !is_authorized(&state, &headers, None).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    set_volume_percent(req.percent);
    broadcast_media(&state);
    Ok(StatusCode::NO_CONTENT)
}

async fn api_set_brightness(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<LevelRequest>,
) -> Result<StatusCode, StatusCode> {
    if !is_authorized(&state, &headers, None).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    state.sys.set_brightness(req.percent);
    Ok(StatusCode::NO_CONTENT)
}

async fn api_set_night_light(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<NightLightRequest>,
) -> Result<StatusCode, StatusCode> {
    if !is_authorized(&state, &headers, None).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    state.sys.set_night_light(req.enabled);
    Ok(StatusCode::NO_CONTENT)
}

async fn api_power(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<PowerActionRequest>,
) -> Result<StatusCode, StatusCode> {
    if !is_authorized(&state, &headers, None).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    if exec_power_action(&req.action) {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(StatusCode::BAD_REQUEST)
    }
}

async fn api_ring(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<StatusCode, StatusCode> {
    if !is_authorized(&state, &headers, None).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    ring_pc();
    Ok(StatusCode::NO_CONTENT)
}

async fn api_open_url(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<OpenUrlRequest>,
) -> Result<StatusCode, StatusCode> {
    if !is_authorized(&state, &headers, None).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    if !is_valid_http_url(&req.url) {
        return Err(StatusCode::BAD_REQUEST);
    }
    if open_url_in_browser(req.url.trim()) {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(StatusCode::INTERNAL_SERVER_ERROR)
    }
}

async fn api_kb_text(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<KeyboardTextRequest>,
) -> Result<StatusCode, StatusCode> {
    if !is_authorized(&state, &headers, None).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    if type_text(&req.text) {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(StatusCode::BAD_REQUEST)
    }
}

async fn api_kb_key(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<KeyboardKeyRequest>,
) -> Result<StatusCode, StatusCode> {
    if !is_authorized(&state, &headers, None).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    if press_key(&req.key) {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(StatusCode::BAD_REQUEST)
    }
}

async fn api_gesture(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<GestureRequest>,
) -> Result<StatusCode, StatusCode> {
    if !is_authorized(&state, &headers, None).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    if run_gesture(&req.gesture) {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(StatusCode::BAD_REQUEST)
    }
}

async fn api_take_screenshot(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<ScreenshotResponse>, (StatusCode, String)> {
    if !is_authorized(&state, &headers, None).await {
        return Err((StatusCode::UNAUTHORIZED, "No autorizado".to_string()));
    }
    let path = state.screenshot_path.clone();
    let res = tokio::task::spawn_blocking(move || capture_screenshot(&path))
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(res))
}

async fn api_latest_screenshot(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<TokenQuery>,
) -> Result<impl IntoResponse, StatusCode> {
    if !is_authorized(&state, &headers, q.token.as_deref()).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let bytes = tokio::fs::read(&state.screenshot_path)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;
    let mut h = HeaderMap::new();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static("image/jpeg"));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok((h, bytes))
}

async fn api_get_clipboard(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<ClipboardPayload>, StatusCode> {
    if !is_authorized(&state, &headers, None).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let text = tokio::task::spawn_blocking(read_pc_clipboard)
        .await
        .unwrap_or_default();
    push_clip_history(&state, &text, "pc").await;
    Ok(Json(ClipboardPayload { text }))
}

async fn api_set_clipboard(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(payload): Json<ClipboardPayload>,
) -> Result<StatusCode, (StatusCode, String)> {
    if !is_authorized(&state, &headers, None).await {
        return Err((StatusCode::UNAUTHORIZED, "No autorizado".to_string()));
    }
    let mut child = desktop_env_cmd("xclip")
        .args(["-i", "-selection", "clipboard"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Error xclip: {}", e)))?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(payload.text.as_bytes());
    }
    let _ = child.wait();
    push_clip_history(&state, &payload.text, "phone").await;
    broadcast_event(
        &state,
        &WsEvent::ClipboardUpdated {
            preview: payload.text.chars().take(60).collect(),
            text: payload.text.chars().take(4000).collect(),
            source: "phone".to_string(),
        },
    );
    Ok(StatusCode::NO_CONTENT)
}

async fn api_clipboard_history(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<Vec<ClipboardEntry>>, StatusCode> {
    if !is_authorized(&state, &headers, None).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let hist = state.clip_history.read().await;
    Ok(Json(hist.clone()))
}

async fn api_get_media(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<MediaStatus>, StatusCode> {
    if !is_authorized(&state, &headers, None).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let m = tokio::task::spawn_blocking(read_media_status)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(m))
}

async fn api_media_art(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<TokenQuery>,
) -> Result<impl IntoResponse, StatusCode> {
    if !is_authorized(&state, &headers, q.token.as_deref()).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let art_path = current_local_art_path().ok_or(StatusCode::NOT_FOUND)?;
    let bytes = tokio::fs::read(&art_path).await.map_err(|_| StatusCode::NOT_FOUND)?;
    let mime = match art_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase()
        .as_str()
    {
        "png" => "image/png",
        "webp" => "image/webp",
        "gif" => "image/gif",
        _ => "image/jpeg",
    };
    let mut h = HeaderMap::new();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(mime));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok((h, bytes))
}

async fn api_theme(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<ThemeAccent>, StatusCode> {
    if !is_authorized(&state, &headers, None).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let theme = tokio::task::spawn_blocking(read_maca_theme_accent)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(theme))
}

async fn api_media_seek(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<MediaSeekRequest>,
) -> Result<StatusCode, StatusCode> {
    if !is_authorized(&state, &headers, None).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let pos = req.position_secs;
    let ok = tokio::task::spawn_blocking(move || seek_media_position(pos))
        .await
        .unwrap_or(false);
    if !ok {
        return Err(StatusCode::BAD_REQUEST);
    }
    let st = state.clone();
    let _ = tokio::task::spawn_blocking(move || broadcast_media(&st)).await;
    Ok(StatusCode::NO_CONTENT)
}

async fn api_list_macros(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<Vec<MacroItem>>, StatusCode> {
    if !is_authorized(&state, &headers, None).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    Ok(Json(list_stream_deck_macros()))
}

async fn api_run_macro(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<RunMacroRequest>,
) -> Result<StatusCode, StatusCode> {
    if !is_authorized(&state, &headers, None).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let id = req.id;
    let ok = tokio::task::spawn_blocking(move || run_stream_deck_macro(&id))
        .await
        .unwrap_or(false);
    if ok { Ok(StatusCode::NO_CONTENT) } else { Err(StatusCode::BAD_REQUEST) }
}

async fn clipboard_watch_loop(state: Arc<AppState>) {
    let mut last_seen = String::new();
    loop {
        tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
        if state.events_tx.receiver_count() == 0 {
            continue;
        }
        let current = tokio::task::spawn_blocking(read_pc_clipboard)
            .await
            .unwrap_or_default();
        let trimmed = current.trim();
        if trimmed.is_empty() || trimmed == last_seen {
            continue;
        }
        last_seen = trimmed.to_string();
        let already_top = {
            let hist = state.clip_history.read().await;
            hist.first().map(|e| e.text.as_str()) == Some(trimmed)
        };
        if already_top {
            continue;
        }
        push_clip_history(&state, trimmed, "pc").await;
        broadcast_event(
            &state,
            &WsEvent::ClipboardUpdated {
                preview: trimmed.chars().take(60).collect(),
                text: trimmed.chars().take(4000).collect(),
                source: "pc".to_string(),
            },
        );
    }
}

async fn api_media_action(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<MediaActionRequest>,
) -> Result<StatusCode, StatusCode> {
    if !is_authorized(&state, &headers, None).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    if !exec_media_action(&req.action) {
        return Err(StatusCode::BAD_REQUEST);
    }
    broadcast_media(&state);
    Ok(StatusCode::NO_CONTENT)
}

async fn api_notify(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<NotifyRequest>,
) -> Result<StatusCode, StatusCode> {
    if !is_authorized(&state, &headers, None).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let title = if req.title.trim().is_empty() {
        "Maca Connect"
    } else {
        req.title.trim()
    };
    send_desktop_notify(title, req.body.trim(), false);
    Ok(StatusCode::NO_CONTENT)
}

async fn api_list_files(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<Vec<FileEntry>>, StatusCode> {
    if !is_authorized(&state, &headers, None).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let mut out = Vec::new();
    let data = state.data.read().await;
    for (name, path) in &data.shared_files {
        if let Ok(meta) = fs::metadata(path) {
            if meta.is_file() {
                out.push(FileEntry {
                    name: name.clone(),
                    size_bytes: meta.len(),
                    direction: "shared".to_string(),
                });
            }
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(Json(out))
}

async fn api_delete_shared(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(name): Path<String>,
) -> Result<StatusCode, StatusCode> {
    if !is_authorized(&state, &headers, None).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let clean = sanitize_filename(&name).ok_or(StatusCode::BAD_REQUEST)?;
    let mut data = state.data.write().await;
    if data.shared_files.remove(&clean).is_none() {
        return Err(StatusCode::NOT_FOUND);
    }
    let _ = save_state(&state.state_path, &data);
    drop(data);
    broadcast_event(&state, &WsEvent::FilesUpdated);
    Ok(StatusCode::NO_CONTENT)
}

fn unique_dest_path(dir: &StdPath, name: &str) -> (String, PathBuf) {
    let candidate = dir.join(name);
    if !candidate.exists() {
        return (name.to_string(), candidate);
    }
    let p = StdPath::new(name);
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("archivo");
    let ext = p.extension().and_then(|s| s.to_str());
    for i in 1..10_000u32 {
        let next_name = match ext {
            Some(e) => format!("{}_{}.{}", stem, i, e),
            None => format!("{}_{}", stem, i),
        };
        let next_path = dir.join(&next_name);
        if !next_path.exists() {
            return (next_name, next_path);
        }
    }
    (name.to_string(), candidate)
}

async fn api_upload_file(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Json<UploadResponse>, (StatusCode, String)> {
    if !is_authorized(&state, &headers, None).await {
        return Err((StatusCode::UNAUTHORIZED, "No autorizado".to_string()));
    }
    while let Some(mut field) = multipart
        .next_field()
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("Error leyendo multipart: {}", e)))?
    {
        let raw_name = field.file_name().unwrap_or("archivo.bin").to_string();
        let clean = sanitize_filename(&raw_name).unwrap_or_else(|| "archivo.bin".to_string());
        let (saved_as, dest_path) = unique_dest_path(&state.incoming_dir, &clean);
        let tmp_path = dest_path.with_extension("maca_part");

        let mut file = tokio::fs::File::create(&tmp_path)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("No se pudo crear archivo: {}", e)))?;
        let mut hasher = Sha256::new();
        let mut total: u64 = 0;

        while let Some(chunk) = field
            .chunk()
            .await
            .map_err(|e| (StatusCode::BAD_REQUEST, format!("Error recibiendo datos: {}", e)))?
        {
            file.write_all(&chunk)
                .await
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Error escribiendo: {}", e)))?;
            hasher.update(&chunk);
            total += chunk.len() as u64;
        }
        file.flush()
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        drop(file);

        tokio::fs::rename(&tmp_path, &dest_path)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

        let sha256 = hex_encode(&hasher.finalize());
        send_desktop_notify(
            "Archivo recibido",
            &format!("{} ({} KB) en Descargas/MacaConnect", saved_as, (total / 1024).max(1)),
            false,
        );
        broadcast_event(&state, &WsEvent::FilesUpdated);

        return Ok(Json(UploadResponse {
            saved_as,
            size_bytes: total,
            sha256,
            path: dest_path.to_string_lossy().to_string(),
        }));
    }
    Err((StatusCode::BAD_REQUEST, "No se recibió ningún archivo".to_string()))
}

async fn api_download_file(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<TokenQuery>,
    Path(name): Path<String>,
) -> Result<impl IntoResponse, StatusCode> {
    if !is_authorized(&state, &headers, q.token.as_deref()).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let clean = sanitize_filename(&name).ok_or(StatusCode::BAD_REQUEST)?;
    let path_str = {
        let data = state.data.read().await;
        data.shared_files.get(&clean).cloned()
    }
    .ok_or(StatusCode::NOT_FOUND)?;

    let bytes = tokio::fs::read(&path_str).await.map_err(|_| StatusCode::NOT_FOUND)?;
    let mut resp_headers = HeaderMap::new();
    resp_headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/octet-stream"),
    );
    if let Ok(val) = HeaderValue::from_str(&format!("attachment; filename=\"{}\"", clean)) {
        resp_headers.insert(header::CONTENT_DISPOSITION, val);
    }
    Ok((resp_headers, bytes))
}

#[tokio::main]
async fn main() {
    let port: u16 = env::var("MACA_CONNECT_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_PORT);

    let (state_path, incoming_dir) = default_dirs();
    let persisted = load_state(&state_path);
    let host_name = read_hostname();
    let _mdns = start_mdns(&host_name, port);
    let mdns_active = _mdns.is_some();
    let (events_tx, _) = broadcast::channel::<String>(64);
    let input = InputEngine::spawn();
    let sys = SystemMonitor::new();
    let screenshot_path = PathBuf::from(format!("/tmp/maca-connect-screen-{}.jpg", std::process::id()));

    let state = Arc::new(AppState {
        port,
        host_name: host_name.clone(),
        mdns_active,
        state_path,
        incoming_dir,
        screenshot_path,
        data: RwLock::new(persisted),
        pending_pair: RwLock::new(None),
        clip_history: RwLock::new(Vec::new()),
        telemetry: RwLock::new(HashMap::new()),
        phone_notifications: RwLock::new(Vec::new()),
        events_tx,
        input,
        sys,
    });

    tokio::spawn(udp_input_loop(state.clone()));
    let app = Router::new()
        .route("/", get(index_html))
        .route("/pair", get(pair_landing_page))
        .route("/download/maca-connect.apk", get(api_download_apk))
        .route("/manifest.webmanifest", get(pwa_manifest))
        .route("/icon.svg", get(app_icon_svg))
        .route("/app.css", get(app_css))
        .route("/app.js", get(app_js))
        .route("/local/status", get(local_status))
        .route("/local/pair", post(local_create_pair))
        .route("/local/devices/{id}", delete(local_revoke_device))
        .route("/local/share", post(local_share_file))
        .route("/local/share/{name}", delete(local_unshare_file))
        .route("/local/ws", get(local_ws))
        .route("/local/files", get(local_files))
        .route("/local/incoming/raw/{name}", get(local_incoming_raw))
        .route("/local/telemetry", get(local_telemetry))
        .route("/local/notifications", get(local_notifications).delete(local_clear_notifications))
        .route("/local/clipboard/history", get(local_clip_history))
        .route("/local/clipboard", post(local_set_clipboard))
        .route("/local/theme", get(local_theme))
        .route("/local/media", get(local_media).post(local_media_action))
        .route("/local/media/art", get(local_media_art))
        .route("/local/media/seek", post(local_media_seek))
        .route("/local/audio/spectrum/ws", get(local_audio_spectrum_ws))
        .route("/local/system/stats", get(local_system_stats))
        .route("/local/system/night-light", post(local_set_night_light))
        .route("/local/system/power", post(local_power))
        .route("/local/audio/sinks", get(local_list_audio_sinks).post(local_set_audio_sink))
        .route("/local/screenshot", post(local_take_screenshot))
        .route("/local/screenshot/latest", get(local_latest_screenshot))
        .route("/api/phone/telemetry", post(api_phone_telemetry))
        .route("/api/phone/notifications", post(api_phone_notifications))
        .route("/api/udp/info", get(api_udp_info))
        .route("/api/ws", get(api_ws))
        .route("/api/screen/ws", get(api_screen_ws))
        .route("/api/audio/sinks", get(api_list_audio_sinks).post(api_set_audio_sink))
        .route("/api/audio/spectrum/ws", get(api_audio_spectrum_ws))
        .route("/api/pair/exchange", post(api_pair_exchange))
        .route("/api/status", get(api_status))
        .route("/api/system/stats", get(api_system_stats))
        .route("/api/system/volume", post(api_set_volume))
        .route("/api/system/brightness", post(api_set_brightness))
        .route("/api/system/night-light", post(api_set_night_light))
        .route("/api/system/power", post(api_power))
        .route("/api/ring", post(api_ring))
        .route("/api/open-url", post(api_open_url))
        .route("/api/keyboard/text", post(api_kb_text))
        .route("/api/keyboard/key", post(api_kb_key))
        .route("/api/gesture", post(api_gesture))
        .route("/api/screenshot", post(api_take_screenshot))
        .route("/api/screenshot/latest", get(api_latest_screenshot))
        .route("/api/clipboard", get(api_get_clipboard).post(api_set_clipboard))
        .route("/api/clipboard/history", get(api_clipboard_history))
        .route("/api/media", get(api_get_media).post(api_media_action))
        .route("/api/media/art", get(api_media_art))
        .route("/api/media/seek", post(api_media_seek))
        .route("/api/theme", get(api_theme))
        .route("/api/macros", get(api_list_macros))
        .route("/api/macros/run", post(api_run_macro))
        .route("/api/notify", post(api_notify))
        .route("/api/files", get(api_list_files))
        .route("/api/files/shared/{name}", delete(api_delete_shared))
        .route("/api/files/upload", post(api_upload_file))
        .route("/api/files/download/{name}", get(api_download_file))
        .layer(DefaultBodyLimit::max(256 * 1024 * 1024))
        .with_state(state);

    let bind_addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = TcpListener::bind(bind_addr)
        .await
        .expect("No se pudo abrir el puerto de maca-connectd");
    println!(
        "maca-connectd v{} activo en http://{}:{} (equipo: {}, mDNS: {}, Pantalla en vivo + XTest)",
        env!("CARGO_PKG_VERSION"),
        detect_lan_ip(),
        port,
        host_name,
        if mdns_active { "activo" } else { "inactivo" }
    );

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .expect("Error ejecutando servidor maca-connectd");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_valid_qr_svg() {
        let svg = build_qr_svg("http://192.168.1.27:47291/?pair=test123");
        assert!(svg.starts_with("<svg "));
        assert!(svg.ends_with("</svg>"));
        assert!(svg.contains("<rect "));
    }
}

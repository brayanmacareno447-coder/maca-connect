use serde::{Deserialize, Serialize};
use std::path::Path;

pub const DEFAULT_PORT: u16 = 47291;
pub const DEFAULT_UDP_PORT: u16 = 47292;
pub const MDNS_SERVICE_TYPE: &str = "_maca-connect._tcp.local.";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairedDevice {
    pub id: String,
    pub name: String,
    pub token: String,
    pub paired_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicDevice {
    pub id: String,
    pub name: String,
    pub paired_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairTicket {
    pub code: String,
    pub pin: String,
    pub url: String,
    pub host: String,
    pub port: u16,
    pub expires_in_secs: u64,
    #[serde(default)]
    pub qr_svg: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairExchangeRequest {
    pub code_or_pin: String,
    pub device_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairExchangeResponse {
    pub device_id: String,
    pub device_name: String,
    pub token: String,
    pub host_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusResponse {
    pub version: String,
    pub host_name: String,
    pub lan_ip: String,
    pub port: u16,
    pub mdns_active: bool,
    pub paired_count: usize,
    pub devices: Vec<PublicDevice>,
    pub incoming_dir: String,
    pub shared_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardPayload {
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardEntry {
    pub text: String,
    pub source: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaActionRequest {
    pub action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaSeekRequest {
    pub position_secs: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeAccent {
    pub primary: String,
    pub secondary: String,
    pub cyan: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MacroItem {
    pub id: String,
    pub label: String,
    pub icon: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunMacroRequest {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaStatus {
    pub status: String,
    pub title: String,
    pub artist: String,
    #[serde(default)]
    pub art_url: String,
    #[serde(default)]
    pub has_local_art: bool,
    #[serde(default)]
    pub volume_percent: u8,
    #[serde(default)]
    pub muted: bool,
    #[serde(default)]
    pub position_secs: f64,
    #[serde(default)]
    pub length_secs: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemStats {
    pub cpu_percent: f32,
    pub ram_used_gb: f32,
    pub ram_total_gb: f32,
    pub temp_c: Option<f32>,
    pub battery_percent: Option<u8>,
    pub battery_charging: bool,
    pub volume_percent: u8,
    pub muted: bool,
    pub brightness_percent: u8,
    pub night_light: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LevelRequest {
    pub percent: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NightLightRequest {
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerActionRequest {
    pub action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenUrlRequest {
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyboardTextRequest {
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyboardKeyRequest {
    pub key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GestureRequest {
    pub gesture: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScreenshotResponse {
    pub width: u16,
    pub height: u16,
    pub size_bytes: u64,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotifyRequest {
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub name: String,
    pub size_bytes: u64,
    pub direction: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadResponse {
    pub saved_as: String,
    pub size_bytes: u64,
    pub sha256: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShareFileRequest {
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhoneTelemetry {
    pub device_id: String,
    pub device_name: String,
    pub battery_percent: Option<u8>,
    #[serde(default)]
    pub charging: bool,
    #[serde(default)]
    pub wifi_ssid: String,
    #[serde(default)]
    pub signal_level: Option<u8>,
    pub updated_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhoneTelemetryUpdate {
    pub battery_percent: Option<u8>,
    #[serde(default)]
    pub charging: bool,
    #[serde(default)]
    pub wifi_ssid: String,
    #[serde(default)]
    pub signal_level: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhoneNotification {
    pub id: String,
    pub device_name: String,
    pub app_name: String,
    pub title: String,
    pub body: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhoneNotificationPush {
    pub app_name: String,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalFileDetail {
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
    pub is_image: bool,
    pub direction: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalFilesResponse {
    pub shared: Vec<LocalFileDetail>,
    pub incoming: Vec<LocalFileDetail>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UdpInfoResponse {
    pub udp_port: u16,
    pub tag_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WsEvent {
    Paired {
        device_id: String,
        device_name: String,
        paired_count: usize,
    },
    DeviceRevoked {
        device_id: String,
        paired_count: usize,
    },
    FilesUpdated,
    ClipboardUpdated {
        preview: String,
        #[serde(default)]
        text: String,
        #[serde(default)]
        source: String,
    },
    MediaUpdated {
        status: String,
        title: String,
        artist: String,
        art_url: String,
        has_local_art: bool,
        volume_percent: u8,
        muted: bool,
        #[serde(default)]
        position_secs: f64,
        #[serde(default)]
        length_secs: f64,
    },
    TelemetryUpdated {
        telemetry: PhoneTelemetry,
    },
    PhoneNotification {
        notification: PhoneNotification,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WsClientCommand {
    Move { dx: i32, dy: i32 },
    Click { button: String },
    ButtonDown { button: String },
    ButtonUp { button: String },
    Scroll { dx: i32, dy: i32 },
    Key { key: String },
    Text { text: String },
    Gesture { gesture: String },
    Media { action: String },
    Volume { percent: u8 },
    Ping,
}

pub fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

pub fn sanitize_filename(raw: &str) -> Option<String> {
    let base = Path::new(raw).file_name()?.to_string_lossy();
    let cleaned: String = base
        .chars()
        .filter(|&c| !c.is_control() && c != '/' && c != '\\')
        .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
        return None;
    }
    Some(trimmed.chars().take(180).collect())
}

pub fn is_valid_http_url(raw: &str) -> bool {
    let s = raw.trim();
    if s.len() < 10 || s.len() > 2048 {
        return false;
    }
    if !(s.starts_with("http://") || s.starts_with("https://")) {
        return false;
    }
    !s.chars().any(|c| c.is_control() || c.is_whitespace())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_unsafe_paths_and_names() {
        assert_eq!(sanitize_filename("../../etc/passwd").as_deref(), Some("passwd"));
        assert_eq!(
            sanitize_filename("foto verano 2026.jpg").as_deref(),
            Some("foto verano 2026.jpg")
        );
        assert_eq!(sanitize_filename("..."), None);
        assert_eq!(sanitize_filename(""), None);
    }

    #[test]
    fn encodes_hex_correctly() {
        assert_eq!(hex_encode(&[0x00, 0xab, 0xff]), "00abff");
    }

    #[test]
    fn validates_http_urls_strictly() {
        assert!(is_valid_http_url("https://youtube.com/watch?v=123"));
        assert!(is_valid_http_url("http://192.168.1.1/status"));
        assert!(!is_valid_http_url("file:///etc/passwd"));
        assert!(!is_valid_http_url("javascript:alert(1)"));
        assert!(!is_valid_http_url("https://example.com/\nrm -rf"));
    }
}

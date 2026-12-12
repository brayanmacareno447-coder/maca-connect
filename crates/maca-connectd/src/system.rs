use crate::input::query_screen_size;
use maca_connect_proto::{MacroItem, MediaStatus, ScreenshotResponse, SystemStats, ThemeAccent};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, AtomicU8, Ordering},
        Mutex,
    },
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub struct SystemMonitor {
    prev_cpu: Mutex<Option<(u64, u64)>>,
    night_light: AtomicBool,
    cached_brightness: AtomicU8,
}

impl SystemMonitor {
    pub fn new() -> Self {
        let initial_cpu = read_cpu_raw();
        let initial_night = read_night_light_from_settings();
        let initial_bri = read_brightness_percent().unwrap_or(100);
        Self {
            prev_cpu: Mutex::new(initial_cpu),
            night_light: AtomicBool::new(initial_night),
            cached_brightness: AtomicU8::new(initial_bri),
        }
    }

    pub fn stats(&self) -> SystemStats {
        let cpu_percent = self.sample_cpu_percent();
        let (ram_used_gb, ram_total_gb) = read_ram_gb();
        let temp_c = read_temp_c();
        let (battery_percent, battery_charging) = read_battery();
        let (volume_percent, muted) = read_volume_and_mute();
        let brightness_percent = read_brightness_percent()
            .unwrap_or_else(|| self.cached_brightness.load(Ordering::Relaxed));
        self.cached_brightness.store(brightness_percent, Ordering::Relaxed);
        let night_light = self.night_light.load(Ordering::Relaxed);

        SystemStats {
            cpu_percent,
            ram_used_gb,
            ram_total_gb,
            temp_c,
            battery_percent,
            battery_charging,
            volume_percent,
            muted,
            brightness_percent,
            night_light,
        }
    }

    fn sample_cpu_percent(&self) -> f32 {
        let Some((total, idle)) = read_cpu_raw() else {
            return 0.0;
        };
        let mut guard = self.prev_cpu.lock().unwrap_or_else(|e| e.into_inner());
        let pct = if let Some((pt, pi)) = *guard {
            let dt = total.saturating_sub(pt);
            let di = idle.saturating_sub(pi);
            if dt > 0 {
                ((dt.saturating_sub(di)) as f32 / dt as f32) * 100.0
            } else {
                0.0
            }
        } else {
            0.0
        };
        *guard = Some((total, idle));
        (pct * 10.0).round() / 10.0
    }

    pub fn set_brightness(&self, percent: u8) -> u8 {
        let clamped = percent.clamp(15, 100);
        self.cached_brightness.store(clamped, Ordering::Relaxed);

        let ok_bctl = Command::new("brightnessctl")
            .args(["set", &format!("{}%", clamped)])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);

        if !ok_bctl {
            let val = format!("{:.2}", clamped as f32 / 100.0);
            for out in connected_outputs() {
                let _ = desktop_env_cmd("xrandr")
                    .args(["--output", &out, "--brightness", &val])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            }
        }
        clamped
    }

    pub fn set_night_light(&self, enabled: bool) -> bool {
        self.night_light.store(enabled, Ordering::Relaxed);
        let gamma = if enabled { "1.0:0.86:0.70" } else { "1.0:1.0:1.0" };
        for out in connected_outputs() {
            let _ = desktop_env_cmd("xrandr")
                .args(["--output", &out, "--gamma", gamma])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
        enabled
    }
}

pub fn desktop_env_cmd(bin: &str) -> Command {
    let mut cmd = Command::new(bin);
    if env::var("DISPLAY").is_err() {
        cmd.env("DISPLAY", ":0");
    }
    cmd
}

pub fn send_desktop_notify(title: &str, body: &str, urgent: bool) {
    let mut cmd = desktop_env_cmd("notify-send");
    cmd.args(["-a", "Maca Connect"]);
    if urgent {
        cmd.args(["-u", "critical"]);
    }
    let _ = cmd
        .args([title, body])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

fn read_night_light_from_settings() -> bool {
    let home = env::var("HOME").unwrap_or_default();
    let p = PathBuf::from(home).join(".config/maca/settings_state.json");
    let Ok(txt) = fs::read_to_string(p) else {
        return false;
    };
    serde_json::from_str::<serde_json::Value>(&txt)
        .ok()
        .and_then(|v| v.get("night_light")?.as_bool())
        .unwrap_or(false)
}

fn connected_outputs() -> Vec<String> {
    let Ok(out) = desktop_env_cmd("xrandr").arg("--query").output() else {
        return Vec::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| l.contains(" connected"))
        .filter_map(|l| l.split_whitespace().next().map(str::to_string))
        .collect()
}

fn read_cpu_raw() -> Option<(u64, u64)> {
    let txt = fs::read_to_string("/proc/stat").ok()?;
    let line = txt.lines().next()?;
    let nums: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .filter_map(|n| n.parse().ok())
        .collect();
    if nums.len() < 4 {
        return None;
    }
    let total: u64 = nums.iter().sum();
    let idle = nums[3] + nums.get(4).copied().unwrap_or(0);
    Some((total, idle))
}

fn read_ram_gb() -> (f32, f32) {
    let Ok(txt) = fs::read_to_string("/proc/meminfo") else {
        return (0.0, 0.0);
    };
    let mut total_kb: u64 = 0;
    let mut avail_kb: u64 = 0;
    for line in txt.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total_kb = rest.split_whitespace().next().and_then(|v| v.parse().ok()).unwrap_or(0);
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            avail_kb = rest.split_whitespace().next().and_then(|v| v.parse().ok()).unwrap_or(0);
        }
    }
    let used_kb = total_kb.saturating_sub(avail_kb);
    let to_gb = |kb: u64| ((kb as f32 / (1024.0 * 1024.0)) * 10.0).round() / 10.0;
    (to_gb(used_kb), to_gb(total_kb))
}

fn read_temp_c() -> Option<f32> {
    if let Ok(entries) = fs::read_dir("/sys/class/thermal") {
        let mut best: Option<f32> = None;
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if !name.starts_with("thermal_zone") {
                continue;
            }
            let ztype = fs::read_to_string(e.path().join("type"))
                .unwrap_or_default()
                .trim()
                .to_lowercase();
            let raw = fs::read_to_string(e.path().join("temp"))
                .ok()
                .and_then(|s| s.trim().parse::<f32>().ok());
            if let Some(mc) = raw {
                let c = (mc / 1000.0).round();
                if (15.0..=115.0).contains(&c) {
                    if ztype.contains("x86_pkg") || ztype.contains("tctl") || ztype.contains("cpu") {
                        return Some(c);
                    }
                    if best.is_none() {
                        best = Some(c);
                    }
                }
            }
        }
        if best.is_some() {
            return best;
        }
    }
    None
}

fn read_battery() -> (Option<u8>, bool) {
    let Ok(entries) = fs::read_dir("/sys/class/power_supply") else {
        return (None, false);
    };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if !name.starts_with("BAT") {
            continue;
        }
        let cap = fs::read_to_string(e.path().join("capacity"))
            .ok()
            .and_then(|s| s.trim().parse::<u8>().ok());
        let st = fs::read_to_string(e.path().join("status"))
            .unwrap_or_default()
            .trim()
            .to_lowercase();
        let charging = st == "charging" || st == "full";
        return (cap, charging);
    }
    (None, false)
}

pub fn read_volume_and_mute() -> (u8, bool) {
    let vol = Command::new("pactl")
        .args(["get-sink-volume", "@DEFAULT_SINK@"])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|txt| {
            txt.split('%')
                .next()
                .and_then(|left| left.split('/').next_back())
                .and_then(|num| num.trim().parse::<u16>().ok())
        })
        .map(|v| v.min(150) as u8)
        .unwrap_or(50);

    let muted = Command::new("pactl")
        .args(["get-sink-mute", "@DEFAULT_SINK@"])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.to_lowercase().contains("yes") || s.to_lowercase().contains("sí"))
        .unwrap_or(false);

    (vol, muted)
}

pub fn set_volume_percent(percent: u8) -> u8 {
    let clamped = percent.min(100);
    let _ = Command::new("pactl")
        .args(["set-sink-volume", "@DEFAULT_SINK@", &format!("{}%", clamped)])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    clamped
}

fn read_brightness_percent() -> Option<u8> {
    if let Ok(out) = Command::new("brightnessctl").arg("-m").output() {
        if out.status.success() {
            let txt = String::from_utf8_lossy(&out.stdout);
            if let Some(part) = txt.split(',').nth(3) {
                if let Ok(pct) = part.trim().trim_end_matches('%').parse::<u8>() {
                    return Some(pct.min(100));
                }
            }
        }
    }
    if let Ok(entries) = fs::read_dir("/sys/class/backlight") {
        for e in entries.flatten() {
            let cur = fs::read_to_string(e.path().join("brightness"))
                .ok()
                .and_then(|s| s.trim().parse::<f32>().ok());
            let max = fs::read_to_string(e.path().join("max_brightness"))
                .ok()
                .and_then(|s| s.trim().parse::<f32>().ok());
            if let (Some(c), Some(m)) = (cur, max) {
                if m > 0.0 {
                    return Some(((c / m) * 100.0).round().clamp(0.0, 100.0) as u8);
                }
            }
        }
    }
    None
}

pub fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex_str) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex_str, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

pub fn current_local_art_path() -> Option<PathBuf> {
    let out = Command::new("playerctl")
        .args(["metadata", "mpris:artUrl"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let raw = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let file_part = raw.strip_prefix("file://")?;
    let decoded = PathBuf::from(percent_decode(file_part));
    if !decoded.is_file() {
        return None;
    }
    let ext = decoded
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp" | "gif") {
        Some(decoded)
    } else {
        None
    }
}

pub fn read_media_status() -> MediaStatus {
    let run_pc = |args: &[&str]| -> String {
        Command::new("playerctl")
            .args(args)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
    };
    let raw_art = run_pc(&["metadata", "mpris:artUrl"]);
    let (art_url, has_local_art) = if raw_art.starts_with("https://") || raw_art.starts_with("http://") {
        (raw_art, false)
    } else if raw_art.starts_with("file://") && current_local_art_path().is_some() {
        ("/api/media/art".to_string(), true)
    } else {
        (String::new(), false)
    };
    let (volume_percent, muted) = read_volume_and_mute();

    let position_secs = run_pc(&["position"]).parse::<f64>().unwrap_or(0.0).max(0.0);
    let length_secs = parse_mpris_length_secs(&run_pc(&["metadata", "mpris:length"]));

    MediaStatus {
        status: run_pc(&["status"]),
        title: run_pc(&["metadata", "xesam:title"]),
        artist: run_pc(&["metadata", "xesam:artist"]),
        art_url,
        has_local_art,
        volume_percent,
        muted,
        position_secs,
        length_secs,
    }
}

pub fn exec_media_action(action: &str) -> bool {
    match action {
        "play-pause" | "next" | "previous" => {
            let _ = Command::new("playerctl").arg(action).status();
            true
        }
        "vol-up" => {
            let _ = Command::new("pactl")
                .args(["set-sink-volume", "@DEFAULT_SINK@", "+5%"])
                .status();
            true
        }
        "vol-down" => {
            let _ = Command::new("pactl")
                .args(["set-sink-volume", "@DEFAULT_SINK@", "-5%"])
                .status();
            true
        }
        "vol-mute" => {
            let _ = Command::new("pactl")
                .args(["set-sink-mute", "@DEFAULT_SINK@", "toggle"])
                .status();
            true
        }
        _ => false,
    }
}

pub fn open_url_in_browser(url: &str) -> bool {
    desktop_env_cmd("xdg-open")
        .arg(url)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}

pub fn ring_pc() {
    send_desktop_notify("Encontrar equipo", "¡Aquí está tu PC con Maca OS!", true);
    thread::spawn(|| {
        let candidates = [
            "/usr/share/sounds/freedesktop/stereo/alarm-clock-elapsed.oga",
            "/usr/share/sounds/freedesktop/stereo/complete.oga",
            "/usr/share/sounds/freedesktop/stereo/bell.oga",
        ];
        let sound_file = candidates.iter().find(|p| Path::new(p).is_file()).copied();
        for _ in 0..3 {
            let played = if let Some(sf) = sound_file {
                Command::new("paplay")
                    .arg(sf)
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false)
            } else {
                false
            };
            if !played {
                let _ = Command::new("ffmpeg")
                    .args([
                        "-loglevel", "quiet",
                        "-f", "lavfi",
                        "-i", "sine=frequency=880:duration=0.28",
                        "-f", "pulse", "default",
                    ])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            }
            thread::sleep(Duration::from_millis(220));
        }
    });
}

pub fn exec_power_action(action: &str) -> bool {
    match action {
        "lock" => {
            if Path::new("/usr/local/bin/maca-lock").is_file() {
                desktop_env_cmd("/usr/local/bin/maca-lock")
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .is_ok()
            } else {
                Command::new("loginctl")
                    .arg("lock-session")
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .is_ok()
            }
        }
        "suspend" => Command::new("systemctl")
            .arg("suspend")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .is_ok(),
        "reboot" => Command::new("systemctl")
            .arg("reboot")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .is_ok(),
        "poweroff" => Command::new("systemctl")
            .arg("poweroff")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .is_ok(),
        _ => false,
    }
}

pub fn capture_screenshot(dest: &Path) -> Result<ScreenshotResponse, String> {
    let disp = env::var("DISPLAY").unwrap_or_else(|_| ":0".to_string());
    let (w, h) = query_screen_size();
    let dest_str = dest.to_string_lossy().to_string();

    let ok_ff = desktop_env_cmd("ffmpeg")
        .args([
            "-y",
            "-loglevel", "error",
            "-f", "x11grab",
            "-video_size", &format!("{}x{}", w, h),
            "-i", &disp,
            "-frames:v", "1",
            "-q:v", "3",
            &dest_str,
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    if !ok_ff {
        let ok_scrot = desktop_env_cmd("scrot")
            .args(["-o", "-q", "85", &dest_str])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if !ok_scrot {
            let ok_maim = desktop_env_cmd("maim")
                .arg(&dest_str)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if !ok_maim {
                return Err("No se pudo capturar pantalla (ffmpeg/scrot/maim no disponibles)".to_string());
            }
        }
    }

    let meta = fs::metadata(dest).map_err(|e| e.to_string())?;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    Ok(ScreenshotResponse {
        width: w,
        height: h,
        size_bytes: meta.len(),
        timestamp: ts,
    })
}


pub fn parse_mpris_length_secs(raw: &str) -> f64 {
    raw.trim()
        .parse::<u64>()
        .map(|us| (us as f64) / 1_000_000.0)
        .unwrap_or(0.0)
        .max(0.0)
}

pub fn seek_media_position(position_secs: f64) -> bool {
    if !position_secs.is_finite() || position_secs < 0.0 {
        return false;
    }
    let val = format!("{:.2}", position_secs.clamp(0.0, 86_400.0));
    Command::new("playerctl")
        .args(["position", &val])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn read_pc_clipboard() -> String {
    desktop_env_cmd("xclip")
        .args(["-o", "-selection", "clipboard"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .unwrap_or_default()
}

fn is_valid_hex_color(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())
}

pub fn read_maca_theme_accent() -> ThemeAccent {
    let default_theme = ThemeAccent {
        primary: "#7aa2f7".to_string(),
        secondary: "#bb9af7".to_string(),
        cyan: "#7dcfff".to_string(),
    };
    let home = env::var("HOME").unwrap_or_default();
    let p = PathBuf::from(home).join(".config/maca/settings_state.json");
    let Ok(txt) = fs::read_to_string(p) else {
        return default_theme;
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) else {
        return default_theme;
    };

    for key in ["custom_accent", "accent_color", "accent_hex"] {
        if let Some(hex) = v.get(key).and_then(|x| x.as_str()) {
            if is_valid_hex_color(hex) {
                return ThemeAccent {
                    primary: hex.to_string(),
                    secondary: "#bb9af7".to_string(),
                    cyan: hex.to_string(),
                };
            }
        }
    }

    match v.get("accent_palette").and_then(|x| x.as_str()).unwrap_or("") {
        "cyan" | "ocean" => ThemeAccent { primary: "#38bdf8".into(), secondary: "#818cf8".into(), cyan: "#7dd3fc".into() },
        "purple" | "violet" => ThemeAccent { primary: "#a78bfa".into(), secondary: "#f472b6".into(), cyan: "#c4b5fd".into() },
        "emerald" | "green" => ThemeAccent { primary: "#34d399".into(), secondary: "#38bdf8".into(), cyan: "#6ee7b7".into() },
        "rose" | "red" => ThemeAccent { primary: "#fb7185".into(), secondary: "#c084fc".into(), cyan: "#fda4af".into() },
        "amber" | "orange" => ThemeAccent { primary: "#fbbf24".into(), secondary: "#fb7185".into(), cyan: "#fde68a".into() },
        _ => default_theme,
    }
}

pub fn list_stream_deck_macros() -> Vec<MacroItem> {
    vec![
        MacroItem { id: "files".into(), label: "Archivos".into(), icon: "folder".into() },
        MacroItem { id: "settings".into(), label: "Ajustes".into(), icon: "sliders".into() },
        MacroItem { id: "store".into(), label: "Tienda".into(), icon: "bag".into() },
        MacroItem { id: "terminal".into(), label: "Terminal".into(), icon: "terminal".into() },
        MacroItem { id: "mic_mute".into(), label: "Micrófono".into(), icon: "mic".into() },
        MacroItem { id: "ws_prev".into(), label: "Espacio ←".into(), icon: "left".into() },
        MacroItem { id: "ws_next".into(), label: "Espacio →".into(), icon: "right".into() },
        MacroItem { id: "screenshot".into(), label: "Capturar".into(), icon: "camera".into() },
    ]
}

fn spawn_detached(bin: &str, args: &[&str]) -> bool {
    desktop_env_cmd(bin)
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}

pub fn run_stream_deck_macro(id: &str) -> bool {
    match id {
        "files" => spawn_detached("/usr/local/bin/maca-files", &[]),
        "settings" => spawn_detached("/usr/local/bin/maca-settings", &[]),
        "store" => spawn_detached("/usr/local/bin/maca-store", &[]),
        "terminal" => {
            for term in ["alacritty", "kitty", "wezterm", "xfce4-terminal", "xterm"] {
                if spawn_detached(term, &[]) {
                    return true;
                }
            }
            false
        }
        "mic_mute" => Command::new("pactl")
            .args(["set-source-mute", "@DEFAULT_SOURCE@", "toggle"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false),
        "ws_prev" => desktop_env_cmd("i3-msg")
            .args(["workspace", "prev"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false),
        "ws_next" => desktop_env_cmd("i3-msg")
            .args(["workspace", "next"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false),
        "screenshot" => spawn_detached("/usr/local/bin/maca-screenshot", &[]),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_file_urls_with_spaces() {
        assert_eq!(percent_decode("/tmp/Mi%20Portada%2001.jpg"), "/tmp/Mi Portada 01.jpg");
    }

    #[test]
    fn parses_mpris_length_and_macros() {
        assert!((parse_mpris_length_secs("215000000") - 215.0).abs() < 0.01);
        assert_eq!(parse_mpris_length_secs("invalido"), 0.0);
        assert!(!list_stream_deck_macros().is_empty());
        assert!(!run_stream_deck_macro("rm -rf /"));
    }
}

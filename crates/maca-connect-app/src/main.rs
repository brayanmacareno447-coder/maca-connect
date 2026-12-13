mod daemon;

use maca_connect_proto::{
    ClipboardEntry, LocalFilesResponse, MediaStatus, PairTicket, PhoneNotification,
    PhoneTelemetry, ScreenshotResponse, StatusResponse, SystemStats, ThemeAccent,
};
use serde::Serialize;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    DragDropEvent, Emitter, LogicalSize, Manager, Size, State, WindowEvent,
};

struct AppModeState {
    compact: AtomicBool,
    mirror_installing: Arc<AtomicBool>,
}

#[derive(Serialize)]
struct DashboardSnapshot {
    daemon_port: u16,
    daemon_online: bool,
    error: Option<String>,
    status: Option<StatusResponse>,
    files: LocalFilesResponse,
    telemetry: Vec<PhoneTelemetry>,
    notifications: Vec<PhoneNotification>,
    clipboard: Vec<ClipboardEntry>,
    media: Option<MediaStatus>,
    theme: ThemeAccent,
    scrcpy: daemon::ScrcpyStatus,
    volume: daemon::AudioVolumeState,
    system_stats: Option<SystemStats>,
    audio_sinks: Vec<daemon::AudioSinkInfo>,
    mirror_installing: bool,
    compact_mode: bool,
}

#[tauri::command]
async fn cmd_snapshot(mode: State<'_, AppModeState>) -> Result<DashboardSnapshot, String> {
    let compact_mode = mode.compact.load(Ordering::Relaxed);
    let mirror_installing = mode.mirror_installing.load(Ordering::Relaxed);
    tauri::async_runtime::spawn_blocking(move || {
        let port = daemon::daemon_port();
        let scrcpy = daemon::check_scrcpy_status_cached();
        let volume = daemon::get_system_volume();
        let theme = daemon::fetch_theme().unwrap_or(ThemeAccent {
            primary: "#7aa2f7".into(),
            secondary: "#bb9af7".into(),
            cyan: "#7dcfff".into(),
        });
        match daemon::fetch_status() {
            Ok(status) => DashboardSnapshot {
                daemon_port: port,
                daemon_online: true,
                error: None,
                status: Some(status),
                files: daemon::fetch_files().unwrap_or(LocalFilesResponse {
                    shared: Vec::new(),
                    incoming: Vec::new(),
                }),
                telemetry: daemon::fetch_telemetry().unwrap_or_default(),
                notifications: daemon::fetch_notifications().unwrap_or_default(),
                clipboard: daemon::fetch_clipboard_history().unwrap_or_default(),
                media: daemon::fetch_media().ok(),
                theme,
                scrcpy,
                volume,
                system_stats: daemon::fetch_system_stats().ok(),
                audio_sinks: daemon::fetch_audio_sinks().unwrap_or_default(),
                mirror_installing,
                compact_mode,
            },
            Err(e) => DashboardSnapshot {
                daemon_port: port,
                daemon_online: false,
                error: Some(e),
                status: None,
                files: LocalFilesResponse {
                    shared: Vec::new(),
                    incoming: Vec::new(),
                },
                telemetry: Vec::new(),
                notifications: Vec::new(),
                clipboard: Vec::new(),
                media: None,
                theme,
                scrcpy,
                volume,
                system_stats: None,
                audio_sinks: Vec::new(),
                mirror_installing,
                compact_mode,
            },
        }
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn cmd_system_stats() -> Result<SystemStats, String> {
    tauri::async_runtime::spawn_blocking(daemon::fetch_system_stats)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_set_night_light(enabled: bool) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || daemon::set_night_light(enabled))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_power_action(action: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || daemon::run_power_action(&action))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_list_audio_sinks() -> Result<Vec<daemon::AudioSinkInfo>, String> {
    tauri::async_runtime::spawn_blocking(daemon::fetch_audio_sinks)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_set_audio_sink(name: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || daemon::set_audio_sink(&name))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_take_screenshot() -> Result<ScreenshotResponse, String> {
    tauri::async_runtime::spawn_blocking(daemon::take_screenshot)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_create_pair() -> Result<PairTicket, String> {
    tauri::async_runtime::spawn_blocking(daemon::create_pair_ticket)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_revoke_device(id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || daemon::revoke_device(&id))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_pick_and_share() -> Result<usize, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let paths = daemon::pick_files_native();
        let mut count = 0usize;
        for p in paths {
            if daemon::share_file(&p).is_ok() {
                count += 1;
            }
        }
        Ok(count)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_unshare_file(name: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || daemon::unshare_file(&name))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_delete_incoming_file(name: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || daemon::delete_incoming_file(&name))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_clear_notifications() -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(daemon::clear_notifications)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_set_clipboard(text: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || daemon::set_clipboard(&text))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_media_action(action: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || daemon::run_media_action(&action))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_media_seek(position_secs: f64) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || daemon::seek_media(position_secs))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_get_volume() -> Result<daemon::AudioVolumeState, String> {
    tauri::async_runtime::spawn_blocking(daemon::get_system_volume)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn cmd_set_volume(percent: u8) -> Result<daemon::AudioVolumeState, String> {
    tauri::async_runtime::spawn_blocking(move || daemon::set_system_volume(percent))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_toggle_mute() -> Result<daemon::AudioVolumeState, String> {
    tauri::async_runtime::spawn_blocking(daemon::toggle_system_mute)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_copy_image_clipboard(path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || daemon::copy_image_to_clipboard(&path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_launch_scrcpy() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(daemon::launch_scrcpy)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn cmd_install_mirror_deps(
    window: tauri::WebviewWindow,
    mode: State<'_, AppModeState>,
) -> Result<(), String> {
    if mode
        .mirror_installing
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return Err("Ya hay una instalación en curso".to_string());
    }

    let flag = Arc::clone(&mode.mirror_installing);
    tauri::async_runtime::spawn_blocking(move || {
        let res = daemon::install_mirror_deps(|stage, msg| {
            let _ = window.emit(
                "maca-install-progress",
                daemon::InstallProgressEvent {
                    stage: stage.to_string(),
                    message: msg.to_string(),
                    running: true,
                    success: None,
                },
            );
        });

        flag.store(false, Ordering::SeqCst);

        match res {
            Ok(()) => {
                let _ = window.emit(
                    "maca-install-progress",
                    daemon::InstallProgressEvent {
                        stage: "done".to_string(),
                        message: "Complemento de pantalla listo".to_string(),
                        running: false,
                        success: Some(true),
                    },
                );
                let _ = window.emit("maca-toast", "Pantalla del teléfono instalada y lista");
                let _ = window.emit("maca-refresh", ());
            }
            Err(e) => {
                let _ = window.emit(
                    "maca-install-progress",
                    daemon::InstallProgressEvent {
                        stage: "error".to_string(),
                        message: e.clone(),
                        running: false,
                        success: Some(false),
                    },
                );
                let _ = window.emit("maca-toast", e);
                let _ = window.emit("maca-refresh", ());
            }
        }
    });

    Ok(())
}

#[tauri::command]
fn cmd_extract_otp(text: String) -> Option<String> {
    daemon::extract_otp_code(&text)
}

#[tauri::command]
async fn cmd_start_daemon() -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let ok = daemon::start_daemon_service();
        std::thread::sleep(std::time::Duration::from_millis(450));
        ok
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn cmd_open_folder(path: String) {
    daemon::open_folder(&path);
}

#[tauri::command]
fn cmd_open_file(path: String) {
    daemon::open_file(&path);
}

#[tauri::command]
fn cmd_set_compact_mode(
    compact: bool,
    window: tauri::WebviewWindow,
    mode: State<'_, AppModeState>,
) {
    mode.compact.store(compact, Ordering::Relaxed);
    if compact {
        let _ = window.unmaximize();
        let _ = window.set_size(Size::Logical(LogicalSize::new(404.0, 650.0)));
    } else {
        let _ = window.set_size(Size::Logical(LogicalSize::new(1120.0, 700.0)));
        let _ = window.center();
    }
    let _ = window.emit("maca-compact", compact);
}

#[tauri::command]
fn cmd_hide_to_tray(window: tauri::WebviewWindow) {
    let _ = window.hide();
}

#[tauri::command]
fn cmd_win_minimize(window: tauri::WebviewWindow) {
    let _ = window.minimize();
}

#[tauri::command]
fn cmd_win_toggle_maximize(window: tauri::WebviewWindow) {
    if window.is_maximized().unwrap_or(false) {
        let _ = window.unmaximize();
    } else {
        let _ = window.maximize();
    }
}

#[tauri::command]
fn cmd_win_start_drag(window: tauri::WebviewWindow) {
    let _ = window.start_dragging();
}

#[tauri::command]
fn cmd_quit_app(app: tauri::AppHandle) {
    app.exit(0);
}

fn main() {
    let start_compact = std::env::args().any(|a| a == "--popover" || a == "--compact");

    tauri::Builder::default()
        .manage(AppModeState {
            compact: AtomicBool::new(start_compact),
            mirror_installing: Arc::new(AtomicBool::new(false)),
        })
        .setup(move |app| {
            if start_compact {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.set_size(Size::Logical(LogicalSize::new(404.0, 650.0)));
                    let _ = w.center();
                }
            }

            let show_i = MenuItem::with_id(app, "show", "Abrir Maca Optical Deck", true, None::<&str>)?;
            let compact_i = MenuItem::with_id(app, "compact", "Modo rápido compacto", true, None::<&str>)?;
            let qr_i = MenuItem::with_id(app, "qr", "Emparejar código QR", true, None::<&str>)?;
            let dir_i = MenuItem::with_id(app, "dir", "Abrir carpeta Descargas", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", "Salir", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_i, &compact_i, &qr_i, &dir_i, &quit_i])?;

            let mut tray = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("Maca Connect")
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(w) = app.get_webview_window("main") {
                            let st = app.state::<AppModeState>();
                            st.compact.store(false, Ordering::Relaxed);
                            let _ = w.set_size(Size::Logical(LogicalSize::new(1120.0, 700.0)));
                            let _ = w.show();
                            let _ = w.unminimize();
                            let _ = w.set_focus();
                            let _ = w.emit("maca-compact", false);
                        }
                    }
                    "compact" => {
                        if let Some(w) = app.get_webview_window("main") {
                            let st = app.state::<AppModeState>();
                            st.compact.store(true, Ordering::Relaxed);
                            let _ = w.unmaximize();
                            let _ = w.set_size(Size::Logical(LogicalSize::new(404.0, 650.0)));
                            let _ = w.show();
                            let _ = w.set_focus();
                            let _ = w.emit("maca-compact", true);
                        }
                    }
                    "qr" => {
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.unminimize();
                            let _ = w.set_focus();
                            let _ = w.emit("maca-nav", "devices");
                        }
                    }
                    "dir" => {
                        if let Ok(st) = daemon::fetch_status() {
                            daemon::open_folder(&st.incoming_dir);
                        }
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(w) = app.get_webview_window("main") {
                            if w.is_visible().unwrap_or(false) {
                                let _ = w.hide();
                            } else {
                                let _ = w.show();
                                let _ = w.set_focus();
                            }
                        }
                    }
                });

            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            let _ = tray.build(app);
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::Focused(focused) = event {
                let _ = window.emit("maca-window-active", *focused);
            }
            if let WindowEvent::DragDrop(ev) = event {
                match ev {
                    DragDropEvent::Enter { .. } => {
                        let _ = window.emit("maca-drag-hover", true);
                    }
                    DragDropEvent::Leave => {
                        let _ = window.emit("maca-drag-hover", false);
                    }
                    DragDropEvent::Drop { paths, .. } => {
                        let _ = window.emit("maca-drag-hover", false);
                        let win = window.clone();
                        let list = paths.clone();
                        tauri::async_runtime::spawn_blocking(move || {
                            let mut ok = 0usize;
                            for p in list {
                                if daemon::share_file(&p).is_ok() {
                                    ok += 1;
                                }
                            }
                            if ok > 0 {
                                let _ = win.emit(
                                    "maca-toast",
                                    format!("{} archivo(s) listos en tu teléfono", ok),
                                );
                                let _ = win.emit("maca-refresh", ());
                            }
                        });
                    }
                    _ => {}
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            cmd_snapshot,
            cmd_create_pair,
            cmd_revoke_device,
            cmd_pick_and_share,
            cmd_unshare_file,
            cmd_delete_incoming_file,
            cmd_clear_notifications,
            cmd_set_clipboard,
            cmd_media_action,
            cmd_media_seek,
            cmd_get_volume,
            cmd_set_volume,
            cmd_toggle_mute,
            cmd_system_stats,
            cmd_set_night_light,
            cmd_power_action,
            cmd_list_audio_sinks,
            cmd_set_audio_sink,
            cmd_take_screenshot,
            cmd_copy_image_clipboard,
            cmd_launch_scrcpy,
            cmd_install_mirror_deps,
            cmd_extract_otp,
            cmd_start_daemon,
            cmd_open_folder,
            cmd_open_file,
            cmd_set_compact_mode,
            cmd_hide_to_tray,
            cmd_win_minimize,
            cmd_win_toggle_maximize,
            cmd_win_start_drag,
            cmd_quit_app,
        ])
        .run(tauri::generate_context!())
        .expect("Error ejecutando Maca Connect");
}

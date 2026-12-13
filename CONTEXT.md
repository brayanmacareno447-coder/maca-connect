# Maca Connect — Contexto & Mapa del Repositorio

> Generado automáticamente por `python3 scripts/repo-map.py` (rama `main` @ `ece8957`).
> Pega este archivo al iniciar un chat nuevo para restaurar memoria exacta del proyecto.

## 1. Arquitectura del Workspace
- `crates/maca-connect-proto`: tipos compartidos de red/estado.
- `crates/maca-connectd`: daemon systemd (`127.0.0.1` + LAN/WS/UDP/stream pantalla/espectro audio).
- `crates/maca-connect-app`: app de escritorio Tauri 2 (`ui/` HTML/CSS/JS puro, sin Node).
- `crates/maca-connect`: CLI.
- `crates/maca-connect-mobile-core` + `android/`: core Rust JNI + app Android Jetpack Compose (`org.macaos.connect`).

## 2. Sistema Visual Aprobado (Cerámica Táctil con Color-Blocking)
- **Lienzo escritorio:** `#15171C` | **Superficie secundaria:** `#1D2028` | **Borde sutil:** `1px solid rgba(255,255,255,0.08)`
- **Módulo Música (Alabastro):** `#F1EDE6` con tinta `#16181D` y acento bermellón `#DC4E2A`
- **Módulo En Vivo / Espejo (Cobalto):** `#234DE0`
- **Telemetría (Esmeralda):** `#2FA87C`
- **Acción crítica / Pausa (Bermellón):** `#DC4E2A`
- **Reglas estrictas:** radios concéntricos (`R_ext = R_int + padding`), números tabulares (`tabular-nums`), íconos SVG propios `24x24`, cero neón, cero glassmorphism decorativo, cero tornillos falsos.

## 2.1 Reglas Nativas de Ventana y Producto (Maca OS)
- **Sin barra estilo macOS:** prohibidas las bolitas de semáforo; usar monograma nativo de Maca OS.
- **Zona segura para `maca-win-controls.py`:** reservar siempre los ~124 px superiores derechos vacíos y arrastrables para que los botones flotantes del sistema no se superpongan nunca a controles de la app (también en modo compacto).
- **Carátulas multimedia:** cargar `has_local_art` (`/local/media/art`) y también `art_url` (`https?://`), con respaldo geométrico solo si no existe portada.
- **Utilidad real en Escritorio:** no incluir "Captura PC" en el Deck de escritorio (pertenece a la app móvil); priorizar Espejo Móvil (`scrcpy`), Notificaciones + OTP en 1 clic, Portapapeles rápido, Fotos recientes, Telemetría compacta, Paleta `Ctrl+K` y Modo Compacto completo.

## 3. Contratos de `maca-connect-proto`
### `crates/maca-connect-proto/src/lib.rs`
  - L9: `pub struct PairedDevice`
  - L17: `pub struct PublicDevice`
  - L24: `pub struct PairTicket`
  - L36: `pub struct PairExchangeRequest`
  - L42: `pub struct PairExchangeResponse`
  - L50: `pub struct StatusResponse`
  - L63: `pub struct ClipboardPayload`
  - L68: `pub struct ClipboardEntry`
  - L75: `pub struct MediaActionRequest`
  - L80: `pub struct MediaSeekRequest`
  - L85: `pub struct ThemeAccent`
  - L92: `pub struct MacroItem`
  - L99: `pub struct RunMacroRequest`
  - L104: `pub struct MediaStatus`
  - L123: `pub struct SystemStats`
  - L137: `pub struct LevelRequest`
  - L142: `pub struct NightLightRequest`
  - L147: `pub struct PowerActionRequest`
  - L152: `pub struct OpenUrlRequest`
  - L157: `pub struct KeyboardTextRequest`
  - L162: `pub struct KeyboardKeyRequest`
  - L167: `pub struct GestureRequest`
  - L172: `pub struct ScreenshotResponse`
  - L180: `pub struct NotifyRequest`
  - L186: `pub struct FileEntry`
  - L193: `pub struct UploadResponse`
  - L201: `pub struct ShareFileRequest`
  - L206: `pub struct PhoneTelemetry`
  - L220: `pub struct PhoneTelemetryUpdate`
  - L231: `pub struct PhoneNotification`
  - L241: `pub struct PhoneNotificationPush`
  - L248: `pub struct LocalFileDetail`
  - L257: `pub struct LocalFilesResponse`
  - L263: `pub struct UdpInfoResponse`
  - L270: `pub enum WsEvent`
  - L311: `pub enum WsClientCommand`

## 4. Rutas HTTP / WebSocket de `maca-connectd`
- L1886: `/` -> `get(index_html`
- L1887: `/pair` -> `get(pair_landing_page`
- L1888: `/download/maca-connect.apk` -> `get(api_download_apk`
- L1889: `/manifest.webmanifest` -> `get(pwa_manifest`
- L1890: `/icon.svg` -> `get(app_icon_svg`
- L1891: `/app.css` -> `get(app_css`
- L1892: `/app.js` -> `get(app_js`
- L1893: `/local/status` -> `get(local_status`
- L1894: `/local/pair` -> `post(local_create_pair`
- L1895: `/local/devices/{id}` -> `delete(local_revoke_device`
- L1896: `/local/share` -> `post(local_share_file`
- L1897: `/local/share/{name}` -> `delete(local_unshare_file`
- L1898: `/local/ws` -> `get(local_ws`
- L1899: `/local/files` -> `get(local_files`
- L1900: `/local/incoming/raw/{name}` -> `get(local_incoming_raw`
- L1901: `/local/telemetry` -> `get(local_telemetry`
- L1902: `/local/notifications` -> `get(local_notifications`
- L1903: `/local/clipboard/history` -> `get(local_clip_history`
- L1904: `/local/clipboard` -> `post(local_set_clipboard`
- L1905: `/local/theme` -> `get(local_theme`
- L1906: `/local/media` -> `get(local_media`
- L1907: `/local/media/art` -> `get(local_media_art`
- L1908: `/local/media/seek` -> `post(local_media_seek`
- L1909: `/local/audio/spectrum/ws` -> `get(local_audio_spectrum_ws`
- L1910: `/local/system/stats` -> `get(local_system_stats`
- L1911: `/local/system/night-light` -> `post(local_set_night_light`
- L1912: `/local/system/power` -> `post(local_power`
- L1913: `/local/audio/sinks` -> `get(local_list_audio_sinks`
- L1914: `/local/screenshot` -> `post(local_take_screenshot`
- L1915: `/local/screenshot/latest` -> `get(local_latest_screenshot`
- L1916: `/api/phone/telemetry` -> `post(api_phone_telemetry`
- L1917: `/api/phone/notifications` -> `post(api_phone_notifications`
- L1918: `/api/udp/info` -> `get(api_udp_info`
- L1919: `/api/ws` -> `get(api_ws`
- L1920: `/api/screen/ws` -> `get(api_screen_ws`
- L1921: `/api/audio/sinks` -> `get(api_list_audio_sinks`
- L1922: `/api/audio/spectrum/ws` -> `get(api_audio_spectrum_ws`
- L1923: `/api/pair/exchange` -> `post(api_pair_exchange`
- L1924: `/api/status` -> `get(api_status`
- L1925: `/api/system/stats` -> `get(api_system_stats`
- L1926: `/api/system/volume` -> `post(api_set_volume`
- L1927: `/api/system/brightness` -> `post(api_set_brightness`
- L1928: `/api/system/night-light` -> `post(api_set_night_light`
- L1929: `/api/system/power` -> `post(api_power`
- L1930: `/api/ring` -> `post(api_ring`
- L1931: `/api/open-url` -> `post(api_open_url`
- L1932: `/api/keyboard/text` -> `post(api_kb_text`
- L1933: `/api/keyboard/key` -> `post(api_kb_key`
- L1934: `/api/gesture` -> `post(api_gesture`
- L1935: `/api/screenshot` -> `post(api_take_screenshot`
- L1936: `/api/screenshot/latest` -> `get(api_latest_screenshot`
- L1937: `/api/clipboard` -> `get(api_get_clipboard`
- L1938: `/api/clipboard/history` -> `get(api_clipboard_history`
- L1939: `/api/media` -> `get(api_get_media`
- L1940: `/api/media/art` -> `get(api_media_art`
- L1941: `/api/media/seek` -> `post(api_media_seek`
- L1942: `/api/theme` -> `get(api_theme`
- L1943: `/api/macros` -> `get(api_list_macros`
- L1944: `/api/macros/run` -> `post(api_run_macro`
- L1945: `/api/notify` -> `post(api_notify`
- L1946: `/api/files` -> `get(api_list_files`
- L1947: `/api/files/shared/{name}` -> `delete(api_delete_shared`
- L1948: `/api/files/upload` -> `post(api_upload_file`
- L1949: `/api/files/download/{name}` -> `get(api_download_file`

## 5. Comandos Tauri y Funciones de `maca-connect-app`
### `crates/maca-connect-app/src/daemon.rs` (830 líneas)
  - L18: `pub fn daemon_port() -> u16`
  - L25: `pub fn percent_encode_segment(raw: &str) -> String`
  - L87: `pub fn fetch_system_stats() -> Result<SystemStats, String>`
  - L95: `pub fn set_night_light(enabled: bool) -> Result<(), String>`
  - L105: `pub fn run_power_action(action: &str) -> Result<(), String>`
  - L118: `pub fn fetch_audio_sinks() -> Result<Vec<AudioSinkInfo>, String>`
  - L126: `pub fn set_audio_sink(name: &str) -> Result<(), String>`
  - L136: `pub fn take_screenshot() -> Result<ScreenshotResponse, String>`
  - L144: `pub fn fetch_status() -> Result<StatusResponse, String>`
  - L152: `pub fn create_pair_ticket() -> Result<PairTicket, String>`
  - L160: `pub fn revoke_device(id: &str) -> Result<(), String>`
  - L170: `pub fn fetch_files() -> Result<LocalFilesResponse, String>`
  - L178: `pub fn share_file(file_path: &Path) -> Result<FileEntry, String>`
  - L191: `pub fn unshare_file(name: &str) -> Result<(), String>`
  - L201: `pub fn fetch_telemetry() -> Result<Vec<PhoneTelemetry>, String>`
  - L209: `pub fn fetch_notifications() -> Result<Vec<PhoneNotification>, String>`
  - L217: `pub fn clear_notifications() -> Result<(), String>`
  - L226: `pub fn fetch_clipboard_history() -> Result<Vec<ClipboardEntry>, String>`
  - L234: `pub fn set_clipboard(text: &str) -> Result<(), String>`
  - L247: `pub fn fetch_theme() -> Result<ThemeAccent, String>`
  - L259: `pub fn fetch_media() -> Result<MediaStatus, String>`
  - L267: `pub fn run_media_action(action: &str) -> Result<(), String>`
  - L280: `pub fn start_daemon_service() -> bool`
  - L290: `pub fn open_folder(dir: &str)`
  - L306: `pub fn open_file(path: &str)`
  - L314: `pub fn pick_files_native() -> Vec<PathBuf>`
  - L359: `pub fn seek_media(position_secs: f64) -> Result<(), String>`
  - L370: `pub fn copy_image_to_clipboard(path: &str) -> Result<(), String>`
  - L417: `pub fn extract_otp_code(text: &str) -> Option<String>`
  - L444: `pub fn parse_adb_devices_output(raw: &str) -> Option<String>`
  - L471: `pub fn invalidate_scrcpy_cache()`
  - L478: `pub fn check_scrcpy_status_cached() -> ScrcpyStatus`
  - L494: `pub fn check_scrcpy_status() -> ScrcpyStatus`
  - L519: `pub fn launch_scrcpy() -> Result<String, String>`
  - L542: `pub fn delete_incoming_file(name: &str) -> Result<(), String>`
  - L569: `pub fn parse_wpctl_volume(raw: &str) -> Option<(u8, bool)>`
  - L579: `pub fn parse_pactl_volume(raw: &str) -> Option<u8>`
  - L590: `pub fn get_system_volume() -> AudioVolumeState`
  - L637: `pub fn set_system_volume(percent: u8) -> Result<AudioVolumeState, String>`
  - L673: `pub fn toggle_system_mute() -> Result<AudioVolumeState, String>`
  - L700: `pub fn install_mirror_deps<F>(mut on_progress: F) -> Result<(), String>`

### `crates/maca-connect-app/src/main.rs` (551 líneas)
  - L44: `async fn cmd_snapshot(mode: State<'_, AppModeState>) -> Result<DashboardSnapshot, String>`
  - L106: `async fn cmd_system_stats() -> Result<SystemStats, String>`
  - L113: `async fn cmd_set_night_light(enabled: bool) -> Result<(), String>`
  - L120: `async fn cmd_power_action(action: String) -> Result<(), String>`
  - L127: `async fn cmd_list_audio_sinks() -> Result<Vec<daemon::AudioSinkInfo>, String>`
  - L134: `async fn cmd_set_audio_sink(name: String) -> Result<(), String>`
  - L141: `async fn cmd_take_screenshot() -> Result<ScreenshotResponse, String>`
  - L148: `async fn cmd_create_pair() -> Result<PairTicket, String>`
  - L155: `async fn cmd_revoke_device(id: String) -> Result<(), String>`
  - L162: `async fn cmd_pick_and_share() -> Result<usize, String>`
  - L178: `async fn cmd_unshare_file(name: String) -> Result<(), String>`
  - L185: `async fn cmd_delete_incoming_file(name: String) -> Result<(), String>`
  - L192: `async fn cmd_clear_notifications() -> Result<(), String>`
  - L199: `async fn cmd_set_clipboard(text: String) -> Result<(), String>`
  - L206: `async fn cmd_media_action(action: String) -> Result<(), String>`
  - L213: `async fn cmd_media_seek(position_secs: f64) -> Result<(), String>`
  - L220: `async fn cmd_get_volume() -> Result<daemon::AudioVolumeState, String>`
  - L227: `async fn cmd_set_volume(percent: u8) -> Result<daemon::AudioVolumeState, String>`
  - L234: `async fn cmd_toggle_mute() -> Result<daemon::AudioVolumeState, String>`
  - L241: `async fn cmd_copy_image_clipboard(path: String) -> Result<(), String>`
  - L248: `async fn cmd_launch_scrcpy() -> Result<String, String>`
  - L255: `fn cmd_install_mirror_deps(`
  - L317: `fn cmd_extract_otp(text: String) -> Option<String>`
  - L322: `async fn cmd_start_daemon() -> Result<bool, String>`
  - L333: `fn cmd_open_folder(path: String)`
  - L338: `fn cmd_open_file(path: String)`
  - L343: `fn cmd_set_compact_mode(`
  - L360: `fn cmd_hide_to_tray(window: tauri::WebviewWindow)`
  - L365: `fn cmd_win_minimize(window: tauri::WebviewWindow)`
  - L370: `fn cmd_win_toggle_maximize(window: tauri::WebviewWindow)`
  - L379: `fn cmd_win_start_drag(window: tauri::WebviewWindow)`
  - L384: `fn cmd_quit_app(app: tauri::AppHandle)`

## 6. Frontend de Escritorio (`crates/maca-connect-app/ui`)
- `crates/maca-connect-app/ui/app.js` (1227 líneas)
- `crates/maca-connect-app/ui/css/components.css` (1040 líneas)
- `crates/maca-connect-app/ui/css/layout.css` (325 líneas)
- `crates/maca-connect-app/ui/css/tokens.css` (70 líneas)
- `crates/maca-connect-app/ui/index.html` (449 líneas)
- `crates/maca-connect-app/ui/js/app.js` (1484 líneas)
- `crates/maca-connect-app/ui/js/icons.js` (32 líneas)
- `crates/maca-connect-app/ui/style.css` (997 líneas)

## 7. App Android (`android/app/src/main/java`)
- `android/app/src/main/java/org/macaos/connect/MainActivity.kt` (824 líneas)
- `android/app/src/main/java/org/macaos/connect/NativeCore.kt` (18 líneas)
- `android/app/src/main/java/org/macaos/connect/data/ConnectPrefs.kt` (63 líneas)
- `android/app/src/main/java/org/macaos/connect/data/MacaApiClient.kt` (705 líneas)
- `android/app/src/main/java/org/macaos/connect/ui/components/CeramicComponents.kt` (1134 líneas)
- `android/app/src/main/java/org/macaos/connect/ui/components/MacaIcons.kt` (308 líneas)
- `android/app/src/main/java/org/macaos/connect/ui/components/OpticalComponents.kt` (975 líneas)
- `android/app/src/main/java/org/macaos/connect/ui/components/RemoteModals.kt` (664 líneas)
- `android/app/src/main/java/org/macaos/connect/ui/screens/CeramicScreens.kt` (1185 líneas)
- `android/app/src/main/java/org/macaos/connect/ui/theme/CeramicTheme.kt` (76 líneas)
- `android/app/src/main/java/org/macaos/connect/ui/theme/OpticalDeckTheme.kt` (49 líneas)
- `android/app/src/main/java/org/macaos/connect/widget/MacaDeckWidgetProvider.kt` (138 líneas)
- `android/app/src/main/java/org/macaos/connect/widget/MacaStatusWidgetProvider.kt` (86 líneas)

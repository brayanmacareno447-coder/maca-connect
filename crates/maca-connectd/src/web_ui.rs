pub const PWA_MANIFEST: &str = r##"{
  "name": "Maca Connect",
  "short_name": "Maca Connect",
  "start_url": "/",
  "display": "standalone",
  "background_color": "#080c18",
  "theme_color": "#080c18",
  "icons": [
    {
      "src": "/icon.svg",
      "sizes": "any",
      "type": "image/svg+xml",
      "purpose": "any maskable"
    }
  ]
}"##;

pub const APP_ICON_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#7dcfff"/>
      <stop offset="55%" stop-color="#7aa2f7"/>
      <stop offset="100%" stop-color="#bb9af7"/>
    </linearGradient>
  </defs>
  <rect width="128" height="128" rx="28" fill="#080c18"/>
  <rect x="6" y="6" width="116" height="116" rx="24" fill="none" stroke="url(#g)" stroke-width="4" opacity="0.55"/>
  <path d="M28 92V36h14l22 30 22-30h14v56H86V58L64 87 42 58v34H28z" fill="url(#g)"/>
</svg>"##;

pub const MOBILE_HTML: &str = r##"<!DOCTYPE html>
<html lang="es">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no, viewport-fit=cover">
<meta name="theme-color" content="#080c18">
<meta name="apple-mobile-web-app-capable" content="yes">
<link rel="manifest" href="/manifest.webmanifest">
<link rel="icon" href="/icon.svg" type="image/svg+xml">
<title>Maca Connect</title>
<style>
  :root {
    --bg: #080c18;
    --surface: rgba(17, 24, 44, 0.84);
    --surface-2: rgba(27, 38, 68, 0.65);
    --border: rgba(125, 207, 255, 0.14);
    --text: #eef3ff;
    --muted: #8f9dc4;
    --accent: #7aa2f7;
    --accent2: #bb9af7;
    --cyan: #7dcfff;
    --ok: #9ece6a;
    --warn: #e0af68;
    --danger: #f7768e;
  }
  * { box-sizing: border-box; -webkit-tap-highlight-color: transparent; }
  html, body { height: 100%; }
  body {
    margin: 0;
    font-family: -apple-system, BlinkMacSystemFont, "Inter", "Segoe UI", Roboto, sans-serif;
    background:
      radial-gradient(640px circle at 92% -10%, rgba(122, 162, 247, 0.24), transparent 58%),
      radial-gradient(540px circle at -10% 42%, rgba(187, 154, 247, 0.17), transparent 58%),
      var(--bg);
    color: var(--text);
    padding: 12px 13px 94px 13px;
    overscroll-behavior: none;
  }
  .wrap { max-width: 540px; margin: 0 auto; display: flex; flex-direction: column; gap: 12px; }
  .header {
    display: flex; align-items: center; justify-content: space-between;
    padding: 11px 14px; background: var(--surface); border: 1px solid var(--border);
    border-radius: 18px; backdrop-filter: blur(18px);
    box-shadow: 0 10px 28px rgba(0, 0, 0, 0.28);
  }
  .brand-row { display: flex; align-items: center; gap: 10px; }
  .brand-row img { width: 34px; height: 34px; border-radius: 10px; }
  .brand { font-weight: 700; font-size: 16px; }
  .sub { font-size: 12px; color: var(--muted); margin-top: 2px; }
  .pill {
    font-size: 11px; font-weight: 700; padding: 5px 10px; border-radius: 999px;
    background: rgba(158, 206, 106, 0.14); color: var(--ok); border: 1px solid rgba(158, 206, 106, 0.34);
    display: flex; align-items: center; gap: 6px;
  }
  .pill.off { background: rgba(224, 175, 104, 0.14); color: var(--warn); border-color: rgba(224, 175, 104, 0.34); }
  .dot { width: 7px; height: 7px; border-radius: 50%; background: currentColor; box-shadow: 0 0 8px currentColor; }

  .card {
    background: var(--surface); border: 1px solid var(--border); border-radius: 20px;
    padding: 15px; display: flex; flex-direction: column; gap: 11px;
    backdrop-filter: blur(16px); box-shadow: 0 10px 26px rgba(0, 0, 0, 0.22);
  }
  .card-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .card h2 { margin: 0; font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 1px; color: var(--muted); }
  .badge {
    font-size: 11px; font-weight: 600; padding: 3px 9px; border-radius: 999px;
    background: rgba(125, 207, 255, 0.12); color: var(--cyan); border: 1px solid rgba(125, 207, 255, 0.22);
  }

  /* Telemetría en vivo */
  .stats-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px; }
  .stat-box {
    background: var(--surface-2); border: 1px solid rgba(255,255,255,0.07);
    border-radius: 14px; padding: 10px 8px; text-align: center;
  }
  .stat-val { font-size: 15px; font-weight: 800; color: var(--text); }
  .stat-lbl { font-size: 10px; color: var(--muted); margin-top: 3px; text-transform: uppercase; letter-spacing: 0.5px; }

  .quick-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px; }
  .qbtn {
    padding: 11px 6px; border-radius: 15px; border: 1px solid rgba(255,255,255,0.08);
    background: var(--surface-2); color: var(--text); display: flex; flex-direction: column;
    align-items: center; gap: 5px; font-size: 11px; font-weight: 600; cursor: pointer; min-width: 0;
  }
  .qbtn .qi { font-size: 18px; line-height: 1; }
  .qbtn:active { transform: scale(0.95); background: rgba(122, 162, 247, 0.22); }

  textarea, input[type="text"], input[type="url"] {
    width: 100%; background: rgba(8, 12, 24, 0.88); color: var(--text);
    border: 1px solid rgba(255,255,255,0.10); border-radius: 14px; padding: 11px 13px;
    font-size: 15px; outline: none; font-family: inherit;
  }
  textarea:focus, input:focus { border-color: rgba(125, 207, 255, 0.55); }
  textarea { min-height: 82px; resize: vertical; }

  .row { display: flex; gap: 8px; flex-wrap: wrap; align-items: center; }
  button, .file-label {
    flex: 1; min-width: 88px; padding: 11px 13px; border-radius: 14px;
    border: 1px solid rgba(255,255,255,0.10); background: rgba(255,255,255,0.06);
    color: var(--text); font-weight: 600; font-size: 13px; cursor: pointer;
    text-align: center; transition: transform 0.08s ease, background 0.12s ease;
  }
  button:active, .file-label:active { transform: scale(0.97); }
  .primary {
    background: linear-gradient(135deg, var(--cyan), var(--accent) 48%, var(--accent2));
    color: #080d1b; border: none; font-weight: 700;
    box-shadow: 0 6px 18px rgba(122, 162, 247, 0.24);
  }
  .danger-btn {
    background: rgba(247, 118, 142, 0.14); border-color: rgba(247, 118, 142, 0.34); color: #ff9cb0;
  }

  .clip-hist { display: flex; flex-direction: column; gap: 6px; }
  .clip-item {
    font-size: 12px; padding: 8px 11px; border-radius: 11px; background: rgba(255,255,255,0.04);
    border: 1px solid rgba(255,255,255,0.07); color: #cfd9f7; cursor: pointer;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .clip-item:active { background: rgba(122, 162, 247, 0.18); }

  /* Reproductor con carátula difuminada */
  .media-stage {
    position: relative; border-radius: 18px; overflow: hidden; padding: 18px 16px;
    background: linear-gradient(135deg, rgba(122, 162, 247, 0.18), rgba(187, 154, 247, 0.15));
    border: 1px solid rgba(125, 207, 255, 0.18);
  }
  .media-bg {
    position: absolute; inset: -16px; background-size: cover; background-position: center;
    filter: blur(22px) brightness(0.42) saturate(1.4); opacity: 0; transition: opacity 0.35s ease;
  }
  .media-inner { position: relative; z-index: 2; display: flex; align-items: center; gap: 14px; }
  .media-cover {
    width: 72px; height: 72px; border-radius: 14px; object-fit: cover; flex-shrink: 0;
    background: rgba(8, 12, 24, 0.65); border: 1px solid rgba(255,255,255,0.14);
    display: none;
  }
  .media-fallback {
    width: 72px; height: 72px; border-radius: 14px; flex-shrink: 0;
    background: rgba(8, 12, 24, 0.55); border: 1px solid rgba(255,255,255,0.12);
    display: flex; align-items: center; justify-content: center; font-size: 28px;
  }
  .track { font-size: 16px; font-weight: 800; line-height: 1.25; }
  .artist { font-size: 12px; color: #cad4f2; margin-top: 4px; }
  .media-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 9px; }

  .slider-row { display: flex; align-items: center; gap: 10px; font-size: 12px; color: var(--muted); }
  .slider-row input[type="range"] { flex: 1; accent-color: var(--accent); height: 6px; }
  .slider-val { min-width: 38px; text-align: right; color: var(--text); font-weight: 700; }

  .progress-wrap { width: 100%; height: 8px; border-radius: 999px; background: rgba(255,255,255,0.08); overflow: hidden; display: none; }
  .progress-fill { height: 100%; width: 0%; background: linear-gradient(90deg, var(--cyan), var(--accent2)); transition: width 0.08s linear; }

  .file-item {
    display: flex; align-items: center; justify-content: space-between; gap: 8px;
    padding: 10px 12px; border-radius: 14px; background: rgba(255,255,255,0.04);
    border: 1px solid rgba(255,255,255,0.07);
  }
  .file-name { font-size: 13px; font-weight: 600; word-break: break-all; }
  .file-meta { font-size: 11px; color: var(--muted); margin-top: 2px; }
  .file-acts { display: flex; align-items: center; gap: 6px; flex-shrink: 0; }
  .dl-link {
    text-decoration: none; padding: 7px 12px; border-radius: 10px; font-size: 12px; font-weight: 700;
    background: rgba(122, 162, 247, 0.22); color: #bcd4ff; white-space: nowrap;
  }
  .rm-btn {
    flex: 0; min-width: 32px; padding: 7px 9px; border-radius: 10px; font-size: 12px;
    background: rgba(247, 118, 142, 0.14); color: #ff9cb0; border-color: rgba(247, 118, 142, 0.28);
  }

  .shot-img {
    width: 100%; border-radius: 14px; border: 1px solid rgba(125, 207, 255, 0.24);
    display: none; margin-top: 4px;
  }

  /* Trackpad Pro */
  .touchpad {
    position: relative; width: 100%; height: 43vh; min-height: 265px; max-height: 410px;
    border-radius: 20px; overflow: hidden;
    background:
      radial-gradient(280px circle at 50% 42%, rgba(122, 162, 247, 0.15), transparent 70%),
      linear-gradient(180deg, rgba(10, 15, 30, 0.97), rgba(14, 21, 40, 0.97));
    border: 1.5px solid rgba(125, 207, 255, 0.25);
    box-shadow: inset 0 0 36px rgba(0, 0, 0, 0.45);
    user-select: none; touch-action: none;
    display: flex; flex-direction: column; align-items: center; justify-content: center;
  }
  .pad-hints {
    pointer-events: none; text-align: center; color: rgba(143, 157, 196, 0.52);
    font-size: 11.5px; line-height: 1.75; padding: 0 16px;
  }
  .pad-badge {
    position: absolute; top: 11px; right: 11px; pointer-events: none;
    font-size: 11px; font-weight: 700; padding: 4px 10px; border-radius: 999px;
    background: rgba(122, 162, 247, 0.24); color: var(--cyan);
    opacity: 0; transition: opacity 0.16s ease;
  }
  .pad-badge.show { opacity: 1; }
  .pad-ripple {
    position: absolute; width: 42px; height: 42px; margin: -21px 0 0 -21px;
    border-radius: 50%; pointer-events: none;
    border: 2px solid var(--cyan); background: rgba(125, 207, 255, 0.22);
    transform: scale(0.3); opacity: 0.9; transition: transform 0.24s ease-out, opacity 0.24s ease-out;
  }
  .pad-clicks { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .pad-btn { padding: 13px 10px; border-radius: 14px; font-size: 13px; background: var(--surface-2); }
  .chk { display: flex; align-items: center; gap: 6px; white-space: nowrap; color: var(--text); font-size: 12px; }

  /* Teclado remoto */
  .key-bar { display: flex; gap: 6px; overflow-x: auto; padding-bottom: 2px; }
  .key-chip {
    flex: 0 0 auto; min-width: 52px; padding: 8px 11px; border-radius: 11px;
    font-size: 12px; font-weight: 700; background: var(--surface-2);
  }

  /* Toggle switch */
  .toggle-row {
    display: flex; align-items: center; justify-content: space-between;
    padding: 10px 12px; border-radius: 14px; background: var(--surface-2);
  }
  .power-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }

  /* Modal Presentación y Confirmación */
  .overlay {
    position: fixed; inset: 0; background: rgba(5, 8, 18, 0.94); backdrop-filter: blur(18px);
    z-index: 80; display: flex; flex-direction: column; justify-content: space-between; padding: 20px 16px;
  }
  .pres-timer { font-size: 46px; font-weight: 800; text-align: center; font-variant-numeric: tabular-nums; color: var(--cyan); }
  .pres-main { display: flex; flex-direction: column; gap: 12px; flex: 1; justify-content: center; margin: 16px 0; }
  .pres-next { height: 155px; font-size: 24px; border-radius: 24px; }
  .pres-prev { height: 76px; font-size: 17px; border-radius: 18px; }

  .confirm-box {
    position: fixed; inset: 0; background: rgba(5, 8, 18, 0.78); backdrop-filter: blur(10px);
    z-index: 90; display: flex; align-items: center; justify-content: center; padding: 20px;
  }
  .confirm-card {
    width: 100%; max-width: 340px; background: #131b33; border: 1px solid rgba(247, 118, 142, 0.35);
    border-radius: 20px; padding: 20px; display: flex; flex-direction: column; gap: 14px;
  }

  .tabbar {
    position: fixed; left: 10px; right: 10px; bottom: 10px; max-width: 540px; margin: 0 auto;
    background: rgba(12, 18, 35, 0.94); backdrop-filter: blur(20px);
    border: 1px solid var(--border); border-radius: 20px;
    display: flex; justify-content: space-around; padding: 5px; z-index: 40;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.45);
  }
  .tab-btn {
    flex: 1; background: none; border: none; color: var(--muted); font-size: 10.5px;
    display: flex; flex-direction: column; align-items: center; gap: 3px; padding: 7px 2px;
    min-width: 0; font-weight: 600; border-radius: 14px;
  }
  .tab-btn .ico { font-size: 17px; line-height: 1; }
  .tab-btn.active { color: #e2ecff; background: rgba(122, 162, 247, 0.2); }

  .toast {
    position: fixed; bottom: 84px; left: 50%; transform: translateX(-50%);
    background: rgba(20, 28, 54, 0.96); border: 1px solid rgba(125, 207, 255, 0.45); color: var(--text);
    padding: 9px 16px; border-radius: 999px; font-size: 13px; display: none; z-index: 100;
    white-space: nowrap; box-shadow: 0 8px 24px rgba(0, 0, 0, 0.42);
  }
  .hidden { display: none !important; }
  input[type="file"] { display: none; }
</style>
</head>
<body>
<div class="wrap">
  <div class="header">
    <div class="brand-row">
      <img src="/icon.svg" alt="Maca Connect">
      <div>
        <div class="brand">Maca Connect</div>
        <div class="sub" id="host-sub">Conectando...</div>
      </div>
    </div>
    <span class="pill off" id="conn-pill"><span class="dot"></span><span id="conn-txt">Sin enlazar</span></span>
  </div>

  <div class="card hidden" id="pair-card">
    <div class="card-head"><h2>Emparejar teléfono</h2><span class="badge">Wi-Fi local</span></div>
    <div class="sub">Abre <b>Maca Connect</b> en tu PC (o ejecuta <b>maca-connect pair</b>) e introduce el PIN de 6 dígitos.</div>
    <input type="text" id="pin-input" placeholder="PIN de 6 dígitos" inputmode="numeric">
    <input type="text" id="dev-name" placeholder="Nombre de este teléfono">
    <button class="primary" onclick="doPairManual()">Enlazar ahora</button>
  </div>

  <div id="app-body" class="hidden">
    <!-- TAB 1: INICIO -->
    <div class="tab-pane" id="tab-home" style="display:flex;flex-direction:column;gap:12px;">
      <div class="card">
        <div class="card-head"><h2>Estado del PC en vivo</h2><span class="badge" id="bat-badge">AC</span></div>
        <div class="stats-grid">
          <div class="stat-box"><div class="stat-val" id="st-cpu">--%</div><div class="stat-lbl">CPU</div></div>
          <div class="stat-box"><div class="stat-val" id="st-ram">--</div><div class="stat-lbl">RAM GB</div></div>
          <div class="stat-box"><div class="stat-val" id="st-temp">--°C</div><div class="stat-lbl">Temp</div></div>
          <div class="stat-box"><div class="stat-val" id="st-bat">--%</div><div class="stat-lbl">Batería</div></div>
        </div>
        <div class="quick-grid">
          <button class="qbtn" onclick="mediaCmd('play-pause')"><span class="qi">⏯</span>Play</button>
          <button class="qbtn" onclick="takeScreenshot(true)"><span class="qi">📸</span>Captura</button>
          <button class="qbtn" onclick="ringPc()"><span class="qi">🔔</span>Sonar</button>
          <button class="qbtn" onclick="askPower('lock', '¿Bloquear la pantalla de tu PC?')"><span class="qi">🔒</span>Bloquear</button>
        </div>
      </div>

      <div class="card">
        <div class="card-head"><h2>Abrir enlace en el PC</h2><span class="badge">Navegador</span></div>
        <div class="row">
          <input type="url" id="url-box" placeholder="https://youtube.com/..." style="flex:2;">
          <button class="primary" style="flex:0 0 90px;" onclick="openUrlOnPc()">Abrir</button>
        </div>
      </div>

      <div class="card">
        <div class="card-head"><h2>Portapapeles</h2><span class="badge">Historial</span></div>
        <textarea id="clip-box" placeholder="Escribe o pega texto para enviarlo al portapapeles de tu PC..."></textarea>
        <div class="row">
          <button class="primary" onclick="sendClipboard()">Enviar al PC</button>
          <button onclick="pullClipboard()">Traer del PC</button>
        </div>
        <div class="clip-hist" id="clip-hist"></div>
      </div>

      <div class="card">
        <div class="card-head"><h2>Aviso al escritorio</h2></div>
        <div class="row">
          <input type="text" id="notif-text" placeholder="Mensaje rápido para mostrar en pantalla..." style="flex:2;">
          <button style="flex:0 0 90px;" onclick="sendNotify()">Enviar</button>
        </div>
      </div>
    </div>

    <!-- TAB 2: TRACKPAD + TECLADO -->
    <div class="tab-pane hidden" id="tab-mouse" style="display:flex;flex-direction:column;gap:10px;">
      <div class="card" style="padding:13px;">
        <div class="card-head">
          <h2>Trackpad Pro (Binario)</h2>
          <div style="display:flex;gap:6px;">
            <button style="flex:0;min-width:0;padding:5px 10px;font-size:11px;" onclick="toggleKeyboard()">⌨️ Teclado</button>
            <button style="flex:0;min-width:0;padding:5px 10px;font-size:11px;" onclick="openPresentation()">📽️ Pres.</button>
          </div>
        </div>
        <div class="touchpad" id="touchpad">
          <div class="pad-badge" id="pad-badge">Listo</div>
          <div class="pad-hints">
            <b>1 dedo</b> mover · <b>1 toque</b> clic izq. · <b>doble toque</b> arrastrar<br>
            <b>2 dedos</b> clic der. y scroll con inercia<br>
            <b>3 dedos</b> ←/→ escritorios · ↑ pantalla completa · ↓ cambiar app
          </div>
        </div>
        <div class="pad-clicks">
          <button class="pad-btn" onclick="padClick(1)">Clic izquierdo</button>
          <button class="pad-btn" onclick="padClick(3)">Clic derecho</button>
        </div>
        <div class="slider-row">
          <span>Velocidad</span>
          <input type="range" id="sens-range" min="0.8" max="3.0" step="0.1" value="1.5">
          <span class="slider-val" id="sens-label">1.5x</span>
          <label class="chk"><input type="checkbox" id="nat-scroll" checked> Natural</label>
        </div>
      </div>

      <div class="card hidden" id="kb-card">
        <div class="card-head"><h2>Teclado y dictado por voz</h2><span class="badge">Directo al PC</span></div>
        <div class="row">
          <input type="text" id="kb-input" placeholder="Escribe o usa el micrófono de tu teclado..." style="flex:2;">
          <button class="primary" style="flex:0 0 88px;" onclick="sendTypedText()">Escribir</button>
        </div>
        <div class="key-bar">
          <button class="key-chip" onclick="sendKey('enter')">Enter ↵</button>
          <button class="key-chip" onclick="sendKey('backspace')">⌫</button>
          <button class="key-chip" onclick="sendKey('escape')">Esc</button>
          <button class="key-chip" onclick="sendKey('tab')">Tab</button>
          <button class="key-chip" onclick="sendKey('super')">Super</button>
          <button class="key-chip" onclick="sendKey('left')">←</button>
          <button class="key-chip" onclick="sendKey('up')">↑</button>
          <button class="key-chip" onclick="sendKey('down')">↓</button>
          <button class="key-chip" onclick="sendKey('right')">→</button>
          <button class="key-chip" onclick="sendKey('copy')">Ctrl+C</button>
          <button class="key-chip" onclick="sendKey('paste')">Ctrl+V</button>
          <button class="key-chip" onclick="sendKey('undo')">Ctrl+Z</button>
        </div>
      </div>
    </div>

    <!-- TAB 3: ARCHIVOS Y CAPTURA -->
    <div class="tab-pane hidden" id="tab-files" style="display:flex;flex-direction:column;gap:12px;">
      <div class="card">
        <div class="card-head"><h2>Enviar archivos al PC</h2><span class="badge">Múltiple · SHA-256</span></div>
        <label class="file-label primary">
          Elegir fotos, videos o documentos
          <input type="file" id="file-input" multiple onchange="uploadFiles(this)">
        </label>
        <div class="progress-wrap" id="prog-wrap"><div class="progress-fill" id="prog-fill"></div></div>
        <div class="sub" id="upload-status">Se guardan en Descargas/MacaConnect.</div>
      </div>

      <div class="card">
        <div class="card-head"><h2>Captura instantánea del PC</h2><span class="badge" id="shot-meta">Listo</span></div>
        <div class="row">
          <button class="primary" onclick="takeScreenshot(false)">📸 Capturar ahora</button>
          <a id="shot-dl" class="dl-link hidden" download="maca-captura.jpg" style="padding:11px 14px;">Guardar</a>
        </div>
        <img id="shot-img" class="shot-img" alt="Captura del PC">
      </div>

      <div class="card">
        <div class="card-head"><h2>Compartidos desde tu PC</h2></div>
        <div id="shared-list"></div>
      </div>
    </div>

    <!-- TAB 4: MEDIA -->
    <div class="tab-pane hidden" id="tab-media" style="display:flex;flex-direction:column;gap:12px;">
      <div class="card">
        <div class="card-head"><h2>Reproducción en vivo</h2><span class="badge" id="media-state">Detenido</span></div>
        <div class="media-stage">
          <div class="media-bg" id="media-bg"></div>
          <div class="media-inner">
            <img id="media-cover" class="media-cover" alt="Carátula">
            <div id="media-fallback" class="media-fallback">🎵</div>
            <div style="min-width:0;">
              <div class="track" id="media-title">Sin reproducción activa</div>
              <div class="artist" id="media-artist">—</div>
            </div>
          </div>
        </div>
        <div class="media-grid">
          <button onclick="mediaCmd('previous')">⏮ Ant.</button>
          <button class="primary" onclick="mediaCmd('play-pause')">⏯ Play</button>
          <button onclick="mediaCmd('next')">Sig. ⏭</button>
        </div>
        <div class="slider-row">
          <span>🔊 Volumen</span>
          <input type="range" id="vol-range" min="0" max="100" step="1" value="50" oninput="onVolInput(this.value)">
          <span class="slider-val" id="vol-label">50%</span>
          <button style="flex:0;min-width:44px;padding:7px;" onclick="mediaCmd('vol-mute')" id="mute-btn">🔇</button>
        </div>
      </div>
    </div>

    <!-- TAB 5: CONTROL DEL PC -->
    <div class="tab-pane hidden" id="tab-pc" style="display:flex;flex-direction:column;gap:12px;">
      <div class="card">
        <div class="card-head"><h2>Pantalla y sonido</h2></div>
        <div class="slider-row">
          <span>☀️ Brillo</span>
          <input type="range" id="bri-range" min="15" max="100" step="1" value="100" oninput="onBriInput(this.value)">
          <span class="slider-val" id="bri-label">100%</span>
        </div>
        <div class="toggle-row">
          <div>
            <div style="font-size:14px;font-weight:700;">🌙 Luz nocturna</div>
            <div class="sub">Reduce luz azul de la pantalla</div>
          </div>
          <input type="checkbox" id="night-toggle" onchange="toggleNightLight(this.checked)" style="width:22px;height:22px;accent-color:#7aa2f7;">
        </div>
        <button onclick="ringPc()">🔔 Hacer sonar el PC (Encontrar equipo)</button>
      </div>

      <div class="card">
        <div class="card-head"><h2>Energía y sesión</h2><span class="badge">Con confirmación</span></div>
        <div class="power-grid">
          <button onclick="askPower('lock', '¿Bloquear la pantalla de tu PC ahora?')">🔒 Bloquear</button>
          <button onclick="askPower('suspend', '¿Suspender tu PC ahora?')">🌙 Suspender</button>
          <button class="danger-btn" onclick="askPower('reboot', '¿Reiniciar tu PC? Se cerrarán las apps abiertas.')">🔄 Reiniciar</button>
          <button class="danger-btn" onclick="askPower('poweroff', '¿Apagar tu PC por completo?')">⏻ Apagar</button>
        </div>
      </div>
    </div>
  </div>
</div>

<!-- MODAL: MODO PRESENTACIÓN -->
<div class="overlay hidden" id="pres-modal">
  <div class="row" style="justify-content:space-between;">
    <div class="brand">Modo Presentación</div>
    <button style="flex:0;min-width:80px;" onclick="closePresentation()">Cerrar</button>
  </div>
  <div class="pres-main">
    <div class="pres-timer" id="pres-timer">00:00</div>
    <div class="row">
      <button onclick="togglePresTimer()" id="pres-tbtn">Iniciar reloj</button>
      <button onclick="resetPresTimer()">Reiniciar</button>
    </div>
    <button class="primary pres-next" onclick="presKey('right')">Siguiente diapositiva ➔</button>
    <button class="pres-prev" onclick="presKey('left')">⬅ Diapositiva anterior</button>
  </div>
  <div class="row">
    <button onclick="presKey('f5')">▶ Iniciar (F5)</button>
    <button onclick="presKey('escape')">Salir (Esc)</button>
  </div>
</div>

<!-- MODAL: CONFIRMACIÓN SEGURA -->
<div class="confirm-box hidden" id="confirm-modal">
  <div class="confirm-card">
    <div class="brand">Confirmar acción</div>
    <div class="sub" id="confirm-msg" style="font-size:14px;color:var(--text);"></div>
    <div class="row">
      <button onclick="closeConfirm()">Cancelar</button>
      <button class="danger-btn" onclick="runConfirmedPower()">Confirmar</button>
    </div>
  </div>
</div>

<nav class="tabbar hidden" id="tabbar">
  <button class="tab-btn active" data-tab="home" onclick="switchTab('home', this)"><span class="ico">⚡</span>Inicio</button>
  <button class="tab-btn" data-tab="mouse" onclick="switchTab('mouse', this)"><span class="ico">🖱️</span>Trackpad</button>
  <button class="tab-btn" data-tab="files" onclick="switchTab('files', this)"><span class="ico">📁</span>Archivos</button>
  <button class="tab-btn" data-tab="media" onclick="switchTab('media', this)"><span class="ico">🎵</span>Media</button>
  <button class="tab-btn" data-tab="pc" onclick="switchTab('pc', this)"><span class="ico">💻</span>PC</button>
</nav>
<div class="toast" id="toast"></div>

<script>
const TOKEN_KEY = "maca_connect_token";
let token = localStorage.getItem(TOKEN_KEY) || "";
let ws = null;
let wsReconnectTimer = null;
let lastArtSignature = "";
let pendingPowerAction = null;

function haptic(ms) {
  try { if (navigator.vibrate) navigator.vibrate(ms); } catch (_) {}
}

function toast(msg) {
  const el = document.getElementById("toast");
  el.textContent = msg;
  el.style.display = "block";
  clearTimeout(window._t);
  window._t = setTimeout(() => { el.style.display = "none"; }, 2500);
}

function switchTab(id, btn) {
  document.querySelectorAll(".tab-pane").forEach(p => p.classList.add("hidden"));
  document.getElementById("tab-" + id).classList.remove("hidden");
  document.querySelectorAll(".tab-btn").forEach(b => b.classList.remove("active"));
  if (btn) btn.classList.add("active");
  else {
    const found = document.querySelector(`.tab-btn[data-tab="${id}"]`);
    if (found) found.classList.add("active");
  }
  if (id === "files") refreshFiles();
  if (id === "media") refreshMedia();
  if (id === "home" || id === "pc") refreshStats();
  if (id === "home") refreshClipHistory();
}

function defaultDeviceName() {
  const ua = navigator.userAgent || "";
  if (/Android/i.test(ua)) return "Teléfono Android";
  if (/iPhone|iPad/i.test(ua)) return "iPhone / iPad";
  return "Dispositivo móvil";
}

function setConnPill(live, text) {
  const pill = document.getElementById("conn-pill");
  document.getElementById("conn-txt").textContent = text;
  pill.classList.toggle("off", !live);
}

async function api(path, opts = {}) {
  const headers = Object.assign({}, opts.headers || {});
  if (token) headers["Authorization"] = "Bearer " + token;
  const res = await fetch(path, Object.assign({}, opts, { headers }));
  if (res.status === 401) {
    localStorage.removeItem(TOKEN_KEY);
    token = "";
    if (ws) { try { ws.close(); } catch (_) {} }
    showPairMode();
    throw new Error("Sesión expirada");
  }
  return res;
}

function showPairMode() {
  document.getElementById("pair-card").classList.remove("hidden");
  document.getElementById("app-body").classList.add("hidden");
  document.getElementById("tabbar").classList.add("hidden");
  setConnPill(false, "Sin enlazar");
  document.getElementById("dev-name").value = defaultDeviceName();
}

function showAppMode(hostName) {
  document.getElementById("pair-card").classList.add("hidden");
  document.getElementById("app-body").classList.remove("hidden");
  document.getElementById("tabbar").classList.remove("hidden");
  document.getElementById("host-sub").textContent = "Conectado a " + hostName;
}

function connectWs() {
  if (!token) return;
  if (ws && (ws.readyState === WebSocket.OPEN || ws.readyState === WebSocket.CONNECTING)) return;
  const proto = location.protocol === "https:" ? "wss:" : "ws:";
  ws = new WebSocket(`${proto}//${location.host}/api/ws?token=${encodeURIComponent(token)}`);
  ws.binaryType = "arraybuffer";
  ws.onopen = () => setConnPill(true, "En vivo");
  ws.onmessage = (ev) => {
    if (typeof ev.data !== "string") return;
    try {
      const msg = JSON.parse(ev.data);
      if (msg.type === "files_updated") refreshFiles();
      else if (msg.type === "clipboard_updated") refreshClipHistory();
      else if (msg.type === "media_updated") applyMediaToUi(msg);
      else if (msg.type === "device_revoked") api("/api/status").catch(() => {});
    } catch (_) {}
  };
  ws.onclose = () => {
    setConnPill(false, "Reconectando");
    clearTimeout(wsReconnectTimer);
    if (token) wsReconnectTimer = setTimeout(connectWs, 1800);
  };
}

function wsSendJson(obj) {
  if (ws && ws.readyState === WebSocket.OPEN) {
    ws.send(JSON.stringify(obj));
    return true;
  }
  return false;
}

function wsSendBin5(op, a, b) {
  if (!ws || ws.readyState !== WebSocket.OPEN) return false;
  const buf = new ArrayBuffer(5);
  const v = new DataView(buf);
  v.setUint8(0, op);
  v.setInt16(1, Math.max(-32000, Math.min(32000, a)), false);
  v.setInt16(3, Math.max(-32000, Math.min(32000, b)), false);
  ws.send(buf);
  return true;
}

function wsSendBin2(op, code) {
  if (!ws || ws.readyState !== WebSocket.OPEN) return false;
  ws.send(new Uint8Array([op, code]));
  return true;
}

async function exchangeCode(code, devName) {
  const res = await fetch("/api/pair/exchange", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ code_or_pin: code.trim(), device_name: devName || defaultDeviceName() })
  });
  if (!res.ok) {
    toast("No se pudo enlazar: " + (await res.text()));
    showPairMode();
    return false;
  }
  const data = await res.json();
  token = data.token;
  localStorage.setItem(TOKEN_KEY, token);
  history.replaceState({}, "", "/");
  toast("Enlazado con " + data.host_name);
  await bootApp();
  return true;
}

async function doPairManual() {
  const pin = document.getElementById("pin-input").value;
  const name = document.getElementById("dev-name").value;
  if (!pin.trim()) return toast("Escribe el PIN de 6 dígitos");
  await exchangeCode(pin, name);
}

async function bootApp() {
  try {
    const res = await api("/api/status");
    const st = await res.json();
    showAppMode(st.host_name);
    connectWs();
    await Promise.all([refreshStats(), refreshFiles(), refreshMedia(), refreshClipHistory()]);
  } catch (_) {}
}

async function refreshStats() {
  if (!token) return;
  try {
    const res = await api("/api/system/stats");
    if (!res.ok) return;
    const s = await res.json();
    document.getElementById("st-cpu").textContent = Math.round(s.cpu_percent) + "%";
    document.getElementById("st-ram").textContent = `${s.ram_used_gb.toFixed(1)}/${s.ram_total_gb.toFixed(0)}`;
    document.getElementById("st-temp").textContent = s.temp_c != null ? Math.round(s.temp_c) + "°C" : "--";
    document.getElementById("st-bat").textContent = s.battery_percent != null ? s.battery_percent + "%" : "AC";
    document.getElementById("bat-badge").textContent = s.battery_percent != null
      ? (s.battery_charging ? "Cargando" : "Batería")
      : "Escritorio";

    document.getElementById("vol-range").value = s.volume_percent;
    document.getElementById("vol-label").textContent = s.volume_percent + "%";
    document.getElementById("mute-btn").textContent = s.muted ? "🔈" : "🔇";
    document.getElementById("bri-range").value = s.brightness_percent;
    document.getElementById("bri-label").textContent = s.brightness_percent + "%";
    document.getElementById("night-toggle").checked = !!s.night_light;
  } catch (_) {}
}

function applyMediaToUi(m) {
  document.getElementById("media-title").textContent = m.title || "Sin reproducción activa";
  document.getElementById("media-artist").textContent = m.artist || "—";
  document.getElementById("media-state").textContent = m.status || "Detenido";
  if (typeof m.volume_percent === "number") {
    document.getElementById("vol-range").value = m.volume_percent;
    document.getElementById("vol-label").textContent = m.volume_percent + "%";
  }
  const cover = document.getElementById("media-cover");
  const fb = document.getElementById("media-fallback");
  const bg = document.getElementById("media-bg");
  const sig = (m.title || "") + "|" + (m.art_url || "");
  if (sig !== lastArtSignature) {
    lastArtSignature = sig;
    if (m.art_url) {
      const src = m.has_local_art
        ? `/api/media/art?token=${encodeURIComponent(token)}&t=${Date.now()}`
        : m.art_url;
      cover.src = src;
      cover.style.display = "block";
      fb.style.display = "none";
      bg.style.backgroundImage = `url("${src}")`;
      bg.style.opacity = "1";
    } else {
      cover.style.display = "none";
      fb.style.display = "flex";
      bg.style.opacity = "0";
    }
  }
}

async function refreshMedia() {
  const res = await api("/api/media");
  if (res.ok) applyMediaToUi(await res.json());
}

async function mediaCmd(action) {
  haptic(10);
  if (!wsSendJson({ type: "media", action })) {
    await api("/api/media", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ action })
    });
  }
  setTimeout(refreshMedia, 260);
}

let volTimer = null;
function onVolInput(val) {
  const n = parseInt(val, 10);
  document.getElementById("vol-label").textContent = n + "%";
  clearTimeout(volTimer);
  volTimer = setTimeout(() => {
    if (!wsSendJson({ type: "volume", percent: n })) {
      api("/api/system/volume", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ percent: n })
      });
    }
  }, 45);
}

let briTimer = null;
function onBriInput(val) {
  const n = parseInt(val, 10);
  document.getElementById("bri-label").textContent = n + "%";
  clearTimeout(briTimer);
  briTimer = setTimeout(() => {
    api("/api/system/brightness", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ percent: n })
    });
  }, 60);
}

async function toggleNightLight(enabled) {
  haptic(12);
  const res = await api("/api/system/night-light", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ enabled })
  });
  if (res.ok) toast(enabled ? "Luz nocturna activada" : "Luz nocturna desactivada");
}

async function ringPc() {
  haptic([20, 40, 20]);
  const res = await api("/api/ring", { method: "POST" });
  if (res.ok) toast("Sonando en tu PC...");
}

function askPower(action, msg) {
  pendingPowerAction = action;
  document.getElementById("confirm-msg").textContent = msg;
  document.getElementById("confirm-modal").classList.remove("hidden");
}
function closeConfirm() {
  pendingPowerAction = null;
  document.getElementById("confirm-modal").classList.add("hidden");
}
async function runConfirmedPower() {
  const act = pendingPowerAction;
  closeConfirm();
  if (!act) return;
  haptic(25);
  const res = await api("/api/system/power", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ action: act })
  });
  if (res.ok) toast("Acción enviada al PC");
}

async function openUrlOnPc() {
  const box = document.getElementById("url-box");
  let url = box.value.trim();
  if (!url) return;
  if (!/^https?:\/\//i.test(url)) url = "https://" + url;
  const res = await api("/api/open-url", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ url })
  });
  if (res.ok) {
    box.value = "";
    haptic(12);
    toast("Abierto en tu navegador del PC");
  } else {
    toast("Enlace inválido");
  }
}

async function sendClipboard() {
  const text = document.getElementById("clip-box").value;
  const res = await api("/api/clipboard", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ text })
  });
  if (res.ok) {
    haptic(10);
    toast("Copiado al portapapeles del PC");
    refreshClipHistory();
  }
}

async function pullClipboard() {
  const res = await api("/api/clipboard");
  if (!res.ok) return;
  const data = await res.json();
  document.getElementById("clip-box").value = data.text || "";
  if (navigator.clipboard && data.text) {
    try { await navigator.clipboard.writeText(data.text); } catch (_) {}
  }
  toast("Portapapeles traído del PC");
  refreshClipHistory();
}

async function refreshClipHistory() {
  const res = await api("/api/clipboard/history");
  if (!res.ok) return;
  const items = await res.json();
  const box = document.getElementById("clip-hist");
  box.innerHTML = "";
  for (const it of items.slice(0, 5)) {
    const d = document.createElement("div");
    d.className = "clip-item";
    d.textContent = (it.source === "pc" ? "💻 " : "📱 ") + it.text;
    d.onclick = () => {
      document.getElementById("clip-box").value = it.text;
      if (navigator.clipboard) navigator.clipboard.writeText(it.text).catch(() => {});
      toast("Cargado en el cuadro");
    };
    box.appendChild(d);
  }
}

async function sendNotify() {
  const box = document.getElementById("notif-text");
  const body = box.value.trim();
  if (!body) return;
  const res = await api("/api/notify", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ title: "Maca Connect", body })
  });
  if (res.ok) {
    box.value = "";
    toast("Notificación enviada al PC");
  }
}

// Subida múltiple con progreso real
async function uploadFiles(input) {
  const files = Array.from(input.files || []);
  if (!files.length) return;
  const st = document.getElementById("upload-status");
  const wrap = document.getElementById("prog-wrap");
  const fill = document.getElementById("prog-fill");
  wrap.style.display = "block";

  let okCount = 0;
  for (let i = 0; i < files.length; i++) {
    const file = files[i];
    const ok = await new Promise((resolve) => {
      const fd = new FormData();
      fd.append("file", file, file.name);
      const xhr = new XMLHttpRequest();
      xhr.open("POST", "/api/files/upload");
      if (token) xhr.setRequestHeader("Authorization", "Bearer " + token);
      xhr.upload.onprogress = (e) => {
        if (e.lengthComputable) {
          const pct = Math.round(((i + e.loaded / e.total) / files.length) * 100);
          fill.style.width = pct + "%";
          st.textContent = `Enviando ${i + 1}/${files.length}: ${file.name} (${pct}%)`;
        }
      };
      xhr.onload = () => resolve(xhr.status >= 200 && xhr.status < 300);
      xhr.onerror = () => resolve(false);
      xhr.send(fd);
    });
    if (ok) okCount++;
  }
  input.value = "";
  fill.style.width = "100%";
  st.textContent = `${okCount}/${files.length} archivo(s) guardados en Descargas/MacaConnect.`;
  haptic(16);
  toast(`${okCount} archivo(s) enviados al PC`);
  setTimeout(() => { wrap.style.display = "none"; }, 1800);
}

async function refreshFiles() {
  const res = await api("/api/files");
  if (!res.ok) return;
  const files = await res.json();
  const list = document.getElementById("shared-list");
  list.innerHTML = "";
  const outgoing = files.filter(f => f.direction === "shared");
  if (!outgoing.length) {
    list.innerHTML = '<div class="sub">Usa <b>maca-connect send &lt;archivo&gt;</b> en tu PC para enviarlo aquí al instante.</div>';
    return;
  }
  for (const f of outgoing) {
    const div = document.createElement("div");
    div.className = "file-item";
    const kb = Math.max(1, Math.round(f.size_bytes / 1024));
    div.innerHTML = `<div><div class="file-name"></div><div class="file-meta">${kb} KB · Desde PC</div></div>` +
      `<div class="file-acts"><a class="dl-link" href="/api/files/download/${encodeURIComponent(f.name)}?token=${encodeURIComponent(token)}" download>Bajar</a>` +
      `<button class="rm-btn" title="Quitar">✕</button></div>`;
    div.querySelector(".file-name").textContent = f.name;
    div.querySelector(".rm-btn").onclick = () => removeSharedFile(f.name);
    list.appendChild(div);
  }
}

async function removeSharedFile(name) {
  const res = await api(`/api/files/shared/${encodeURIComponent(name)}`, { method: "DELETE" });
  if (res.ok) {
    toast("Quitado de la lista");
    refreshFiles();
  }
}

async function takeScreenshot(jumpToTab) {
  haptic(12);
  if (jumpToTab) switchTab("files");
  document.getElementById("shot-meta").textContent = "Capturando...";
  const res = await api("/api/screenshot", { method: "POST" });
  if (!res.ok) {
    document.getElementById("shot-meta").textContent = "Error";
    return toast("No se pudo capturar pantalla");
  }
  const data = await res.json();
  const imgUrl = `/api/screenshot/latest?token=${encodeURIComponent(token)}&t=${data.timestamp}`;
  const img = document.getElementById("shot-img");
  const dl = document.getElementById("shot-dl");
  img.src = imgUrl;
  img.style.display = "block";
  dl.href = imgUrl;
  dl.classList.remove("hidden");
  document.getElementById("shot-meta").textContent = `${data.width}x${data.height}`;
  toast("Captura recibida");
}

// Teclado remoto
function toggleKeyboard() {
  const card = document.getElementById("kb-card");
  card.classList.toggle("hidden");
  if (!card.classList.contains("hidden")) {
    document.getElementById("kb-input").focus();
  }
}

async function sendTypedText() {
  const box = document.getElementById("kb-input");
  const text = box.value;
  if (!text) return;
  haptic(8);
  if (!wsSendJson({ type: "text", text })) {
    await api("/api/keyboard/text", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ text })
    });
  }
  box.value = "";
}

document.getElementById("kb-input").addEventListener("keydown", (e) => {
  if (e.key === "Enter") {
    e.preventDefault();
    sendTypedText();
  }
});

function sendKey(key) {
  haptic(10);
  if (!wsSendJson({ type: "key", key })) {
    api("/api/keyboard/key", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ key })
    });
  }
}

// Modo Presentación
let presSecs = 0, presIv = null;
function fmtTimer(s) {
  const m = String(Math.floor(s / 60)).padStart(2, "0");
  const r = String(s % 60).padStart(2, "0");
  return `${m}:${r}`;
}
function openPresentation() {
  document.getElementById("pres-modal").classList.remove("hidden");
}
function closePresentation() {
  document.getElementById("pres-modal").classList.add("hidden");
}
function togglePresTimer() {
  const btn = document.getElementById("pres-tbtn");
  if (presIv) {
    clearInterval(presIv);
    presIv = null;
    btn.textContent = "Reanudar";
  } else {
    presIv = setInterval(() => {
      presSecs++;
      document.getElementById("pres-timer").textContent = fmtTimer(presSecs);
    }, 1000);
    btn.textContent = "Pausar";
  }
}
function resetPresTimer() {
  presSecs = 0;
  document.getElementById("pres-timer").textContent = "00:00";
}
function presKey(k) {
  haptic(16);
  sendKey(k);
}

function padClick(code) {
  haptic(10);
  wsSendBin2(0x03, code);
}

// Trackpad Pro: tramas binarias 5B, suavizado EMA, curva suave, scroll con inercia y gestos de 3 dedos
(function initTouchpad() {
  const pad = document.getElementById("touchpad");
  const badge = document.getElementById("pad-badge");
  const sensRange = document.getElementById("sens-range");
  const sensLabel = document.getElementById("sens-label");
  const natCheck = document.getElementById("nat-scroll");

  let sens = parseFloat(localStorage.getItem("mc_sens") || "1.5");
  let naturalScroll = localStorage.getItem("mc_nat") !== "0";
  sensRange.value = sens;
  sensLabel.textContent = sens.toFixed(1) + "x";
  natCheck.checked = naturalScroll;

  sensRange.addEventListener("input", () => {
    sens = parseFloat(sensRange.value);
    sensLabel.textContent = sens.toFixed(1) + "x";
    localStorage.setItem("mc_sens", String(sens));
  });
  natCheck.addEventListener("change", () => {
    naturalScroll = natCheck.checked;
    localStorage.setItem("mc_nat", naturalScroll ? "1" : "0");
  });

  let badgeTimer = null;
  function showBadge(txt, sticky) {
    badge.textContent = txt;
    badge.classList.add("show");
    clearTimeout(badgeTimer);
    if (!sticky) badgeTimer = setTimeout(() => badge.classList.remove("show"), 900);
  }

  function spawnRipple(clientX, clientY) {
    const r = pad.getBoundingClientRect();
    const dot = document.createElement("div");
    dot.className = "pad-ripple";
    dot.style.left = (clientX - r.left) + "px";
    dot.style.top = (clientY - r.top) + "px";
    pad.appendChild(dot);
    requestAnimationFrame(() => {
      dot.style.transform = "scale(1.65)";
      dot.style.opacity = "0";
    });
    setTimeout(() => dot.remove(), 250);
  }

  let mode = "idle"; // idle | one | two | three | drag
  let maxTouches = 0;
  let lastX = 0, lastY = 0, totalMove = 0, startAt = 0, lastTapAt = 0;
  let smoothDx = 0, smoothDy = 0, accX = 0, accY = 0, lastSendAt = 0;
  let twoX = 0, twoY = 0, twoMove = 0, twoStartAt = 0;
  let scrollAccX = 0, scrollAccY = 0, scrollVelX = 0, scrollVelY = 0, inertiaId = 0;
  let threeStartX = 0, threeStartY = 0, threeFired = false;
  let tapClientX = 0, tapClientY = 0;

  function stopInertia() {
    if (inertiaId) {
      cancelAnimationFrame(inertiaId);
      inertiaId = 0;
    }
    scrollVelX = 0;
    scrollVelY = 0;
  }

  function startInertia() {
    const STEP = 14;
    function step() {
      scrollVelX *= 0.90;
      scrollVelY *= 0.90;
      if (Math.abs(scrollVelX) < 0.7 && Math.abs(scrollVelY) < 0.7) {
        inertiaId = 0;
        return;
      }
      scrollAccX += scrollVelX;
      scrollAccY += scrollVelY;
      const sx = Math.trunc(scrollAccX / STEP);
      const sy = Math.trunc(scrollAccY / STEP);
      if (sx !== 0 || sy !== 0) {
        scrollAccX -= sx * STEP;
        scrollAccY -= sy * STEP;
        wsSendBin5(0x02, sx, sy);
      }
      inertiaId = requestAnimationFrame(step);
    }
    inertiaId = requestAnimationFrame(step);
  }

  function flushMove(force) {
    const now = performance.now();
    if (!force && now - lastSendAt < 8) return;
    const dx = Math.trunc(accX);
    const dy = Math.trunc(accY);
    if (dx !== 0 || dy !== 0) {
      wsSendBin5(0x01, dx, dy);
      accX -= dx;
      accY -= dy;
      lastSendAt = now;
    }
  }

  function centroid(touches, count) {
    let x = 0, y = 0;
    for (let i = 0; i < count; i++) {
      x += touches[i].clientX;
      y += touches[i].clientY;
    }
    return { x: x / count, y: y / count };
  }

  pad.addEventListener("touchstart", (e) => {
    e.preventDefault();
    stopInertia();
    const n = e.touches.length;
    maxTouches = Math.max(maxTouches, n);
    const now = performance.now();

    if (n === 1 && mode === "idle") {
      const t = e.touches[0];
      lastX = t.clientX; lastY = t.clientY;
      tapClientX = t.clientX; tapClientY = t.clientY;
      totalMove = 0; startAt = now;
      smoothDx = 0; smoothDy = 0; accX = 0; accY = 0;
      if (now - lastTapAt < 240) {
        mode = "drag";
        wsSendBin2(0x04, 1);
        haptic(14);
        showBadge("Arrastrando...", true);
      } else {
        mode = "one";
      }
    } else if (n === 2) {
      if (mode === "drag") wsSendBin2(0x05, 1);
      mode = "two";
      const m = centroid(e.touches, 2);
      twoX = m.x; twoY = m.y;
      twoMove = 0; twoStartAt = now;
      scrollAccX = 0; scrollAccY = 0;
    } else if (n >= 3) {
      if (mode === "drag") wsSendBin2(0x05, 1);
      mode = "three";
      const m = centroid(e.touches, 3);
      threeStartX = m.x; threeStartY = m.y;
      threeFired = false;
    }
  }, { passive: false });

  pad.addEventListener("touchmove", (e) => {
    e.preventDefault();
    if ((mode === "one" || mode === "drag") && e.touches.length === 1 && maxTouches === 1) {
      const t = e.touches[0];
      const rdx = t.clientX - lastX;
      const rdy = t.clientY - lastY;
      lastX = t.clientX; lastY = t.clientY;

      // Suavizado EMA para eliminar micro-temblor táctil sin meter lag
      smoothDx = smoothDx * 0.30 + rdx * 0.70;
      smoothDy = smoothDy * 0.30 + rdy * 0.70;
      const speed = Math.hypot(smoothDx, smoothDy);
      totalMove += Math.hypot(rdx, rdy);

      const gain = sens * (0.58 + Math.pow(Math.min(speed, 34) / 14, 1.32) * 1.12);
      accX += smoothDx * gain;
      accY += smoothDy * gain;
      flushMove(false);
    } else if (mode === "two" && e.touches.length === 2 && maxTouches === 2) {
      const m = centroid(e.touches, 2);
      const dx = m.x - twoX;
      const dy = m.y - twoY;
      twoX = m.x; twoY = m.y;
      twoMove += Math.hypot(dx, dy);

      const dir = naturalScroll ? -1 : 1;
      const sdx = dx * dir;
      const sdy = dy * dir;
      scrollVelX = scrollVelX * 0.5 + sdx * 0.5;
      scrollVelY = scrollVelY * 0.5 + sdy * 0.5;
      scrollAccX += sdx;
      scrollAccY += sdy;

      const STEP = 14;
      const sx = Math.trunc(scrollAccX / STEP);
      const sy = Math.trunc(scrollAccY / STEP);
      if (sx !== 0 || sy !== 0) {
        scrollAccX -= sx * STEP;
        scrollAccY -= sy * STEP;
        wsSendBin5(0x02, sx, sy);
        showBadge("Scroll", false);
      }
    } else if (mode === "three" && e.touches.length >= 3 && !threeFired) {
      const m = centroid(e.touches, 3);
      const dx = m.x - threeStartX;
      const dy = m.y - threeStartY;
      if (Math.hypot(dx, dy) > 44) {
        threeFired = true;
        let g = "";
        let label = "";
        if (Math.abs(dx) > Math.abs(dy)) {
          g = dx < 0 ? "three_left" : "three_right";
          label = dx < 0 ? "Escritorio →" : "← Escritorio";
        } else {
          g = dy < 0 ? "three_up" : "three_down";
          label = dy < 0 ? "Pantalla completa" : "Cambiar ventana";
        }
        haptic(20);
        wsSendJson({ type: "gesture", gesture: g });
        showBadge(label, false);
      }
    }
  }, { passive: false });

  function finishTouch(e) {
    e.preventDefault();
    if (e.touches.length > 0) return;

    flushMove(true);
    const now = performance.now();
    if (mode === "drag") {
      wsSendBin2(0x05, 1);
      haptic(8);
      showBadge("Soltado", false);
    } else if (maxTouches === 2) {
      if (twoMove < 18 && (now - twoStartAt) < 280) {
        wsSendBin2(0x03, 3);
        haptic(14);
        spawnRipple(twoX, twoY);
        showBadge("Clic derecho", false);
      } else if (Math.abs(scrollVelY) > 2.2 || Math.abs(scrollVelX) > 2.2) {
        startInertia();
      }
    } else if (maxTouches === 1 && totalMove < 10 && (now - startAt) < 230) {
      wsSendBin2(0x03, 1);
      haptic(10);
      spawnRipple(tapClientX, tapClientY);
      showBadge("Clic izquierdo", false);
      lastTapAt = now;
    }

    mode = "idle";
    maxTouches = 0;
  }

  pad.addEventListener("touchend", finishTouch, { passive: false });
  pad.addEventListener("touchcancel", finishTouch, { passive: false });
})();

(async function init() {
  const params = new URLSearchParams(window.location.search);
  const pairCode = params.get("pair");
  if (pairCode) {
    await exchangeCode(pairCode, defaultDeviceName());
    return;
  }
  if (token) {
    await bootApp();
  } else {
    showPairMode();
  }
  setInterval(() => {
    if (!token || document.hidden) return;
    if (!document.getElementById("tab-home").classList.contains("hidden")
      || !document.getElementById("tab-pc").classList.contains("hidden")) {
      refreshStats();
    }
    if (!document.getElementById("tab-media").classList.contains("hidden")) {
      refreshMedia();
    }
  }, 4000);
})();
</script>
</body>
</html>
"##;

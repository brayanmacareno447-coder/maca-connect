pub const PWA_MANIFEST: &str = r##"{
  "name": "Maca Connect",
  "short_name": "Maca Connect",
  "start_url": "/",
  "display": "standalone",
  "background_color": "#060913",
  "theme_color": "#060913",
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
      <stop offset="52%" stop-color="#7aa2f7"/>
      <stop offset="100%" stop-color="#bb9af7"/>
    </linearGradient>
  </defs>
  <rect width="128" height="128" rx="30" fill="#060913"/>
  <rect x="6" y="6" width="116" height="116" rx="25" fill="none" stroke="url(#g)" stroke-width="4" opacity="0.6"/>
  <path d="M28 92V36h14l22 30 22-30h14v56H86V58L64 87 42 58v34H28z" fill="url(#g)"/>
</svg>"##;

pub const MOBILE_HTML: &str = r##"<!DOCTYPE html>
<html lang="es">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no, viewport-fit=cover">
<meta name="theme-color" content="#060913">
<meta name="apple-mobile-web-app-capable" content="yes">
<link rel="manifest" href="/manifest.webmanifest">
<link rel="icon" href="/icon.svg" type="image/svg+xml">
<title>Maca Connect</title>
<style>
  :root {
    --bg: #060913;
    --surface: rgba(15, 21, 40, 0.78);
    --surface-solid: #10172b;
    --surface-2: rgba(25, 35, 64, 0.62);
    --border: rgba(135, 196, 255, 0.14);
    --border-hi: rgba(125, 207, 255, 0.34);
    --text: #f1f5ff;
    --muted: #8c9bc2;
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
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Display", "Inter", "Segoe UI", Roboto, sans-serif;
    background:
      radial-gradient(680px circle at 95% -12%, rgba(122, 162, 247, 0.25), transparent 58%),
      radial-gradient(560px circle at -12% 38%, rgba(187, 154, 247, 0.19), transparent 56%),
      radial-gradient(460px circle at 50% 105%, rgba(125, 207, 255, 0.10), transparent 55%),
      var(--bg);
    background-attachment: fixed;
    color: var(--text);
    padding: 12px 13px 96px 13px;
    overscroll-behavior: none;
  }
  .wrap { max-width: 560px; margin: 0 auto; display: flex; flex-direction: column; gap: 12px; }

  .header {
    display: flex; align-items: center; justify-content: space-between;
    padding: 11px 14px; background: var(--surface); border: 1px solid var(--border);
    border-radius: 20px; backdrop-filter: blur(22px);
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.34), inset 0 1px 0 rgba(255,255,255,0.06);
  }
  .brand-row { display: flex; align-items: center; gap: 11px; }
  .brand-row img { width: 34px; height: 34px; border-radius: 11px; box-shadow: 0 4px 12px rgba(122,162,247,0.28); }
  .brand { font-weight: 700; font-size: 16px; letter-spacing: -0.2px; }
  .sub { font-size: 12px; color: var(--muted); margin-top: 1px; }
  .pill {
    font-size: 11px; font-weight: 700; padding: 5px 11px; border-radius: 999px;
    background: rgba(158, 206, 106, 0.14); color: var(--ok); border: 1px solid rgba(158, 206, 106, 0.34);
    display: flex; align-items: center; gap: 6px;
  }
  .pill.off { background: rgba(224, 175, 104, 0.14); color: var(--warn); border-color: rgba(224, 175, 104, 0.34); }
  .dot { width: 7px; height: 7px; border-radius: 50%; background: currentColor; box-shadow: 0 0 9px currentColor; }

  .card {
    background: var(--surface); border: 1px solid var(--border); border-radius: 22px;
    padding: 16px; display: flex; flex-direction: column; gap: 12px;
    backdrop-filter: blur(20px);
    box-shadow: 0 12px 30px rgba(0, 0, 0, 0.25), inset 0 1px 0 rgba(255,255,255,0.05);
  }
  .card-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .card h2 { margin: 0; font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 1.05px; color: var(--muted); }
  .badge {
    font-size: 11px; font-weight: 700; padding: 3px 9px; border-radius: 999px;
    background: rgba(125, 207, 255, 0.12); color: var(--cyan); border: 1px solid rgba(125, 207, 255, 0.24);
  }

  /* Telemetría */
  .stats-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px; }
  .stat-box {
    background: linear-gradient(180deg, rgba(31, 43, 76, 0.65), rgba(18, 25, 48, 0.65));
    border: 1px solid rgba(255,255,255,0.08);
    border-radius: 15px; padding: 10px 6px; text-align: center;
  }
  .stat-val { font-size: 15px; font-weight: 800; color: var(--text); font-variant-numeric: tabular-nums; }
  .stat-lbl { font-size: 9.5px; color: var(--muted); margin-top: 3px; text-transform: uppercase; letter-spacing: 0.6px; }

  .quick-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px; }
  .qbtn {
    padding: 12px 6px; border-radius: 16px; border: 1px solid rgba(255,255,255,0.08);
    background: var(--surface-2); color: var(--text); display: flex; flex-direction: column;
    align-items: center; gap: 6px; font-size: 11px; font-weight: 600; cursor: pointer; min-width: 0;
  }
  .qbtn svg { width: 20px; height: 20px; stroke: var(--cyan); fill: none; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .qbtn:active { transform: scale(0.95); background: rgba(122, 162, 247, 0.24); }

  textarea, input[type="text"], input[type="url"] {
    width: 100%; background: rgba(6, 10, 21, 0.90); color: var(--text);
    border: 1px solid rgba(255,255,255,0.10); border-radius: 14px; padding: 11px 13px;
    font-size: 15px; outline: none; font-family: inherit;
  }
  textarea:focus, input:focus { border-color: var(--border-hi); box-shadow: 0 0 0 3px rgba(122, 162, 247, 0.14); }
  textarea { min-height: 82px; resize: vertical; }

  .row { display: flex; gap: 8px; flex-wrap: wrap; align-items: center; }
  button, .file-label {
    flex: 1; min-width: 84px; padding: 11px 13px; border-radius: 14px;
    border: 1px solid rgba(255,255,255,0.10); background: rgba(255,255,255,0.06);
    color: var(--text); font-weight: 600; font-size: 13px; cursor: pointer;
    text-align: center; transition: transform 0.08s ease, background 0.14s ease, border-color 0.14s ease;
  }
  button:active, .file-label:active { transform: scale(0.96); }
  .primary {
    background: linear-gradient(135deg, var(--cyan), var(--accent) 46%, var(--accent2));
    color: #060913; border: none; font-weight: 700;
    box-shadow: 0 8px 20px rgba(122, 162, 247, 0.28);
  }
  .danger-btn {
    background: rgba(247, 118, 142, 0.14); border-color: rgba(247, 118, 142, 0.34); color: #ff9eb2;
  }
  .seg {
    display: flex; background: rgba(7, 11, 22, 0.85); border: 1px solid rgba(255,255,255,0.08);
    border-radius: 13px; padding: 3px; gap: 3px;
  }
  .seg button {
    flex: 1; min-width: 0; padding: 7px 8px; border-radius: 10px; border: none;
    background: transparent; color: var(--muted); font-size: 11.5px; font-weight: 700;
  }
  .seg button.active {
    background: linear-gradient(135deg, rgba(125,207,255,0.22), rgba(187,154,247,0.24));
    color: #f3f7ff; box-shadow: inset 0 0 0 1px rgba(125,207,255,0.32);
  }

  /* Pantalla Remota en Vivo */
  .screen-shell {
    position: relative; width: 100%; border-radius: 18px; overflow: hidden;
    background: #03050b; border: 1px solid var(--border-hi);
    min-height: 215px; display: flex; align-items: center; justify-content: center;
    box-shadow: 0 14px 34px rgba(0, 0, 0, 0.5);
  }
  .screen-shell.is-fs {
    position: fixed; inset: 0; z-index: 95; border-radius: 0; border: none;
    width: 100vw; height: 100vh; background: #000;
  }
  #remote-canvas {
    display: block; max-width: 100%; max-height: 62vh; width: 100%; height: auto;
    touch-action: none; user-select: none;
  }
  .screen-shell.is-fs #remote-canvas {
    max-width: 100vw; max-height: 100vh; width: auto; height: auto;
  }
  .screen-placeholder {
    position: absolute; inset: 0; display: flex; flex-direction: column;
    align-items: center; justify-content: center; gap: 10px; padding: 20px; text-align: center;
    background: radial-gradient(circle at center, rgba(122,162,247,0.14), rgba(4,7,16,0.92));
  }
  .screen-hud {
    position: absolute; top: 10px; left: 10px; right: 10px; z-index: 5;
    display: flex; align-items: center; justify-content: space-between; gap: 6px;
    pointer-events: none;
  }
  .hud-pill {
    pointer-events: auto; font-size: 11px; font-weight: 700; padding: 5px 10px; border-radius: 999px;
    background: rgba(8, 12, 24, 0.78); backdrop-filter: blur(12px);
    border: 1px solid rgba(125,207,255,0.25); color: var(--text);
    display: flex; align-items: center; gap: 6px;
  }
  .hud-actions { display: flex; gap: 6px; pointer-events: auto; }
  .hud-btn {
    flex: 0; min-width: 0; padding: 6px 10px; border-radius: 999px; font-size: 11.5px;
    background: rgba(8, 12, 24, 0.80); backdrop-filter: blur(12px);
    border: 1px solid rgba(255,255,255,0.16); color: var(--text);
  }
  .touch-ring {
    position: absolute; width: 34px; height: 34px; margin: -17px 0 0 -17px; border-radius: 50%;
    border: 2px solid var(--cyan); background: rgba(125,207,255,0.25);
    pointer-events: none; z-index: 8; transform: scale(0.35); opacity: 0.95;
    transition: transform 0.24s ease-out, opacity 0.24s ease-out;
  }
  .fs-kb-bar {
    position: absolute; bottom: 12px; left: 12px; right: 12px; z-index: 12;
    background: rgba(10, 15, 30, 0.92); backdrop-filter: blur(16px);
    border: 1px solid var(--border-hi); border-radius: 16px; padding: 10px;
    display: flex; flex-direction: column; gap: 8px;
  }

  .clip-hist { display: flex; flex-direction: column; gap: 6px; }
  .clip-item {
    font-size: 12px; padding: 8px 11px; border-radius: 11px; background: rgba(255,255,255,0.04);
    border: 1px solid rgba(255,255,255,0.07); color: #cfd9f7; cursor: pointer;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }

  /* Reproductor */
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
    background: rgba(8, 12, 24, 0.65); border: 1px solid rgba(255,255,255,0.14); display: none;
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
  .slider-val { min-width: 40px; text-align: right; color: var(--text); font-weight: 700; }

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
  .shot-img { width: 100%; border-radius: 14px; border: 1px solid rgba(125,207,255,0.24); display: none; margin-top: 4px; }

  /* Trackpad */
  .touchpad {
    position: relative; width: 100%; height: 43vh; min-height: 265px; max-height: 410px;
    border-radius: 20px; overflow: hidden;
    background:
      radial-gradient(280px circle at 50% 42%, rgba(122, 162, 247, 0.16), transparent 70%),
      linear-gradient(180deg, rgba(9, 14, 28, 0.97), rgba(14, 21, 40, 0.97));
    border: 1.5px solid rgba(125, 207, 255, 0.26);
    box-shadow: inset 0 0 36px rgba(0, 0, 0, 0.45);
    user-select: none; touch-action: none;
    display: flex; flex-direction: column; align-items: center; justify-content: center;
  }
  .pad-hints {
    pointer-events: none; text-align: center; color: rgba(143, 157, 196, 0.54);
    font-size: 11.5px; line-height: 1.75; padding: 0 16px;
  }
  .pad-badge {
    position: absolute; top: 11px; right: 11px; pointer-events: none;
    font-size: 11px; font-weight: 700; padding: 4px 10px; border-radius: 999px;
    background: rgba(122, 162, 247, 0.24); color: var(--cyan);
    opacity: 0; transition: opacity 0.16s ease;
  }
  .pad-badge.show { opacity: 1; }
  .pad-clicks { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .pad-btn { padding: 13px 10px; border-radius: 14px; font-size: 13px; background: var(--surface-2); }
  .chk { display: flex; align-items: center; gap: 6px; white-space: nowrap; color: var(--text); font-size: 12px; }

  .key-bar { display: flex; gap: 6px; overflow-x: auto; padding-bottom: 2px; }
  .key-chip {
    flex: 0 0 auto; min-width: 50px; padding: 8px 11px; border-radius: 11px;
    font-size: 12px; font-weight: 700; background: var(--surface-2);
  }

  .toggle-row {
    display: flex; align-items: center; justify-content: space-between;
    padding: 11px 13px; border-radius: 15px; background: var(--surface-2);
  }
  .power-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }

  .overlay {
    position: fixed; inset: 0; background: rgba(5, 8, 18, 0.95); backdrop-filter: blur(20px);
    z-index: 80; display: flex; flex-direction: column; justify-content: space-between; padding: 20px 16px;
  }
  .pres-timer { font-size: 46px; font-weight: 800; text-align: center; font-variant-numeric: tabular-nums; color: var(--cyan); }
  .pres-main { display: flex; flex-direction: column; gap: 12px; flex: 1; justify-content: center; margin: 16px 0; }
  .pres-next { height: 155px; font-size: 24px; border-radius: 24px; }
  .pres-prev { height: 76px; font-size: 17px; border-radius: 18px; }

  .confirm-box {
    position: fixed; inset: 0; background: rgba(5, 8, 18, 0.78); backdrop-filter: blur(10px);
    z-index: 98; display: flex; align-items: center; justify-content: center; padding: 20px;
  }
  .confirm-card {
    width: 100%; max-width: 340px; background: #131b33; border: 1px solid rgba(247, 118, 142, 0.35);
    border-radius: 22px; padding: 20px; display: flex; flex-direction: column; gap: 14px;
  }

  /* Barra inferior Glass con iconos SVG */
  .tabbar {
    position: fixed; left: 10px; right: 10px; bottom: 10px; max-width: 560px; margin: 0 auto;
    background: rgba(11, 16, 32, 0.92); backdrop-filter: blur(22px);
    border: 1px solid rgba(135, 196, 255, 0.16); border-radius: 22px;
    display: flex; justify-content: space-around; padding: 5px; z-index: 40;
    box-shadow: 0 14px 34px rgba(0, 0, 0, 0.5), inset 0 1px 0 rgba(255,255,255,0.06);
  }
  .tab-btn {
    flex: 1; background: none; border: none; color: var(--muted); font-size: 10px;
    display: flex; flex-direction: column; align-items: center; gap: 3px; padding: 7px 2px;
    min-width: 0; font-weight: 700; border-radius: 15px;
  }
  .tab-btn svg { width: 19px; height: 19px; stroke: currentColor; fill: none; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .tab-btn.active {
    color: #eef4ff;
    background: linear-gradient(135deg, rgba(125,207,255,0.18), rgba(187,154,247,0.20));
    box-shadow: inset 0 0 0 1px rgba(125,207,255,0.24);
  }

  .toast {
    position: fixed; bottom: 86px; left: 50%; transform: translateX(-50%);
    background: rgba(17, 25, 48, 0.96); border: 1px solid rgba(125, 207, 255, 0.45); color: var(--text);
    padding: 9px 16px; border-radius: 999px; font-size: 13px; display: none; z-index: 110;
    white-space: nowrap; box-shadow: 0 8px 24px rgba(0, 0, 0, 0.45);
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
          <button class="qbtn" onclick="switchTab('screen')">
            <svg viewBox="0 0 24 24"><rect x="2" y="3" width="20" height="14" rx="2"/><path d="M8 21h8M12 17v4"/></svg>
            Ver PC
          </button>
          <button class="qbtn" onclick="takeScreenshot(true)">
            <svg viewBox="0 0 24 24"><path d="M23 19a2 2 0 0 1-2 2H3a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4l2-3h6l2 3h4a2 2 0 0 1 2 2z"/><circle cx="12" cy="13" r="4"/></svg>
            Captura
          </button>
          <button class="qbtn" onclick="ringPc()">
            <svg viewBox="0 0 24 24"><path d="M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9"/><path d="M13.73 21a2 2 0 0 1-3.46 0"/></svg>
            Sonar
          </button>
          <button class="qbtn" onclick="askPower('lock', '¿Bloquear la pantalla de tu PC?')">
            <svg viewBox="0 0 24 24"><rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg>
            Bloquear
          </button>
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

    <!-- TAB 2: PANTALLA REMOTA EN VIVO -->
    <div class="tab-pane hidden" id="tab-screen" style="display:flex;flex-direction:column;gap:11px;">
      <div class="card" style="padding:13px;">
        <div class="card-head">
          <h2>Pantalla del PC en vivo</h2>
          <span class="badge" id="scr-status">En pausa</span>
        </div>

        <div class="screen-shell" id="screen-shell">
          <div class="screen-hud">
            <div class="hud-pill" id="scr-fps">En espera</div>
            <div class="hud-actions">
              <button class="hud-btn" onclick="toggleFsKb()">⌨️</button>
              <button class="hud-btn" onclick="toggleScreenMode()" id="hud-mode-btn">Táctil</button>
              <button class="hud-btn" onclick="toggleScreenFullscreen()" id="hud-fs-btn">⛶</button>
            </div>
          </div>

          <canvas id="remote-canvas" width="1280" height="720"></canvas>

          <div class="screen-placeholder" id="scr-placeholder">
            <div style="font-size:15px;font-weight:700;">Controla tu escritorio desde aquí</div>
            <div class="sub">Toca para hacer clic, mantén para clic derecho o usa pantalla completa horizontal.</div>
            <button class="primary" style="flex:0;padding:11px 22px;" onclick="startScreenStream()">Conectar pantalla en vivo</button>
          </div>

          <div class="fs-kb-bar hidden" id="fs-kb-bar">
            <div class="row">
              <input type="text" id="fs-kb-input" placeholder="Escribir en tu PC..." style="flex:2;">
              <button class="primary" style="flex:0 0 78px;" onclick="sendFsText()">Enviar</button>
              <button style="flex:0 0 42px;min-width:0;" onclick="toggleFsKb()">✕</button>
            </div>
            <div class="key-bar">
              <button class="key-chip" onclick="sendKey('enter')">Enter</button>
              <button class="key-chip" onclick="sendKey('backspace')">⌫</button>
              <button class="key-chip" onclick="sendKey('escape')">Esc</button>
              <button class="key-chip" onclick="sendKey('super')">Super</button>
              <button class="key-chip" onclick="sendKey('alt_tab')">Alt+Tab</button>
              <button class="key-chip" onclick="sendKey('copy')">Ctrl+C</button>
              <button class="key-chip" onclick="sendKey('paste')">Ctrl+V</button>
            </div>
          </div>
        </div>

        <div class="row">
          <button class="primary" id="scr-toggle-btn" onclick="toggleScreenStream()">Conectar</button>
          <button onclick="toggleScreenFullscreen()">Pantalla completa</button>
        </div>

        <div>
          <div class="sub" style="margin-bottom:5px;">Modo de control</div>
          <div class="seg" id="scr-mode-seg">
            <button class="active" data-mode="touch" onclick="setScreenMode('touch')">Toque directo</button>
            <button data-mode="cursor" onclick="setScreenMode('cursor')">Modo cursor</button>
          </div>
        </div>

        <div>
          <div class="sub" style="margin-bottom:5px;">Calidad de transmisión</div>
          <div class="seg" id="scr-qual-seg">
            <button data-q="fast" onclick="setScreenQuality('fast')">Fluido (720p)</button>
            <button class="active" data-q="balanced" onclick="setScreenQuality('balanced')">Equilibrado</button>
            <button data-q="hd" onclick="setScreenQuality('hd')">Nítido (HD)</button>
          </div>
        </div>
      </div>
    </div>

    <!-- TAB 3: TRACKPAD + TECLADO -->
    <div class="tab-pane hidden" id="tab-mouse" style="display:flex;flex-direction:column;gap:10px;">
      <div class="card" style="padding:13px;">
        <div class="card-head">
          <h2>Trackpad multitáctil</h2>
          <div style="display:flex;gap:6px;">
            <button style="flex:0;min-width:0;padding:5px 10px;font-size:11px;" onclick="toggleKeyboard()">Teclado</button>
            <button style="flex:0;min-width:0;padding:5px 10px;font-size:11px;" onclick="openPresentation()">Presentar</button>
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
          <input type="range" id="sens-range" min="1.0" max="6.0" step="0.2" value="3.2">
          <span class="slider-val" id="sens-label">3.2x</span>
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

    <!-- TAB 4: ARCHIVOS Y CAPTURA -->
    <div class="tab-pane hidden" id="tab-files" style="display:flex;flex-direction:column;gap:12px;">
      <div class="card">
        <div class="card-head"><h2>Enviar archivos al PC</h2><span class="badge">Múltiple</span></div>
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
          <button class="primary" onclick="takeScreenshot(false)">Capturar pantalla</button>
          <a id="shot-dl" class="dl-link hidden" download="maca-captura.jpg" style="padding:11px 14px;">Guardar</a>
        </div>
        <img id="shot-img" class="shot-img" alt="Captura del PC">
      </div>

      <div class="card">
        <div class="card-head"><h2>Compartidos desde tu PC</h2></div>
        <div id="shared-list"></div>
      </div>
    </div>

    <!-- TAB 5: MEDIA Y CONTROL PC -->
    <div class="tab-pane hidden" id="tab-pc" style="display:flex;flex-direction:column;gap:12px;">
      <div class="card">
        <div class="card-head"><h2>Reproducción en vivo</h2><span class="badge" id="media-state">Detenido</span></div>
        <div class="media-stage">
          <div class="media-bg" id="media-bg"></div>
          <div class="media-inner">
            <img id="media-cover" class="media-cover" alt="Carátula">
            <div id="media-fallback" class="media-fallback">♪</div>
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
          <span>Volumen</span>
          <input type="range" id="vol-range" min="0" max="100" step="1" value="50" oninput="onVolInput(this.value)">
          <span class="slider-val" id="vol-label">50%</span>
          <button style="flex:0;min-width:44px;padding:7px;" onclick="mediaCmd('vol-mute')" id="mute-btn">🔇</button>
        </div>
      </div>

      <div class="card">
        <div class="card-head"><h2>Pantalla y sonido</h2></div>
        <div class="slider-row">
          <span>Brillo</span>
          <input type="range" id="bri-range" min="15" max="100" step="1" value="100" oninput="onBriInput(this.value)">
          <span class="slider-val" id="bri-label">100%</span>
        </div>
        <div class="toggle-row">
          <div>
            <div style="font-size:14px;font-weight:700;">Luz nocturna</div>
            <div class="sub">Reduce la luz azul de tu pantalla</div>
          </div>
          <input type="checkbox" id="night-toggle" onchange="toggleNightLight(this.checked)" style="width:22px;height:22px;accent-color:#7aa2f7;">
        </div>
        <button onclick="ringPc()">Hacer sonar el PC (Encontrar equipo)</button>
      </div>

      <div class="card">
        <div class="card-head"><h2>Energía y sesión</h2><span class="badge">Seguro</span></div>
        <div class="power-grid">
          <button onclick="askPower('lock', '¿Bloquear la pantalla de tu PC ahora?')">Bloquear</button>
          <button onclick="askPower('suspend', '¿Suspender tu PC ahora?')">Suspender</button>
          <button class="danger-btn" onclick="askPower('reboot', '¿Reiniciar tu PC? Se cerrarán las apps abiertas.')">Reiniciar</button>
          <button class="danger-btn" onclick="askPower('poweroff', '¿Apagar tu PC por completo?')">Apagar</button>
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
  <button class="tab-btn active" data-tab="home" onclick="switchTab('home', this)">
    <svg viewBox="0 0 24 24"><path d="M3 10.5L12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z"/></svg>
    Inicio
  </button>
  <button class="tab-btn" data-tab="screen" onclick="switchTab('screen', this)">
    <svg viewBox="0 0 24 24"><rect x="2" y="3" width="20" height="14" rx="2"/><path d="M8 21h8M12 17v4"/></svg>
    Pantalla
  </button>
  <button class="tab-btn" data-tab="mouse" onclick="switchTab('mouse', this)">
    <svg viewBox="0 0 24 24"><rect x="4" y="4" width="16" height="16" rx="3"/><path d="M4 15h16M12 15v5"/></svg>
    Trackpad
  </button>
  <button class="tab-btn" data-tab="files" onclick="switchTab('files', this)">
    <svg viewBox="0 0 24 24"><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/></svg>
    Archivos
  </button>
  <button class="tab-btn" data-tab="pc" onclick="switchTab('pc', this)">
    <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.85 1 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>
    Control
  </button>
</nav>
<div class="toast" id="toast"></div>

<script>
const TOKEN_KEY = "maca_connect_token";
let token = localStorage.getItem(TOKEN_KEY) || "";
let ws = null;
let wsReconnectTimer = null;
let lastArtSignature = "";
let pendingPowerAction = null;
let currentTab = "home";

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
  if (currentTab === "screen" && id !== "screen") stopScreenStream();
  currentTab = id;
  document.querySelectorAll(".tab-pane").forEach(p => p.classList.add("hidden"));
  document.getElementById("tab-" + id).classList.remove("hidden");
  document.querySelectorAll(".tab-btn").forEach(b => b.classList.remove("active"));
  if (btn) btn.classList.add("active");
  else {
    const found = document.querySelector(`.tab-btn[data-tab="${id}"]`);
    if (found) found.classList.add("active");
  }
  if (id === "files") refreshFiles();
  if (id === "home" || id === "pc") refreshStats();
  if (id === "pc") refreshMedia();
  if (id === "home") refreshClipHistory();
  if (id === "screen") startScreenStream();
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
    stopScreenStream();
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

function activeInputWs() {
  if (screenWs && screenWs.readyState === WebSocket.OPEN) return screenWs;
  if (ws && ws.readyState === WebSocket.OPEN) return ws;
  return null;
}

function wsSendJson(obj) {
  const s = activeInputWs();
  if (s) { s.send(JSON.stringify(obj)); return true; }
  return false;
}

function wsSendBin5(op, a, b, dropIfBusy) {
  const s = activeInputWs();
  if (!s) return false;
  if (dropIfBusy && s.bufferedAmount > 64) return false;
  const buf = new ArrayBuffer(5);
  const v = new DataView(buf);
  v.setUint8(0, op);
  if (op === 0x06) {
    v.setUint16(1, Math.max(0, Math.min(65535, a)), false);
    v.setUint16(3, Math.max(0, Math.min(65535, b)), false);
  } else {
    v.setInt16(1, Math.max(-32000, Math.min(32000, a)), false);
    v.setInt16(3, Math.max(-32000, Math.min(32000, b)), false);
  }
  s.send(buf);
  return true;
}

function wsSendBinClickAbs(btn, nx, ny) {
  const s = activeInputWs();
  if (!s) return false;
  const buf = new ArrayBuffer(6);
  const v = new DataView(buf);
  v.setUint8(0, 0x07);
  v.setUint8(1, btn);
  v.setUint16(2, Math.max(0, Math.min(65535, nx)), false);
  v.setUint16(4, Math.max(0, Math.min(65535, ny)), false);
  s.send(buf);
  return true;
}

function wsSendBin2(op, code) {
  const s = activeInputWs();
  if (!s) return false;
  s.send(new Uint8Array([op, code]));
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

// --- PANTALLA REMOTA EN VIVO ---
let screenWs = null;
let screenQuality = localStorage.getItem("mc_scr_q") || "balanced";
let screenMode = localStorage.getItem("mc_scr_mode") || "touch"; // touch | cursor
let screenDecoding = false;
let pendingFrameBuf = null;
let fpsCounter = 0;
let fpsLastAt = performance.now();
let screenInfoText = "";
let screenIsFs = false;

function setScreenMode(m) {
  screenMode = m;
  localStorage.setItem("mc_scr_mode", m);
  document.querySelectorAll("#scr-mode-seg button").forEach(b => b.classList.toggle("active", b.dataset.mode === m));
  document.getElementById("hud-mode-btn").textContent = m === "touch" ? "Táctil" : "Cursor";
}
function toggleScreenMode() {
  setScreenMode(screenMode === "touch" ? "cursor" : "touch");
  haptic(10);
  toast(screenMode === "touch" ? "Modo toque directo" : "Modo cursor de precisión");
}
function setScreenQuality(q) {
  screenQuality = q;
  localStorage.setItem("mc_scr_q", q);
  document.querySelectorAll("#scr-qual-seg button").forEach(b => b.classList.toggle("active", b.dataset.q === q));
  if (screenWs) {
    stopScreenStream();
    startScreenStream();
  }
}

function toggleFsKb() {
  const bar = document.getElementById("fs-kb-bar");
  bar.classList.toggle("hidden");
  if (!bar.classList.contains("hidden")) {
    document.getElementById("fs-kb-input").focus();
  }
}

async function sendFsText() {
  const box = document.getElementById("fs-kb-input");
  const text = box.value;
  if (!text) return;
  haptic(8);
  wsSendJson({ type: "text", text });
  box.value = "";
}
document.getElementById("fs-kb-input").addEventListener("keydown", (e) => {
  if (e.key === "Enter") { e.preventDefault(); sendFsText(); }
});

async function toggleScreenFullscreen() {
  const shell = document.getElementById("screen-shell");
  screenIsFs = !screenIsFs;
  shell.classList.toggle("is-fs", screenIsFs);
  document.getElementById("hud-fs-btn").textContent = screenIsFs ? "✕" : "⛶";
  try {
    if (screenIsFs) {
      if (shell.requestFullscreen) await shell.requestFullscreen();
      if (screen.orientation && screen.orientation.lock) {
        await screen.orientation.lock("landscape").catch(() => {});
      }
    } else {
      if (document.fullscreenElement && document.exitFullscreen) await document.exitFullscreen();
      if (screen.orientation && screen.orientation.unlock) screen.orientation.unlock();
    }
  } catch (_) {}
}

document.addEventListener("fullscreenchange", () => {
  if (!document.fullscreenElement && screenIsFs) {
    screenIsFs = false;
    document.getElementById("screen-shell").classList.remove("is-fs");
    document.getElementById("hud-fs-btn").textContent = "⛶";
  }
});

function renderNextScreenFrame() {
  if (screenDecoding || !pendingFrameBuf) return;
  const buf = pendingFrameBuf;
  pendingFrameBuf = null;
  screenDecoding = true;
  const canvas = document.getElementById("remote-canvas");
  const ctx = canvas.getContext("2d");
  const blob = new Blob([buf], { type: "image/jpeg" });

  if (window.createImageBitmap) {
    createImageBitmap(blob).then((bmp) => {
      if (canvas.width !== bmp.width || canvas.height !== bmp.height) {
        canvas.width = bmp.width;
        canvas.height = bmp.height;
      }
      ctx.drawImage(bmp, 0, 0);
      bmp.close();
      fpsCounter++;
      const now = performance.now();
      if (now - fpsLastAt >= 1000) {
        const fps = Math.round((fpsCounter * 1000) / (now - fpsLastAt));
        document.getElementById("scr-fps").textContent = `${fps} FPS${screenInfoText ? " · " + screenInfoText : ""}`;
        fpsCounter = 0;
        fpsLastAt = now;
      }
    }).catch(() => {}).finally(() => {
      screenDecoding = false;
      if (pendingFrameBuf) renderNextScreenFrame();
    });
  } else {
    const url = URL.createObjectURL(blob);
    const img = new Image();
    img.onload = () => {
      if (canvas.width !== img.width || canvas.height !== img.height) {
        canvas.width = img.width;
        canvas.height = img.height;
      }
      ctx.drawImage(img, 0, 0);
      URL.revokeObjectURL(url);
      screenDecoding = false;
      if (pendingFrameBuf) renderNextScreenFrame();
    };
    img.onerror = () => {
      URL.revokeObjectURL(url);
      screenDecoding = false;
    };
    img.src = url;
  }
}

function startScreenStream() {
  if (!token) return;
  if (screenWs && (screenWs.readyState === WebSocket.OPEN || screenWs.readyState === WebSocket.CONNECTING)) return;
  document.getElementById("scr-status").textContent = "Conectando...";
  document.getElementById("scr-toggle-btn").textContent = "Detener";
  const proto = location.protocol === "https:" ? "wss:" : "ws:";
  const url = `${proto}//${location.host}/api/screen/ws?token=${encodeURIComponent(token)}&quality=${encodeURIComponent(screenQuality)}`;
  screenWs = new WebSocket(url);
  screenWs.binaryType = "arraybuffer";
  fpsCounter = 0;
  fpsLastAt = performance.now();

  screenWs.onopen = () => {
    document.getElementById("scr-status").textContent = "En vivo";
    document.getElementById("scr-placeholder").classList.add("hidden");
  };
  screenWs.onmessage = (ev) => {
    if (typeof ev.data === "string") {
      try {
        const msg = JSON.parse(ev.data);
        if (msg.type === "screen_info") {
          screenInfoText = `${msg.width}x${msg.height}`;
        } else if (msg.type === "error") {
          toast(msg.message || "Error en pantalla remota");
          stopScreenStream();
        }
      } catch (_) {}
      return;
    }
    // Sobrescribe con el fotograma más reciente (0 lag acumulado)
    pendingFrameBuf = ev.data;
    renderNextScreenFrame();
  };
  screenWs.onclose = () => {
    screenWs = null;
    document.getElementById("scr-status").textContent = "En pausa";
    document.getElementById("scr-toggle-btn").textContent = "Conectar";
    document.getElementById("scr-fps").textContent = "Detenido";
    document.getElementById("scr-placeholder").classList.remove("hidden");
  };
}

function stopScreenStream() {
  if (screenWs) {
    try { screenWs.close(); } catch (_) {}
    screenWs = null;
  }
  pendingFrameBuf = null;
}

function toggleScreenStream() {
  if (screenWs) stopScreenStream();
  else startScreenStream();
}

// Control táctil exacto sobre la pantalla remota
(function initRemoteScreenTouch() {
  const canvas = document.getElementById("remote-canvas");
  const shell = document.getElementById("screen-shell");

  function spawnRing(clientX, clientY) {
    const r = shell.getBoundingClientRect();
    const dot = document.createElement("div");
    dot.className = "touch-ring";
    dot.style.left = (clientX - r.left) + "px";
    dot.style.top = (clientY - r.top) + "px";
    shell.appendChild(dot);
    requestAnimationFrame(() => { dot.style.transform = "scale(1.5)"; dot.style.opacity = "0"; });
    setTimeout(() => dot.remove(), 250);
  }

  function clientToNorm(clientX, clientY) {
    const rect = canvas.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return { nx: 0, ny: 0 };
    const nx = Math.round(Math.max(0, Math.min(1, (clientX - rect.left) / rect.width)) * 65535);
    const ny = Math.round(Math.max(0, Math.min(1, (clientY - rect.top) / rect.height)) * 65535);
    return { nx, ny };
  }

  let mode = "idle"; // idle | one | two | drag
  let maxT = 0, startAt = 0, startX = 0, startY = 0, lastX = 0, lastY = 0, moved = 0;
  let longTimer = null, longFired = false;
  let twoY = 0, scrollAcc = 0;

  canvas.addEventListener("touchstart", (e) => {
    e.preventDefault();
    clearTimeout(longTimer);
    longFired = false;
    const n = e.touches.length;
    maxT = Math.max(maxT, n);

    if (n === 1 && mode === "idle") {
      const t = e.touches[0];
      startX = lastX = t.clientX;
      startY = lastY = t.clientY;
      moved = 0;
      startAt = performance.now();
      mode = "one";
      if (screenMode === "touch") {
        const { nx, ny } = clientToNorm(t.clientX, t.clientY);
        wsSendBin5(0x06, nx, ny, false);
        longTimer = setTimeout(() => {
          if (mode === "one" && moved < 10) {
            longFired = true;
            haptic(20);
            wsSendBinClickAbs(3, nx, ny);
            spawnRing(startX, startY);
          }
        }, 430);
      }
    } else if (n === 2) {
      if (mode === "drag") wsSendBin2(0x05, 1);
      mode = "two";
      twoY = (e.touches[0].clientY + e.touches[1].clientY) * 0.5;
      scrollAcc = 0;
    }
  }, { passive: false });

  canvas.addEventListener("touchmove", (e) => {
    e.preventDefault();
    if ((mode === "one" || mode === "drag") && e.touches.length === 1 && maxT === 1) {
      const t = e.touches[0];
      const dx = t.clientX - lastX;
      const dy = t.clientY - lastY;
      lastX = t.clientX; lastY = t.clientY;
      moved += Math.hypot(dx, dy);
      if (moved > 8) clearTimeout(longTimer);

      if (screenMode === "touch") {
        const { nx, ny } = clientToNorm(t.clientX, t.clientY);
        if (mode === "one" && moved > 10 && !longFired) {
          mode = "drag";
          wsSendBin2(0x04, 1);
        }
        wsSendBin5(0x06, nx, ny, true);
      } else {
        wsSendBin5(0x01, Math.round(dx * 2.8), Math.round(dy * 2.8), true);
      }
    } else if (mode === "two" && e.touches.length === 2) {
      const midY = (e.touches[0].clientY + e.touches[1].clientY) * 0.5;
      scrollAcc += -(midY - twoY);
      twoY = midY;
      const sy = Math.trunc(scrollAcc / 14);
      if (sy !== 0) {
        scrollAcc -= sy * 14;
        wsSendBin5(0x02, 0, sy, true);
      }
    }
  }, { passive: false });

  function endScreenTouch(e) {
    e.preventDefault();
    clearTimeout(longTimer);
    if (e.touches.length > 0) return;

    if (mode === "drag") {
      wsSendBin2(0x05, 1);
    } else if (maxT === 2 && Math.abs(scrollAcc) < 8 && (performance.now() - startAt) < 280) {
      wsSendBin2(0x03, 3);
      haptic(14);
    } else if (maxT === 1 && !longFired && moved < 11 && (performance.now() - startAt) < 280) {
      haptic(10);
      spawnRing(startX, startY);
      if (screenMode === "touch") {
        const { nx, ny } = clientToNorm(startX, startY);
        wsSendBinClickAbs(1, nx, ny);
      } else {
        wsSendBin2(0x03, 1);
      }
    }
    mode = "idle";
    maxT = 0;
  }

  canvas.addEventListener("touchend", endScreenTouch, { passive: false });
  canvas.addEventListener("touchcancel", endScreenTouch, { passive: false });
})();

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
    d.textContent = (it.source === "pc" ? "PC · " : "Móvil · ") + it.text;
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
  if (e.key === "Enter") { e.preventDefault(); sendTypedText(); }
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

let presSecs = 0, presIv = null;
function fmtTimer(s) {
  return `${String(Math.floor(s / 60)).padStart(2, "0")}:${String(s % 60).padStart(2, "0")}`;
}
function openPresentation() { document.getElementById("pres-modal").classList.remove("hidden"); }
function closePresentation() { document.getElementById("pres-modal").classList.add("hidden"); }
function togglePresTimer() {
  const btn = document.getElementById("pres-tbtn");
  if (presIv) { clearInterval(presIv); presIv = null; btn.textContent = "Reanudar"; }
  else {
    presIv = setInterval(() => { presSecs++; document.getElementById("pres-timer").textContent = fmtTimer(presSecs); }, 1000);
    btn.textContent = "Pausar";
  }
}
function resetPresTimer() { presSecs = 0; document.getElementById("pres-timer").textContent = "00:00"; }
function presKey(k) { haptic(16); sendKey(k); }
function padClick(code) { haptic(10); wsSendBin2(0x03, code); }

// Trackpad recalibrado para pantallas Full HD (ágil, sin lag en cola y con inercia)
(function initTouchpad() {
  const pad = document.getElementById("touchpad");
  const badge = document.getElementById("pad-badge");
  const sensRange = document.getElementById("sens-range");
  const sensLabel = document.getElementById("sens-label");
  const natCheck = document.getElementById("nat-scroll");

  let sens = parseFloat(localStorage.getItem("mc_sens_v5") || "3.2");
  let naturalScroll = localStorage.getItem("mc_nat") !== "0";
  sensRange.value = sens;
  sensLabel.textContent = sens.toFixed(1) + "x";
  natCheck.checked = naturalScroll;

  sensRange.addEventListener("input", () => {
    sens = parseFloat(sensRange.value);
    sensLabel.textContent = sens.toFixed(1) + "x";
    localStorage.setItem("mc_sens_v5", String(sens));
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
    dot.className = "touch-ring";
    dot.style.left = (clientX - r.left) + "px";
    dot.style.top = (clientY - r.top) + "px";
    pad.appendChild(dot);
    requestAnimationFrame(() => { dot.style.transform = "scale(1.65)"; dot.style.opacity = "0"; });
    setTimeout(() => dot.remove(), 250);
  }

  let mode = "idle";
  let maxTouches = 0;
  let lastX = 0, lastY = 0, totalMove = 0, startAt = 0, lastTapAt = 0;
  let smoothDx = 0, smoothDy = 0, accX = 0, accY = 0, rafId = 0;
  let twoX = 0, twoY = 0, twoMove = 0, twoStartAt = 0;
  let scrollAccX = 0, scrollAccY = 0, scrollVelX = 0, scrollVelY = 0, inertiaId = 0;
  let threeStartX = 0, threeStartY = 0, threeFired = false;
  let tapClientX = 0, tapClientY = 0;

  function stopInertia() {
    if (inertiaId) { cancelAnimationFrame(inertiaId); inertiaId = 0; }
    scrollVelX = 0; scrollVelY = 0;
  }

  function startInertia() {
    const STEP = 13;
    function step() {
      scrollVelX *= 0.90;
      scrollVelY *= 0.90;
      if (Math.abs(scrollVelX) < 0.7 && Math.abs(scrollVelY) < 0.7) { inertiaId = 0; return; }
      scrollAccX += scrollVelX;
      scrollAccY += scrollVelY;
      const sx = Math.trunc(scrollAccX / STEP);
      const sy = Math.trunc(scrollAccY / STEP);
      if (sx !== 0 || sy !== 0) {
        scrollAccX -= sx * STEP;
        scrollAccY -= sy * STEP;
        wsSendBin5(0x02, sx, sy, true);
      }
      inertiaId = requestAnimationFrame(step);
    }
    inertiaId = requestAnimationFrame(step);
  }

  function flushMove() {
    rafId = 0;
    const dx = Math.trunc(accX);
    const dy = Math.trunc(accY);
    if (dx !== 0 || dy !== 0) {
      if (wsSendBin5(0x01, dx, dy, true)) {
        accX -= dx;
        accY -= dy;
      }
    }
  }

  function centroid(touches, count) {
    let x = 0, y = 0;
    for (let i = 0; i < count; i++) { x += touches[i].clientX; y += touches[i].clientY; }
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

      smoothDx = smoothDx * 0.12 + rdx * 0.88;
      smoothDy = smoothDy * 0.12 + rdy * 0.88;
      const speed = Math.hypot(smoothDx, smoothDy);
      totalMove += Math.hypot(rdx, rdy);

      // Curva ágil: precisa en movimientos lentos y cruza 1920px de una pasada rápida
      const gain = sens * (0.95 + Math.pow(Math.min(speed, 28) / 10, 1.25) * 0.95);
      accX += smoothDx * gain;
      accY += smoothDy * gain;
      if (!rafId) rafId = requestAnimationFrame(flushMove);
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

      const STEP = 13;
      const sx = Math.trunc(scrollAccX / STEP);
      const sy = Math.trunc(scrollAccY / STEP);
      if (sx !== 0 || sy !== 0) {
        scrollAccX -= sx * STEP;
        scrollAccY -= sy * STEP;
        wsSendBin5(0x02, sx, sy, true);
        showBadge("Scroll", false);
      }
    } else if (mode === "three" && e.touches.length >= 3 && !threeFired) {
      const m = centroid(e.touches, 3);
      const dx = m.x - threeStartX;
      const dy = m.y - threeStartY;
      if (Math.hypot(dx, dy) > 44) {
        threeFired = true;
        let g = "", label = "";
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

    if (rafId) { cancelAnimationFrame(rafId); flushMove(); }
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
      } else if (Math.abs(scrollVelY) > 2.0 || Math.abs(scrollVelX) > 2.0) {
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

document.addEventListener("visibilitychange", () => {
  if (document.hidden && currentTab === "screen") stopScreenStream();
  else if (!document.hidden && currentTab === "screen" && token) startScreenStream();
});

(async function init() {
  setScreenMode(screenMode);
  document.querySelectorAll("#scr-qual-seg button").forEach(b => b.classList.toggle("active", b.dataset.q === screenQuality));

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
    if (currentTab === "home" || currentTab === "pc") refreshStats();
    if (currentTab === "pc") refreshMedia();
  }, 4000);
})();
</script>
</body>
</html>
"##;

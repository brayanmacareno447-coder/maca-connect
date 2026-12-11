pub const PWA_MANIFEST: &str = r##"{
  "name": "Maca Connect",
  "short_name": "Maca Connect",
  "start_url": "/",
  "display": "standalone",
  "background_color": "#090d1a",
  "theme_color": "#090d1a",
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
  <rect width="128" height="128" rx="28" fill="#090d1a"/>
  <rect x="6" y="6" width="116" height="116" rx="24" fill="none" stroke="url(#g)" stroke-width="4" opacity="0.55"/>
  <path d="M28 92V36h14l22 30 22-30h14v56H86V58L64 87 42 58v34H28z" fill="url(#g)"/>
</svg>"##;

pub const MOBILE_HTML: &str = r##"<!DOCTYPE html>
<html lang="es">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no, viewport-fit=cover">
<meta name="theme-color" content="#090d1a">
<meta name="apple-mobile-web-app-capable" content="yes">
<link rel="manifest" href="/manifest.webmanifest">
<link rel="icon" href="/icon.svg" type="image/svg+xml">
<title>Maca Connect</title>
<style>
  :root {
    --bg: #090d1a;
    --surface: rgba(18, 25, 45, 0.82);
    --surface-2: rgba(27, 37, 66, 0.65);
    --border: rgba(125, 207, 255, 0.14);
    --text: #eef3ff;
    --muted: #8f9dc4;
    --accent: #7aa2f7;
    --accent2: #bb9af7;
    --cyan: #7dcfff;
    --ok: #9ece6a;
    --warn: #e0af68;
  }
  * { box-sizing: border-box; -webkit-tap-highlight-color: transparent; }
  html, body { height: 100%; }
  body {
    margin: 0;
    font-family: -apple-system, BlinkMacSystemFont, "Inter", "Segoe UI", Roboto, sans-serif;
    background:
      radial-gradient(600px circle at 90% -10%, rgba(122, 162, 247, 0.22), transparent 60%),
      radial-gradient(500px circle at -10% 35%, rgba(187, 154, 247, 0.16), transparent 60%),
      var(--bg);
    color: var(--text);
    padding: 12px 14px 92px 14px;
    overscroll-behavior: none;
  }
  .wrap { max-width: 520px; margin: 0 auto; display: flex; flex-direction: column; gap: 12px; }
  .header {
    display: flex; align-items: center; justify-content: space-between;
    padding: 12px 14px; background: var(--surface); border: 1px solid var(--border);
    border-radius: 18px; backdrop-filter: blur(18px);
    box-shadow: 0 10px 30px rgba(0, 0, 0, 0.28);
  }
  .brand-row { display: flex; align-items: center; gap: 11px; }
  .brand-row img { width: 34px; height: 34px; border-radius: 10px; }
  .brand { font-weight: 700; font-size: 16px; letter-spacing: 0.1px; }
  .sub { font-size: 12px; color: var(--muted); margin-top: 2px; }
  .pill {
    font-size: 12px; font-weight: 600; padding: 5px 11px; border-radius: 999px;
    background: rgba(158, 206, 106, 0.14); color: var(--ok); border: 1px solid rgba(158, 206, 106, 0.32);
    display: flex; align-items: center; gap: 6px;
  }
  .pill.off { background: rgba(224, 175, 104, 0.14); color: var(--warn); border-color: rgba(224, 175, 104, 0.32); }
  .dot { width: 7px; height: 7px; border-radius: 50%; background: currentColor; box-shadow: 0 0 8px currentColor; }

  .card {
    background: var(--surface); border: 1px solid var(--border); border-radius: 20px;
    padding: 16px; display: flex; flex-direction: column; gap: 12px;
    backdrop-filter: blur(16px); box-shadow: 0 10px 28px rgba(0, 0, 0, 0.22);
  }
  .card-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .card h2 { margin: 0; font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 1px; color: var(--muted); }
  .badge {
    font-size: 11px; font-weight: 600; padding: 3px 9px; border-radius: 999px;
    background: rgba(125, 207, 255, 0.12); color: var(--cyan); border: 1px solid rgba(125, 207, 255, 0.22);
  }

  .quick-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px; }
  .qbtn {
    padding: 12px 6px; border-radius: 15px; border: 1px solid rgba(255,255,255,0.08);
    background: var(--surface-2); color: var(--text); display: flex; flex-direction: column;
    align-items: center; gap: 5px; font-size: 11px; font-weight: 600; cursor: pointer;
    min-width: 0;
  }
  .qbtn .qi { font-size: 18px; line-height: 1; }
  .qbtn:active { transform: scale(0.95); background: rgba(122, 162, 247, 0.2); }

  textarea, input[type="text"] {
    width: 100%; background: rgba(8, 12, 24, 0.85); color: var(--text);
    border: 1px solid rgba(255,255,255,0.10); border-radius: 14px; padding: 12px 13px;
    font-size: 15px; outline: none; font-family: inherit;
  }
  textarea:focus, input[type="text"]:focus { border-color: rgba(125, 207, 255, 0.55); }
  textarea { min-height: 90px; resize: vertical; }

  .row { display: flex; gap: 8px; flex-wrap: wrap; align-items: center; }
  button, .file-label {
    flex: 1; min-width: 96px; padding: 12px 14px; border-radius: 14px;
    border: 1px solid rgba(255,255,255,0.10); background: rgba(255,255,255,0.06);
    color: var(--text); font-weight: 600; font-size: 14px; cursor: pointer;
    text-align: center; transition: transform 0.08s ease, background 0.12s ease;
  }
  button:active, .file-label:active { transform: scale(0.97); }
  .primary {
    background: linear-gradient(135deg, var(--cyan), var(--accent) 48%, var(--accent2));
    color: #080d1b; border: none; font-weight: 700;
    box-shadow: 0 6px 18px rgba(122, 162, 247, 0.25);
  }

  .progress-wrap { width: 100%; height: 8px; border-radius: 999px; background: rgba(255,255,255,0.08); overflow: hidden; display: none; }
  .progress-fill { height: 100%; width: 0%; background: linear-gradient(90deg, var(--cyan), var(--accent2)); transition: width 0.08s linear; }

  .media-hero {
    padding: 18px 16px; border-radius: 16px;
    background: linear-gradient(135deg, rgba(122, 162, 247, 0.16), rgba(187, 154, 247, 0.12));
    border: 1px solid rgba(125, 207, 255, 0.16);
  }
  .track { font-size: 17px; font-weight: 700; line-height: 1.3; }
  .artist { font-size: 13px; color: var(--muted); margin-top: 4px; }
  .media-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 9px; }

  .file-item {
    display: flex; align-items: center; justify-content: space-between; gap: 10px;
    padding: 11px 13px; border-radius: 14px; background: rgba(255,255,255,0.04);
    border: 1px solid rgba(255,255,255,0.07);
  }
  .file-name { font-size: 13px; font-weight: 600; word-break: break-all; }
  .file-meta { font-size: 11px; color: var(--muted); margin-top: 2px; }
  .dl-link {
    text-decoration: none; padding: 8px 13px; border-radius: 11px; font-size: 12px; font-weight: 700;
    background: rgba(122, 162, 247, 0.22); color: #bcd4ff; white-space: nowrap;
  }

  /* Trackpad profesional */
  .touchpad {
    position: relative; width: 100%; height: 48vh; min-height: 290px; max-height: 440px;
    border-radius: 20px; overflow: hidden;
    background:
      radial-gradient(260px circle at 50% 45%, rgba(122, 162, 247, 0.14), transparent 70%),
      linear-gradient(180deg, rgba(11, 16, 32, 0.96), rgba(15, 22, 42, 0.96));
    border: 1.5px solid rgba(125, 207, 255, 0.24);
    box-shadow: inset 0 0 36px rgba(0, 0, 0, 0.45);
    user-select: none; touch-action: none;
    display: flex; flex-direction: column; align-items: center; justify-content: center;
  }
  .pad-hints {
    pointer-events: none; text-align: center; color: rgba(143, 157, 196, 0.52);
    font-size: 12px; line-height: 1.7; padding: 0 18px;
  }
  .pad-badge {
    position: absolute; top: 12px; right: 12px; pointer-events: none;
    font-size: 11px; font-weight: 700; padding: 4px 10px; border-radius: 999px;
    background: rgba(122, 162, 247, 0.22); color: var(--cyan);
    opacity: 0; transition: opacity 0.18s ease;
  }
  .pad-badge.show { opacity: 1; }
  .pad-ripple {
    position: absolute; width: 42px; height: 42px; margin: -21px 0 0 -21px;
    border-radius: 50%; pointer-events: none;
    border: 2px solid var(--cyan); background: rgba(125, 207, 255, 0.22);
    transform: scale(0.3); opacity: 0.9; transition: transform 0.25s ease-out, opacity 0.25s ease-out;
  }
  .pad-clicks { display: grid; grid-template-columns: 1fr 1fr; gap: 9px; }
  .pad-btn { padding: 14px 10px; border-radius: 14px; font-size: 13px; background: var(--surface-2); }
  .pad-settings {
    display: flex; align-items: center; justify-content: space-between; gap: 12px;
    font-size: 12px; color: var(--muted); padding-top: 2px;
  }
  .pad-settings input[type="range"] { flex: 1; accent-color: var(--accent); }
  .chk { display: flex; align-items: center; gap: 6px; white-space: nowrap; color: var(--text); font-size: 12px; }

  .tabbar {
    position: fixed; left: 12px; right: 12px; bottom: 12px; max-width: 520px; margin: 0 auto;
    background: rgba(13, 19, 36, 0.92); backdrop-filter: blur(20px);
    border: 1px solid var(--border); border-radius: 20px;
    display: flex; justify-content: space-around; padding: 6px; z-index: 40;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.45);
  }
  .tab-btn {
    flex: 1; background: none; border: none; color: var(--muted); font-size: 11px;
    display: flex; flex-direction: column; align-items: center; gap: 3px; padding: 7px 4px;
    min-width: 0; font-weight: 600; border-radius: 14px;
  }
  .tab-btn .ico { font-size: 18px; line-height: 1; }
  .tab-btn.active { color: #dce8ff; background: rgba(122, 162, 247, 0.18); }

  .toast {
    position: fixed; bottom: 86px; left: 50%; transform: translateX(-50%);
    background: rgba(20, 28, 54, 0.96); border: 1px solid rgba(125, 207, 255, 0.45); color: var(--text);
    padding: 9px 16px; border-radius: 999px; font-size: 13px; display: none; z-index: 60;
    white-space: nowrap; box-shadow: 0 8px 24px rgba(0, 0, 0, 0.4);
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
    <!-- TAB: INICIO -->
    <div class="tab-pane" id="tab-home" style="display:flex;flex-direction:column;gap:12px;">
      <div class="card">
        <div class="card-head"><h2>Acciones rápidas</h2><span class="badge">Instantáneo</span></div>
        <div class="quick-grid">
          <button class="qbtn" onclick="mediaCmd('play-pause')"><span class="qi">⏯</span>Play</button>
          <button class="qbtn" onclick="mediaCmd('vol-down')"><span class="qi">🔉</span>Vol -</button>
          <button class="qbtn" onclick="mediaCmd('vol-up')"><span class="qi">🔊</span>Vol +</button>
          <button class="qbtn" onclick="mediaCmd('vol-mute')"><span class="qi">🔇</span>Mute</button>
        </div>
      </div>
      <div class="card">
        <div class="card-head"><h2>Portapapeles</h2></div>
        <textarea id="clip-box" placeholder="Escribe o pega texto para enviarlo al portapapeles de tu PC..."></textarea>
        <div class="row">
          <button class="primary" onclick="sendClipboard()">Enviar al PC</button>
          <button onclick="pullClipboard()">Traer del PC</button>
        </div>
      </div>
      <div class="card">
        <div class="card-head"><h2>Aviso al escritorio</h2></div>
        <input type="text" id="notif-text" placeholder="Mensaje o enlace rápido para mostrar en pantalla...">
        <button onclick="sendNotify()">Enviar notificación</button>
      </div>
    </div>

    <!-- TAB: ARCHIVOS -->
    <div class="tab-pane hidden" id="tab-files" style="display:flex;flex-direction:column;gap:12px;">
      <div class="card">
        <div class="card-head"><h2>Enviar al PC</h2><span class="badge">SHA-256</span></div>
        <label class="file-label primary">
          Elegir foto, video o documento
          <input type="file" id="file-input" onchange="uploadFile(this)">
        </label>
        <div class="progress-wrap" id="prog-wrap"><div class="progress-fill" id="prog-fill"></div></div>
        <div class="sub" id="upload-status">Se guardan en Descargas/MacaConnect.</div>
      </div>
      <div class="card">
        <div class="card-head"><h2>Compartidos desde tu PC</h2></div>
        <div id="shared-list"></div>
      </div>
    </div>

    <!-- TAB: MEDIA -->
    <div class="tab-pane hidden" id="tab-media" style="display:flex;flex-direction:column;gap:12px;">
      <div class="card">
        <div class="card-head"><h2>Reproducción en vivo</h2></div>
        <div class="media-hero">
          <div class="track" id="media-title">Sin reproducción activa</div>
          <div class="artist" id="media-artist">—</div>
        </div>
        <div class="media-grid">
          <button onclick="mediaCmd('previous')">⏮ Ant.</button>
          <button class="primary" onclick="mediaCmd('play-pause')">⏯ Play</button>
          <button onclick="mediaCmd('next')">Sig. ⏭</button>
          <button onclick="mediaCmd('vol-down')">🔉 Vol -</button>
          <button onclick="mediaCmd('vol-mute')">🔇 Mute</button>
          <button onclick="mediaCmd('vol-up')">🔊 Vol +</button>
        </div>
      </div>
    </div>

    <!-- TAB: TRACKPAD MULTITÁCTIL -->
    <div class="tab-pane hidden" id="tab-mouse" style="display:flex;flex-direction:column;gap:10px;">
      <div class="card" style="padding:13px;">
        <div class="card-head">
          <h2>Trackpad multitáctil</h2>
          <span class="badge" id="sens-label">1.6x</span>
        </div>
        <div class="touchpad" id="touchpad">
          <div class="pad-badge" id="pad-badge">Listo</div>
          <div class="pad-hints">
            <b>1 dedo</b> mover · <b>1 toque</b> clic izquierdo<br>
            <b>Doble toque + arrastrar</b> mover ventanas<br>
            <b>2 dedos toque</b> clic derecho · <b>2 dedos deslizar</b> scroll
          </div>
        </div>
        <div class="pad-clicks">
          <button class="pad-btn" onclick="mouseClick('left')">Clic izquierdo</button>
          <button class="pad-btn" onclick="mouseClick('right')">Clic derecho</button>
        </div>
        <div class="pad-settings">
          <span>Velocidad</span>
          <input type="range" id="sens-range" min="0.8" max="3.0" step="0.1" value="1.6">
          <label class="chk"><input type="checkbox" id="nat-scroll" checked> Natural</label>
        </div>
      </div>
    </div>
  </div>
</div>

<nav class="tabbar hidden" id="tabbar">
  <button class="tab-btn active" data-tab="home" onclick="switchTab('home', this)"><span class="ico">⚡</span>Inicio</button>
  <button class="tab-btn" data-tab="files" onclick="switchTab('files', this)"><span class="ico">📁</span>Archivos</button>
  <button class="tab-btn" data-tab="media" onclick="switchTab('media', this)"><span class="ico">🎵</span>Media</button>
  <button class="tab-btn" data-tab="mouse" onclick="switchTab('mouse', this)"><span class="ico">🖱️</span>Trackpad</button>
</nav>
<div class="toast" id="toast"></div>

<script>
const TOKEN_KEY = "maca_connect_token";
let token = localStorage.getItem(TOKEN_KEY) || "";
let ws = null;
let wsReconnectTimer = null;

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
  if (id === "files") refreshFiles();
  if (id === "media") refreshMedia();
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
  ws.onopen = () => setConnPill(true, "En vivo");
  ws.onmessage = (ev) => {
    try {
      const msg = JSON.parse(ev.data);
      if (msg.type === "files_updated") refreshFiles();
      else if (msg.type === "media_updated") {
        document.getElementById("media-title").textContent = msg.title || "Sin reproducción activa";
        document.getElementById("media-artist").textContent = (msg.artist ? msg.artist + " · " : "") + (msg.status || "Detenido");
      } else if (msg.type === "device_revoked") {
        api("/api/status").catch(() => {});
      }
    } catch (_) {}
  };
  ws.onclose = () => {
    setConnPill(false, "Reconectando");
    clearTimeout(wsReconnectTimer);
    if (token) wsReconnectTimer = setTimeout(connectWs, 2000);
  };
}

function wsSend(obj) {
  if (ws && ws.readyState === WebSocket.OPEN) {
    ws.send(JSON.stringify(obj));
    return true;
  }
  return false;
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
    await Promise.all([refreshFiles(), refreshMedia()]);
  } catch (_) {}
}

async function sendClipboard() {
  const text = document.getElementById("clip-box").value;
  const res = await api("/api/clipboard", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ text })
  });
  if (res.ok) toast("Copiado al portapapeles del PC");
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
}

function uploadFile(input) {
  if (!input.files || !input.files.length) return;
  const file = input.files[0];
  const st = document.getElementById("upload-status");
  const wrap = document.getElementById("prog-wrap");
  const fill = document.getElementById("prog-fill");
  wrap.style.display = "block";
  fill.style.width = "0%";
  st.textContent = "Enviando " + file.name + " (0%)...";

  const fd = new FormData();
  fd.append("file", file, file.name);
  const xhr = new XMLHttpRequest();
  xhr.open("POST", "/api/files/upload");
  if (token) xhr.setRequestHeader("Authorization", "Bearer " + token);
  xhr.upload.onprogress = (e) => {
    if (e.lengthComputable) {
      const pct = Math.round((e.loaded / e.total) * 100);
      fill.style.width = pct + "%";
      st.textContent = `Enviando ${file.name} (${pct}%)...`;
    }
  };
  xhr.onload = () => {
    input.value = "";
    if (xhr.status >= 200 && xhr.status < 300) {
      const data = JSON.parse(xhr.responseText);
      fill.style.width = "100%";
      st.textContent = `Guardado: ${data.saved_as} (${Math.max(1, Math.round(data.size_bytes / 1024))} KB)`;
      toast("Archivo recibido en tu PC");
    } else {
      st.textContent = "Error al enviar (" + xhr.status + ")";
    }
    setTimeout(() => { wrap.style.display = "none"; }, 1800);
  };
  xhr.onerror = () => {
    input.value = "";
    wrap.style.display = "none";
    st.textContent = "Error de red al subir el archivo.";
  };
  xhr.send(fd);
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
      `<a class="dl-link" href="/api/files/download/${encodeURIComponent(f.name)}?token=${encodeURIComponent(token)}" download>Descargar</a>`;
    div.querySelector(".file-name").textContent = f.name;
    list.appendChild(div);
  }
}

async function refreshMedia() {
  const res = await api("/api/media");
  if (!res.ok) return;
  const m = await res.json();
  document.getElementById("media-title").textContent = m.title || "Sin reproducción activa";
  document.getElementById("media-artist").textContent = (m.artist ? m.artist + " · " : "") + (m.status || "Detenido");
}

async function mediaCmd(action) {
  if (!wsSend({ type: "media", action })) {
    await api("/api/media", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ action })
    });
  }
  setTimeout(refreshMedia, 300);
}

function mouseClick(button) {
  wsSend({ type: "click", button });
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

// Trackpad multitáctil nativo: 1 dedo + aceleración, doble toque arrastrar, 2 dedos clic derecho y scroll
(function initTouchpad() {
  const pad = document.getElementById("touchpad");
  const badge = document.getElementById("pad-badge");
  const sensRange = document.getElementById("sens-range");
  const sensLabel = document.getElementById("sens-label");
  const natCheck = document.getElementById("nat-scroll");

  let sens = parseFloat(localStorage.getItem("mc_sens") || "1.6");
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
      dot.style.transform = "scale(1.6)";
      dot.style.opacity = "0";
    });
    setTimeout(() => dot.remove(), 260);
  }

  let mode = "idle"; // idle | one | two | drag
  let maxTouches = 0;
  let lastX = 0, lastY = 0, totalMove = 0, startAt = 0, lastTapAt = 0;
  let twoX = 0, twoY = 0, twoMove = 0, twoStartAt = 0;
  let accX = 0, accY = 0, rafId = 0;
  let scrollAccX = 0, scrollAccY = 0;
  let lastTapClientX = 0, lastTapClientY = 0;

  function flushMove() {
    rafId = 0;
    const dx = Math.trunc(accX);
    const dy = Math.trunc(accY);
    if (dx !== 0 || dy !== 0) {
      wsSend({ type: "move", dx, dy });
      accX -= dx;
      accY -= dy;
    }
  }

  function scheduleMove() {
    if (!rafId) rafId = requestAnimationFrame(flushMove);
  }

  function midPoint(touches) {
    return {
      x: (touches[0].clientX + touches[1].clientX) * 0.5,
      y: (touches[0].clientY + touches[1].clientY) * 0.5
    };
  }

  pad.addEventListener("touchstart", (e) => {
    e.preventDefault();
    const n = e.touches.length;
    maxTouches = Math.max(maxTouches, n);
    const now = performance.now();

    if (n === 1 && mode === "idle") {
      const t = e.touches[0];
      lastX = t.clientX; lastY = t.clientY;
      lastTapClientX = t.clientX; lastTapClientY = t.clientY;
      totalMove = 0; startAt = now; accX = 0; accY = 0;
      if (now - lastTapAt < 240) {
        mode = "drag";
        wsSend({ type: "button_down", button: "left" });
        showBadge("Arrastrando...", true);
      } else {
        mode = "one";
      }
    } else if (n === 2) {
      if (mode === "drag") {
        wsSend({ type: "button_up", button: "left" });
      }
      mode = "two";
      const m = midPoint(e.touches);
      twoX = m.x; twoY = m.y;
      twoMove = 0; twoStartAt = now;
      scrollAccX = 0; scrollAccY = 0;
    }
  }, { passive: false });

  pad.addEventListener("touchmove", (e) => {
    e.preventDefault();
    if ((mode === "one" || mode === "drag") && e.touches.length === 1 && maxTouches === 1) {
      const t = e.touches[0];
      const rdx = t.clientX - lastX;
      const rdy = t.clientY - lastY;
      lastX = t.clientX; lastY = t.clientY;
      const speed = Math.hypot(rdx, rdy);
      totalMove += speed;
      // Curva de aceleración tipo trackpad real
      const gain = sens * (0.72 + Math.min(2.3, speed * 0.085));
      accX += rdx * gain;
      accY += rdy * gain;
      scheduleMove();
    } else if (mode === "two" && e.touches.length === 2) {
      const m = midPoint(e.touches);
      const dx = m.x - twoX;
      const dy = m.y - twoY;
      twoX = m.x; twoY = m.y;
      twoMove += Math.hypot(dx, dy);

      const dir = naturalScroll ? -1 : 1;
      scrollAccX += dx * dir;
      scrollAccY += dy * dir;

      const STEP = 14;
      const sx = Math.trunc(scrollAccX / STEP);
      const sy = Math.trunc(scrollAccY / STEP);
      if (sx !== 0 || sy !== 0) {
        scrollAccX -= sx * STEP;
        scrollAccY -= sy * STEP;
        wsSend({ type: "scroll", dx: sx, dy: sy });
        showBadge("Scroll", false);
      }
    }
  }, { passive: false });

  function finishTouch(e) {
    e.preventDefault();
    if (e.touches.length > 0) return;

    if (rafId) {
      cancelAnimationFrame(rafId);
      flushMove();
    }
    const now = performance.now();
    if (mode === "drag") {
      wsSend({ type: "button_up", button: "left" });
      showBadge("Soltado", false);
    } else if (maxTouches === 2 && twoMove < 18 && (now - twoStartAt) < 280) {
      wsSend({ type: "click", button: "right" });
      spawnRipple(twoX, twoY);
      showBadge("Clic derecho", false);
    } else if (maxTouches === 1 && totalMove < 10 && (now - startAt) < 230) {
      wsSend({ type: "click", button: "left" });
      spawnRipple(lastTapClientX, lastTapClientY);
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
})();
</script>
</body>
</html>
"##;

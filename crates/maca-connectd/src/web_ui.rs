pub const PWA_MANIFEST: &str = r##"{
  "name": "Maca Connect",
  "short_name": "Maca Connect",
  "start_url": "/",
  "display": "standalone",
  "background_color": "#0b1020",
  "theme_color": "#0b1020",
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
  <rect width="128" height="128" rx="28" fill="#0b1020"/>
  <rect x="6" y="6" width="116" height="116" rx="24" fill="none" stroke="url(#g)" stroke-width="4" opacity="0.55"/>
  <path d="M28 92V36h14l22 30 22-30h14v56H86V58L64 87 42 58v34H28z" fill="url(#g)"/>
</svg>"##;

pub const MOBILE_HTML: &str = r##"<!DOCTYPE html>
<html lang="es">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no">
<meta name="theme-color" content="#0b1020">
<meta name="apple-mobile-web-app-capable" content="yes">
<link rel="manifest" href="/manifest.webmanifest">
<link rel="icon" href="/icon.svg" type="image/svg+xml">
<title>Maca Connect</title>
<style>
  :root {
    --bg: #0b1020;
    --card: rgba(20, 27, 48, 0.90);
    --border: rgba(125, 207, 255, 0.16);
    --text: #e6edff;
    --muted: #9aa5ce;
    --accent: #7aa2f7;
    --accent2: #bb9af7;
    --ok: #9ece6a;
    --warn: #e0af68;
  }
  * { box-sizing: border-box; -webkit-tap-highlight-color: transparent; }
  body {
    margin: 0;
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    background: radial-gradient(circle at top right, #1b254b, var(--bg) 55%);
    color: var(--text);
    min-height: 100vh;
    padding: 14px 14px 86px 14px;
  }
  .wrap { max-width: 520px; margin: 0 auto; display: flex; flex-direction: column; gap: 12px; }
  .header {
    display: flex; align-items: center; justify-content: space-between;
    padding: 12px 15px; background: var(--card); border: 1px solid var(--border);
    border-radius: 16px; backdrop-filter: blur(12px);
  }
  .brand-row { display: flex; align-items: center; gap: 10px; }
  .brand-row img { width: 32px; height: 32px; border-radius: 9px; }
  .brand { font-weight: 700; font-size: 17px; }
  .sub { font-size: 12px; color: var(--muted); margin-top: 2px; }
  .pill {
    font-size: 12px; font-weight: 600; padding: 5px 10px; border-radius: 999px;
    background: rgba(158, 206, 106, 0.15); color: var(--ok); border: 1px solid rgba(158, 206, 106, 0.35);
    display: flex; align-items: center; gap: 6px;
  }
  .pill.off { background: rgba(224, 175, 104, 0.15); color: var(--warn); border-color: rgba(224, 175, 104, 0.35); }
  .dot { width: 7px; height: 7px; border-radius: 50%; background: currentColor; }
  .card {
    background: var(--card); border: 1px solid var(--border); border-radius: 16px;
    padding: 15px; display: flex; flex-direction: column; gap: 11px;
  }
  .card h2 { margin: 0; font-size: 12px; text-transform: uppercase; letter-spacing: 0.9px; color: var(--muted); }
  textarea, input[type="text"] {
    width: 100%; background: rgba(10, 14, 28, 0.88); color: var(--text);
    border: 1px solid rgba(255,255,255,0.12); border-radius: 12px; padding: 11px 12px;
    font-size: 15px; outline: none; font-family: inherit;
  }
  textarea { min-height: 88px; resize: vertical; }
  .row { display: flex; gap: 8px; flex-wrap: wrap; }
  button, .file-label {
    flex: 1; min-width: 104px; padding: 11px 14px; border-radius: 12px; border: 1px solid rgba(255,255,255,0.12);
    background: rgba(255,255,255,0.06); color: var(--text); font-weight: 600; font-size: 14px;
    cursor: pointer; text-align: center; transition: transform 0.08s ease;
  }
  button:active, .file-label:active { transform: scale(0.97); }
  .primary { background: linear-gradient(135deg, var(--accent), var(--accent2)); color: #0b1020; border: none; }
  .progress-wrap { width: 100%; height: 8px; border-radius: 999px; background: rgba(255,255,255,0.08); overflow: hidden; display: none; }
  .progress-fill { height: 100%; width: 0%; background: linear-gradient(90deg, var(--accent), var(--accent2)); transition: width 0.1s linear; }
  .media-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; }
  .track { font-size: 15px; font-weight: 700; }
  .artist { font-size: 13px; color: var(--muted); }
  .file-item {
    display: flex; align-items: center; justify-content: space-between; gap: 10px;
    padding: 10px 12px; border-radius: 12px; background: rgba(255,255,255,0.04);
    border: 1px solid rgba(255,255,255,0.08);
  }
  .file-name { font-size: 13px; font-weight: 600; word-break: break-all; }
  .file-meta { font-size: 11px; color: var(--muted); }
  .dl-link {
    text-decoration: none; padding: 7px 12px; border-radius: 10px; font-size: 12px; font-weight: 700;
    background: rgba(122, 162, 247, 0.22); color: #b7d0ff; white-space: nowrap;
  }
  .touchpad {
    width: 100%; height: 240px; border-radius: 14px;
    background: radial-gradient(circle at center, rgba(122, 162, 247, 0.12), rgba(10, 14, 28, 0.92));
    border: 1.5px dashed rgba(125, 207, 255, 0.30);
    display: flex; align-items: center; justify-content: center; text-align: center;
    color: var(--muted); font-size: 13px; user-select: none; touch-action: none;
  }
  .tabbar {
    position: fixed; left: 0; right: 0; bottom: 0;
    background: rgba(12, 17, 34, 0.94); backdrop-filter: blur(16px);
    border-top: 1px solid var(--border);
    display: flex; justify-content: space-around; padding: 8px 6px 12px 6px; z-index: 40;
  }
  .tab-btn {
    flex: 1; background: none; border: none; color: var(--muted); font-size: 11px;
    display: flex; flex-direction: column; align-items: center; gap: 3px; padding: 4px;
    min-width: 0; font-weight: 600;
  }
  .tab-btn .ico { font-size: 18px; line-height: 1; }
  .tab-btn.active { color: #9ec5ff; }
  .toast {
    position: fixed; bottom: 76px; left: 50%; transform: translateX(-50%);
    background: #1a2342; border: 1px solid var(--accent); color: var(--text);
    padding: 9px 15px; border-radius: 999px; font-size: 13px; display: none; z-index: 60; white-space: nowrap;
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
    <h2>Emparejar teléfono</h2>
    <div class="sub">Abre <b>Maca Connect</b> en tu PC (o ejecuta <b>maca-connect pair</b>) e introduce el PIN de 6 dígitos.</div>
    <input type="text" id="pin-input" placeholder="PIN de 6 dígitos" inputmode="numeric">
    <input type="text" id="dev-name" placeholder="Nombre de este teléfono">
    <button class="primary" onclick="doPairManual()">Enlazar ahora</button>
  </div>

  <div id="app-body" class="hidden">
    <!-- TAB: INICIO -->
    <div class="tab-pane" id="tab-home" style="display:flex;flex-direction:column;gap:12px;">
      <div class="card">
        <h2>Portapapeles instantáneo</h2>
        <textarea id="clip-box" placeholder="Escribe o pega texto para copiarlo en tu PC..."></textarea>
        <div class="row">
          <button class="primary" onclick="sendClipboard()">Enviar al PC</button>
          <button onclick="pullClipboard()">Traer del PC</button>
        </div>
      </div>
      <div class="card">
        <h2>Enviar notificación al PC</h2>
        <input type="text" id="notif-text" placeholder="Mensaje o enlace rápido para mostrar en pantalla...">
        <button onclick="sendNotify()">Mostrar aviso en escritorio</button>
      </div>
    </div>

    <!-- TAB: ARCHIVOS -->
    <div class="tab-pane hidden" id="tab-files" style="display:flex;flex-direction:column;gap:12px;">
      <div class="card">
        <h2>Enviar archivo al PC</h2>
        <label class="file-label primary">
          Elegir foto, video o documento
          <input type="file" id="file-input" onchange="uploadFile(this)">
        </label>
        <div class="progress-wrap" id="prog-wrap"><div class="progress-fill" id="prog-fill"></div></div>
        <div class="sub" id="upload-status">Se guardan automáticamente en Descargas/MacaConnect.</div>
      </div>
      <div class="card">
        <h2>Archivos enviados desde el PC</h2>
        <div id="shared-list"></div>
      </div>
    </div>

    <!-- TAB: MEDIA -->
    <div class="tab-pane hidden" id="tab-media" style="display:flex;flex-direction:column;gap:12px;">
      <div class="card">
        <h2>Reproducción en tu PC</h2>
        <div>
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

    <!-- TAB: MOUSE / TRACKPAD -->
    <div class="tab-pane hidden" id="tab-mouse" style="display:flex;flex-direction:column;gap:12px;">
      <div class="card">
        <h2>Trackpad remoto en vivo</h2>
        <div class="touchpad" id="touchpad">Desliza aquí para mover el cursor<br>Toca rápido para clic izquierdo</div>
        <div class="row">
          <button class="primary" onclick="mouseClick('left')">Clic izq.</button>
          <button onclick="mouseClick('right')">Clic der.</button>
        </div>
        <div class="row">
          <button onclick="mouseClick('scroll_up')">⬆ Subir</button>
          <button onclick="mouseClick('scroll_down')">⬇ Bajar</button>
        </div>
      </div>
    </div>
  </div>
</div>

<nav class="tabbar hidden" id="tabbar">
  <button class="tab-btn active" data-tab="home" onclick="switchTab('home', this)"><span class="ico">📋</span>Inicio</button>
  <button class="tab-btn" data-tab="files" onclick="switchTab('files', this)"><span class="ico">📁</span>Archivos</button>
  <button class="tab-btn" data-tab="media" onclick="switchTab('media', this)"><span class="ico">🎵</span>Media</button>
  <button class="tab-btn" data-tab="mouse" onclick="switchTab('mouse', this)"><span class="ico">🖱️</span>Mouse</button>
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
  window._t = setTimeout(() => { el.style.display = "none"; }, 2600);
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
  document.getElementById("host-sub").textContent = "Enlazado con " + hostName;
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
    if (token) wsReconnectTimer = setTimeout(connectWs, 2500);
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
    list.innerHTML = '<div class="sub">Envía archivos desde tu PC con <b>maca-connect send &lt;archivo&gt;</b> para verlos aquí al instante.</div>';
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

// Trackpad táctil con acumulación suave por WebSocket
(function initTouchpad() {
  const pad = document.getElementById("touchpad");
  let lastX = 0, lastY = 0, moved = false, startAt = 0;
  let accX = 0, accY = 0, lastFlush = 0;

  function flushMove(force) {
    const now = performance.now();
    if (!force && now - lastFlush < 24) return;
    const dx = Math.round(accX);
    const dy = Math.round(accY);
    if (dx !== 0 || dy !== 0) {
      wsSend({ type: "move", dx, dy });
      accX -= dx;
      accY -= dy;
      lastFlush = now;
    }
  }

  pad.addEventListener("touchstart", (e) => {
    if (e.touches.length !== 1) return;
    const t = e.touches[0];
    lastX = t.clientX; lastY = t.clientY;
    moved = false; startAt = performance.now();
    accX = 0; accY = 0;
  }, { passive: true });

  pad.addEventListener("touchmove", (e) => {
    if (e.touches.length !== 1) return;
    e.preventDefault();
    const t = e.touches[0];
    const dx = (t.clientX - lastX) * 1.75;
    const dy = (t.clientY - lastY) * 1.75;
    lastX = t.clientX; lastY = t.clientY;
    if (Math.abs(dx) > 1.5 || Math.abs(dy) > 1.5) moved = true;
    accX += dx; accY += dy;
    flushMove(false);
  }, { passive: false });

  pad.addEventListener("touchend", () => {
    flushMove(true);
    if (!moved && performance.now() - startAt < 230) {
      mouseClick("left");
    }
  }, { passive: true });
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

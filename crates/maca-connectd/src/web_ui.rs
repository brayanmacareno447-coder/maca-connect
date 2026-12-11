pub const MOBILE_HTML: &str = r##"<!DOCTYPE html>
<html lang="es">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, maximum-scale=1">
<title>Maca Connect</title>
<style>
  :root {
    --bg: #0b1020;
    --card: rgba(20, 27, 48, 0.88);
    --border: rgba(125, 207, 255, 0.16);
    --text: #e6edff;
    --muted: #9aa5ce;
    --accent: #7aa2f7;
    --accent2: #bb9af7;
    --ok: #9ece6a;
    --warn: #e0af68;
  }
  * { box-sizing: border-box; }
  body {
    margin: 0;
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    background: radial-gradient(circle at top right, #1b254b, var(--bg) 55%);
    color: var(--text);
    min-height: 100vh;
    padding: 16px;
  }
  .wrap { max-width: 520px; margin: 0 auto; display: flex; flex-direction: column; gap: 14px; }
  .header {
    display: flex; align-items: center; justify-content: space-between;
    padding: 14px 16px; background: var(--card); border: 1px solid var(--border);
    border-radius: 16px; backdrop-filter: blur(12px);
  }
  .brand { font-weight: 700; font-size: 18px; letter-spacing: 0.2px; }
  .sub { font-size: 12px; color: var(--muted); margin-top: 2px; }
  .pill {
    font-size: 12px; font-weight: 600; padding: 5px 10px; border-radius: 999px;
    background: rgba(158, 206, 106, 0.15); color: var(--ok); border: 1px solid rgba(158, 206, 106, 0.35);
  }
  .pill.off { background: rgba(224, 175, 104, 0.15); color: var(--warn); border-color: rgba(224, 175, 104, 0.35); }
  .card {
    background: var(--card); border: 1px solid var(--border); border-radius: 16px;
    padding: 16px; display: flex; flex-direction: column; gap: 12px;
  }
  .card h2 { margin: 0; font-size: 14px; text-transform: uppercase; letter-spacing: 0.8px; color: var(--muted); }
  textarea, input[type="text"] {
    width: 100%; background: rgba(10, 14, 28, 0.85); color: var(--text);
    border: 1px solid rgba(255,255,255,0.12); border-radius: 12px; padding: 11px 12px;
    font-size: 15px; outline: none; font-family: inherit;
  }
  textarea { min-height: 86px; resize: vertical; }
  .row { display: flex; gap: 8px; flex-wrap: wrap; }
  button, .file-label {
    flex: 1; min-width: 110px; padding: 11px 14px; border-radius: 12px; border: 1px solid rgba(255,255,255,0.12);
    background: rgba(255,255,255,0.06); color: var(--text); font-weight: 600; font-size: 14px;
    cursor: pointer; text-align: center; transition: transform 0.08s ease;
  }
  button:active, .file-label:active { transform: scale(0.98); }
  .primary {
    background: linear-gradient(135deg, var(--accent), var(--accent2));
    color: #0b1020; border: none;
  }
  .media-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; }
  .track { font-size: 14px; font-weight: 600; }
  .artist { font-size: 12px; color: var(--muted); }
  .file-item {
    display: flex; align-items: center; justify-content: space-between; gap: 10px;
    padding: 10px 12px; border-radius: 12px; background: rgba(255,255,255,0.04);
    border: 1px solid rgba(255,255,255,0.07);
  }
  .file-name { font-size: 13px; font-weight: 600; word-break: break-all; }
  .file-meta { font-size: 11px; color: var(--muted); }
  .dl-link {
    text-decoration: none; padding: 7px 12px; border-radius: 10px; font-size: 12px; font-weight: 700;
    background: rgba(122, 162, 247, 0.2); color: #a9c6ff; white-space: nowrap;
  }
  .toast {
    position: fixed; bottom: 18px; left: 50%; transform: translateX(-50%);
    background: #1a2342; border: 1px solid var(--accent); color: var(--text);
    padding: 10px 16px; border-radius: 999px; font-size: 13px; display: none; z-index: 50;
  }
  .hidden { display: none !important; }
  input[type="file"] { display: none; }
</style>
</head>
<body>
<div class="wrap">
  <div class="header">
    <div>
      <div class="brand">Maca Connect</div>
      <div class="sub" id="host-sub">Conectando...</div>
    </div>
    <span class="pill off" id="conn-pill">Sin enlazar</span>
  </div>

  <div class="card hidden" id="pair-card">
    <h2>Emparejar teléfono</h2>
    <div class="sub">Ejecuta <b>maca-connect pair</b> en tu PC e introduce el PIN de 6 dígitos o escanea el QR.</div>
    <input type="text" id="pin-input" placeholder="PIN de 6 dígitos" inputmode="numeric">
    <input type="text" id="dev-name" placeholder="Nombre de este teléfono (ej. Mi Galaxy)">
    <button class="primary" onclick="doPairManual()">Enlazar ahora</button>
  </div>

  <div id="app-body" class="hidden" style="display:flex;flex-direction:column;gap:14px;">
    <div class="card">
      <h2>Portapapeles</h2>
      <textarea id="clip-box" placeholder="Escribe o pega texto para enviarlo al portapapeles de tu PC..."></textarea>
      <div class="row">
        <button class="primary" onclick="sendClipboard()">Enviar al PC</button>
        <button onclick="pullClipboard()">Traer del PC</button>
      </div>
    </div>

    <div class="card">
      <h2>Archivos</h2>
      <label class="file-label primary">
        Subir archivo al PC
        <input type="file" id="file-input" onchange="uploadFile(this)">
      </label>
      <div class="sub" id="upload-status">Los archivos enviados se guardan en Descargas/MacaConnect.</div>
      <div id="shared-list"></div>
    </div>

    <div class="card">
      <h2>Control Multimedia</h2>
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

    <div class="card">
      <h2>Enviar notificación al PC</h2>
      <input type="text" id="notif-text" placeholder="Mensaje o enlace rápido para mostrar en pantalla...">
      <button onclick="sendNotify()">Enviar aviso</button>
    </div>
  </div>
</div>
<div class="toast" id="toast"></div>

<script>
const TOKEN_KEY = "maca_connect_token";
let token = localStorage.getItem(TOKEN_KEY) || "";

function toast(msg) {
  const el = document.getElementById("toast");
  el.textContent = msg;
  el.style.display = "block";
  clearTimeout(window._t);
  window._t = setTimeout(() => { el.style.display = "none"; }, 2800);
}

function defaultDeviceName() {
  const ua = navigator.userAgent || "";
  if (/Android/i.test(ua)) return "Teléfono Android";
  if (/iPhone|iPad/i.test(ua)) return "iPhone / iPad";
  return "Dispositivo móvil";
}

async function api(path, opts = {}) {
  const headers = Object.assign({}, opts.headers || {});
  if (token) headers["Authorization"] = "Bearer " + token;
  const res = await fetch(path, Object.assign({}, opts, { headers }));
  if (res.status === 401) {
    localStorage.removeItem(TOKEN_KEY);
    token = "";
    showPairMode();
    throw new Error("Sesión expirada");
  }
  return res;
}

function showPairMode() {
  document.getElementById("pair-card").classList.remove("hidden");
  document.getElementById("app-body").classList.add("hidden");
  const pill = document.getElementById("conn-pill");
  pill.textContent = "Sin enlazar";
  pill.classList.add("off");
  document.getElementById("dev-name").value = defaultDeviceName();
}

function showAppMode(hostName) {
  document.getElementById("pair-card").classList.add("hidden");
  document.getElementById("app-body").classList.remove("hidden");
  const pill = document.getElementById("conn-pill");
  pill.textContent = "Conectado";
  pill.classList.remove("off");
  document.getElementById("host-sub").textContent = "Enlazado con " + hostName;
}

async function exchangeCode(code, devName) {
  const res = await fetch("/api/pair/exchange", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ code_or_pin: code.trim(), device_name: devName || defaultDeviceName() })
  });
  if (!res.ok) {
    const err = await res.text();
    toast("No se pudo enlazar: " + err);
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
  toast("Portapapeles leído del PC");
}

async function uploadFile(input) {
  if (!input.files || !input.files.length) return;
  const file = input.files[0];
  const st = document.getElementById("upload-status");
  st.textContent = "Enviando " + file.name + "...";
  const fd = new FormData();
  fd.append("file", file, file.name);
  try {
    const res = await api("/api/files/upload", { method: "POST", body: fd });
    if (!res.ok) throw new Error(await res.text());
    const data = await res.json();
    st.textContent = "Guardado: " + data.saved_as + " (" + Math.round(data.size_bytes / 1024) + " KB)";
    toast("Archivo enviado al PC");
    refreshFiles();
  } catch (e) {
    st.textContent = "Error al enviar: " + e.message;
  } finally {
    input.value = "";
  }
}

async function refreshFiles() {
  const res = await api("/api/files");
  if (!res.ok) return;
  const files = await res.json();
  const list = document.getElementById("shared-list");
  list.innerHTML = "";
  const outgoing = files.filter(f => f.direction === "shared");
  if (!outgoing.length) {
    list.innerHTML = '<div class="sub">Usa <b>maca-connect send &lt;archivo&gt;</b> en tu PC para enviarlo aquí.</div>';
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
  await api("/api/media", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ action })
  });
  setTimeout(refreshMedia, 350);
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
  setInterval(() => { if (token) { refreshMedia(); refreshFiles(); } }, 6000);
})();
</script>
</body>
</html>
"##;

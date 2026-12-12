const TOKEN_KEY = "maca_connect_token";
const RING_CIRC = 150.8;
let token = localStorage.getItem(TOKEN_KEY) || "";
let ws = null, wsReconnectTimer = null;
let screenWs = null, specWs = null;
let currentTab = "home", centerSub = "files";
let lastArtSignature = "", currentArtSrc = "";
let pendingPowerAction = null;
let mediaState = { status: "", title: "", artist: "", position_secs: 0, length_secs: 0 };
let seekingDrag = false, standbyOpen = false, standbyIv = null;
let lastBands = new Uint8Array(24);

const MACRO_ICONS = {
  folder: '<path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/>',
  sliders: '<path d="M4 21v-7M4 10V3M12 21v-9M12 8V3M20 21v-5M20 12V3M1 14h6M9 8h6M17 16h6"/>',
  bag: '<path d="M6 2L3 6v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6l-3-4zM3 6h18"/><path d="M16 10a4 4 0 0 1-8 0"/>',
  terminal: '<polyline points="4 17 10 11 4 5"/><line x1="12" y1="19" x2="20" y2="19"/>',
  mic: '<path d="M12 1a3 3 0 0 0-3 3v8a3 3 0 0 0 6 0V4a3 3 0 0 0-3-3z"/><path d="M19 10v2a7 7 0 0 1-14 0v-2M12 19v4M8 23h8"/>',
  left: '<polyline points="15 18 9 12 15 6"/>',
  right: '<polyline points="9 18 15 12 9 6"/>',
  camera: '<path d="M23 19a2 2 0 0 1-2 2H3a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4l2-3h6l2 3h4a2 2 0 0 1 2 2z"/><circle cx="12" cy="13" r="4"/>'
};

function haptic(ms) { try { if (navigator.vibrate) navigator.vibrate(ms); } catch (_) {} }

function toast(msg) {
  const el = document.getElementById("toast");
  el.textContent = msg;
  el.style.display = "block";
  clearTimeout(window._t);
  window._t = setTimeout(() => { el.style.display = "none"; }, 2500);
}

function fmtSecs(sec) {
  const s = Math.max(0, Math.floor(sec || 0));
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
}

function setRing(id, pct) {
  const el = document.getElementById(id);
  if (!el) return;
  const p = Math.max(0, Math.min(100, pct || 0));
  el.style.strokeDashoffset = (RING_CIRC * (1 - p / 100)).toFixed(1);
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
  updateMusicPillVisibility();
  syncSpectrumLifecycle();
  if (id === "home") { refreshStats(); refreshClipHistory(); }
  if (id === "screen") startScreenStream();
  if (id === "music") { refreshMedia(); refreshAudioSinks(); }
  if (id === "center") { refreshFiles(); refreshStats(); }
}

function switchCenterSub(sub) {
  centerSub = sub;
  document.querySelectorAll("#center-seg button").forEach(b => b.classList.toggle("active", b.dataset.sub === sub));
  document.getElementById("sub-files").classList.toggle("hidden", sub !== "files");
  document.getElementById("sub-system").classList.toggle("hidden", sub !== "system");
  if (sub === "files") refreshFiles();
  else refreshStats();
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
    stopSpectrumStream();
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
  document.getElementById("music-pill").classList.add("hidden");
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
      else if (msg.type === "clipboard_updated") {
        if (msg.source === "pc" && msg.text) {
          document.getElementById("clip-box").value = msg.text;
          toast("Portapapeles sincronizado desde tu PC");
        }
        refreshClipHistory();
      } else if (msg.type === "media_updated") applyMediaToUi(msg);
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
  if (dropIfBusy && s.bufferedAmount > 4096) return false;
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
  v.setUint8(0, 0x07); v.setUint8(1, btn);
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
  if (!res.ok) { toast("No se pudo enlazar: " + (await res.text())); showPairMode(); return false; }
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

async function loadThemeAccent() {
  try {
    const res = await api("/api/theme");
    if (!res.ok) return;
    const t = await res.json();
    const root = document.documentElement.style;
    if (t.primary) root.setProperty("--accent", t.primary);
    if (t.secondary) root.setProperty("--accent2", t.secondary);
    if (t.cyan) root.setProperty("--cyan", t.cyan);
  } catch (_) {}
}

async function loadMacros() {
  try {
    const res = await api("/api/macros");
    if (!res.ok) return;
    const items = await res.json();
    const grid = document.getElementById("deck-grid");
    grid.innerHTML = "";
    for (const m of items) {
      const b = document.createElement("button");
      b.className = "deck-pad";
      b.innerHTML = `<svg viewBox="0 0 24 24">${MACRO_ICONS[m.icon] || MACRO_ICONS.sliders}</svg><span></span>`;
      b.querySelector("span").textContent = m.label;
      b.onclick = () => runMacro(m.id, m.label);
      grid.appendChild(b);
    }
  } catch (_) {}
}

async function runMacro(id, label) {
  haptic(14);
  const res = await api("/api/macros/run", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ id })
  });
  if (res.ok) toast("Ejecutado: " + label);
  else toast("No disponible: " + label);
}

async function bootApp() {
  try {
    const res = await api("/api/status");
    const st = await res.json();
    showAppMode(st.host_name);
    connectWs();
    await Promise.all([loadThemeAccent(), loadMacros(), refreshStats(), refreshFiles(), refreshMedia(), refreshClipHistory()]);
  } catch (_) {}
}

// --- ESPECTRO DE AUDIO 24 BANDAS + ESTUDIO MUSICAL ---
function drawSpectrumOn(canvasId, bands) {
  const c = document.getElementById(canvasId);
  if (!c) return;
  const ctx = c.getContext("2d");
  const w = c.width, h = c.height;
  ctx.clearRect(0, 0, w, h);

  const st = getComputedStyle(document.documentElement);
  const c1 = st.getPropertyValue("--cyan").trim() || "#7dcfff";
  const c2 = st.getPropertyValue("--accent").trim() || "#7aa2f7";
  const c3 = st.getPropertyValue("--accent2").trim() || "#bb9af7";
  const grad = ctx.createLinearGradient(0, h, w, 0);
  grad.addColorStop(0, c1); grad.addColorStop(0.5, c2); grad.addColorStop(1, c3);

  const count = bands.length;
  const gap = 5;
  const barW = Math.max(4, (w - gap * (count + 1)) / count);
  ctx.fillStyle = grad;

  for (let i = 0; i < count; i++) {
    const norm = (bands[i] || 0) / 255;
    const bh = Math.max(4, norm * (h - 10));
    const x = gap + i * (barW + gap);
    const y = h - bh - 4;
    ctx.beginPath();
    if (ctx.roundRect) ctx.roundRect(x, y, barW, bh, 4);
    else ctx.rect(x, y, barW, bh);
    ctx.fill();
  }
}

function syncSpectrumLifecycle() {
  const want = !!token && !document.hidden && (currentTab === "music" || standbyOpen);
  if (want) startSpectrumStream();
  else stopSpectrumStream();
}

function startSpectrumStream() {
  if (!token) return;
  if (specWs && (specWs.readyState === WebSocket.OPEN || specWs.readyState === WebSocket.CONNECTING)) return;
  const proto = location.protocol === "https:" ? "wss:" : "ws:";
  specWs = new WebSocket(`${proto}//${location.host}/api/audio/spectrum/ws?token=${encodeURIComponent(token)}`);
  specWs.binaryType = "arraybuffer";
  specWs.onmessage = (ev) => {
    if (typeof ev.data === "string") return;
    const bands = new Uint8Array(ev.data);
    lastBands = bands;
    const bass = ((bands[0] || 0) + (bands[1] || 0) + (bands[2] || 0) + (bands[3] || 0)) / (4 * 255);
    const studio = document.getElementById("music-studio");
    if (studio) studio.style.setProperty("--bass", bass.toFixed(3));
    if (currentTab === "music") drawSpectrumOn("spectrum-canvas", bands);
    if (standbyOpen) drawSpectrumOn("standby-spectrum", bands);
  };
  specWs.onclose = () => { specWs = null; };
}

function stopSpectrumStream() {
  if (specWs) { try { specWs.close(); } catch (_) {} specWs = null; }
  const studio = document.getElementById("music-studio");
  if (studio) studio.style.setProperty("--bass", "0");
}

function updateMusicPillVisibility() {
  const pill = document.getElementById("music-pill");
  const hasTrack = !!(mediaState.title && mediaState.title.trim());
  const show = !!token && hasTrack && currentTab !== "music" && !standbyOpen;
  pill.classList.toggle("hidden", !show);
}

function renderScrubUi() {
  const len = Math.max(0, mediaState.length_secs || 0);
  const pos = Math.max(0, Math.min(len || 99999, mediaState.position_secs || 0));
  const range = document.getElementById("seek-range");
  range.max = len > 0 ? len : 100;
  if (!seekingDrag) range.value = len > 0 ? pos : 0;
  document.getElementById("seek-cur").textContent = fmtSecs(pos);
  document.getElementById("seek-len").textContent = fmtSecs(len);
}

function onSeekDrag(val) {
  seekingDrag = true;
  document.getElementById("seek-cur").textContent = fmtSecs(parseFloat(val));
}

async function onSeekCommit(val) {
  seekingDrag = false;
  const secs = parseFloat(val) || 0;
  mediaState.position_secs = secs;
  haptic(8);
  await api("/api/media/seek", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ position_secs: secs })
  });
}

async function refreshAudioSinks() {
  const res = await api("/api/audio/sinks");
  if (!res.ok) return;
  const sinks = await res.json();
  const sel = document.getElementById("sink-select");
  sel.innerHTML = "";
  for (const s of sinks) {
    const opt = document.createElement("option");
    opt.value = s.name;
    opt.textContent = (s.is_default ? "✓ " : "") + s.description;
    if (s.is_default) opt.selected = true;
    sel.appendChild(opt);
  }
}

async function onSinkChange(name) {
  if (!name) return;
  haptic(12);
  const res = await api("/api/audio/sinks", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ name })
  });
  if (res.ok) {
    toast("Salida de audio cambiada");
    stopSpectrumStream();
    setTimeout(() => { syncSpectrumLifecycle(); refreshAudioSinks(); }, 300);
  }
}

function applyMediaToUi(m) {
  mediaState = Object.assign({}, mediaState, m);
  const title = m.title || "Sin reproducción activa";
  const artist = m.artist || "—";
  const playing = (m.status || "").toLowerCase() === "playing";

  document.getElementById("media-title").textContent = title;
  document.getElementById("media-artist").textContent = m.artist || "Abre Spotify, YouTube o VLC en tu PC";
  document.getElementById("media-state").textContent = m.status || "Detenido";
  document.getElementById("studio-play-btn").innerHTML = playing
    ? '<svg viewBox="0 0 24 24"><path d="M6 5h4v14H6zm8 0h4v14h-4z"/></svg>'
    : '<svg viewBox="0 0 24 24"><path d="M8 5v14l11-7z"/></svg>';

  document.getElementById("pill-title").textContent = title;
  document.getElementById("pill-artist").textContent = artist;
  document.getElementById("pill-eq").style.visibility = playing ? "visible" : "hidden";
  document.getElementById("pill-play-btn").textContent = playing ? "⏸" : "▶";
  document.getElementById("standby-title").textContent = title;
  document.getElementById("standby-artist").textContent = artist;

  if (typeof m.volume_percent === "number") {
    document.getElementById("vol-range").value = m.volume_percent;
    document.getElementById("vol-label").textContent = m.volume_percent + "%";
  }

  const cover = document.getElementById("media-cover");
  const fb = document.getElementById("media-fallback");
  const bg = document.getElementById("media-bg");
  const sBg = document.getElementById("standby-bg");
  const sArt = document.getElementById("standby-art");
  const pArt = document.getElementById("pill-art");
  const sig = (m.title || "") + "|" + (m.art_url || "");
  if (sig !== lastArtSignature) {
    lastArtSignature = sig;
    if (m.art_url) {
      currentArtSrc = m.has_local_art
        ? `/api/media/art?token=${encodeURIComponent(token)}&t=${Date.now()}`
        : m.art_url;
      cover.src = currentArtSrc; cover.style.display = "block"; fb.style.display = "none";
      bg.style.backgroundImage = `url("${currentArtSrc}")`; bg.style.opacity = "1";
      sBg.style.backgroundImage = `url("${currentArtSrc}")`;
      sArt.src = currentArtSrc; sArt.classList.remove("hidden");
      pArt.src = currentArtSrc;
    } else {
      currentArtSrc = "";
      cover.style.display = "none"; fb.style.display = "flex"; bg.style.opacity = "0";
      sArt.classList.add("hidden"); pArt.src = "/icon.svg";
    }
  }
  renderScrubUi();
  updateMusicPillVisibility();
}

async function refreshMedia() {
  const res = await api("/api/media");
  if (res.ok) applyMediaToUi(await res.json());
}

async function mediaCmd(action) {
  haptic(10);
  if (!wsSendJson({ type: "media", action })) {
    await api("/api/media", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ action }) });
  }
  setTimeout(refreshMedia, 260);
}

// --- DESK STANDBY ---
function updateStandbyClock() {
  const now = new Date();
  document.getElementById("standby-clock").textContent =
    `${String(now.getHours()).padStart(2, "0")}:${String(now.getMinutes()).padStart(2, "0")}`;
  document.getElementById("standby-date").textContent =
    now.toLocaleDateString("es-NI", { weekday: "long", day: "numeric", month: "long" });
}

async function openStandby() {
  standbyOpen = true;
  document.getElementById("standby-modal").classList.remove("hidden");
  updateMusicPillVisibility();
  updateStandbyClock();
  standbyIv = setInterval(updateStandbyClock, 5000);
  syncSpectrumLifecycle();
  drawSpectrumOn("standby-spectrum", lastBands);
  try {
    const m = document.getElementById("standby-modal");
    if (m.requestFullscreen) await m.requestFullscreen();
  } catch (_) {}
}

async function closeStandby() {
  standbyOpen = false;
  clearInterval(standbyIv);
  document.getElementById("standby-modal").classList.add("hidden");
  updateMusicPillVisibility();
  syncSpectrumLifecycle();
  try { if (document.fullscreenElement && document.exitFullscreen) await document.exitFullscreen(); } catch (_) {}
}

// --- PANTALLA REMOTA EN VIVO ---
let screenQuality = localStorage.getItem("mc_scr_q") || "balanced";
let screenMode = localStorage.getItem("mc_scr_mode") || "touch";
let screenDecoding = false, pendingFrameBuf = null, fpsCounter = 0, fpsLastAt = performance.now();
let screenInfoText = "", screenIsFs = false;

function setScreenMode(m) {
  screenMode = m; localStorage.setItem("mc_scr_mode", m);
  document.querySelectorAll("#scr-mode-seg button").forEach(b => b.classList.toggle("active", b.dataset.mode === m));
  document.getElementById("hud-mode-btn").textContent = m === "touch" ? "Táctil" : "Cursor";
}
function toggleScreenMode() {
  setScreenMode(screenMode === "touch" ? "cursor" : "touch");
  haptic(10); toast(screenMode === "touch" ? "Modo toque directo" : "Modo cursor de precisión");
}
function setScreenQuality(q) {
  screenQuality = q; localStorage.setItem("mc_scr_q", q);
  document.querySelectorAll("#scr-qual-seg button").forEach(b => b.classList.toggle("active", b.dataset.q === q));
  if (screenWs) { stopScreenStream(); startScreenStream(); }
}
function toggleFsKb() {
  const bar = document.getElementById("fs-kb-bar");
  bar.classList.toggle("hidden");
  if (!bar.classList.contains("hidden")) document.getElementById("fs-kb-input").focus();
}
function sendFsText() {
  const box = document.getElementById("fs-kb-input");
  if (!box.value) return;
  haptic(8); wsSendJson({ type: "text", text: box.value }); box.value = "";
}
document.getElementById("fs-kb-input").addEventListener("keydown", (e) => { if (e.key === "Enter") { e.preventDefault(); sendFsText(); } });

async function toggleScreenFullscreen() {
  const shell = document.getElementById("screen-shell");
  screenIsFs = !screenIsFs;
  shell.classList.toggle("is-fs", screenIsFs);
  document.getElementById("hud-fs-btn").textContent = screenIsFs ? "✕" : "⛶";
  try {
    if (screenIsFs) {
      if (shell.requestFullscreen) await shell.requestFullscreen();
      if (screen.orientation && screen.orientation.lock) await screen.orientation.lock("landscape").catch(() => {});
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
  const buf = pendingFrameBuf; pendingFrameBuf = null; screenDecoding = true;
  const canvas = document.getElementById("remote-canvas");
  const ctx = canvas.getContext("2d");
  const blob = new Blob([buf], { type: "image/jpeg" });
  if (window.createImageBitmap) {
    createImageBitmap(blob).then((bmp) => {
      if (canvas.width !== bmp.width || canvas.height !== bmp.height) { canvas.width = bmp.width; canvas.height = bmp.height; }
      ctx.drawImage(bmp, 0, 0); bmp.close();
      fpsCounter++;
      const now = performance.now();
      if (now - fpsLastAt >= 1000) {
        const fps = Math.round((fpsCounter * 1000) / (now - fpsLastAt));
        document.getElementById("scr-fps").textContent = `${fps} FPS${screenInfoText ? " · " + screenInfoText : ""}`;
        fpsCounter = 0; fpsLastAt = now;
      }
    }).catch(() => {}).finally(() => { screenDecoding = false; if (pendingFrameBuf) renderNextScreenFrame(); });
  }
}

function startScreenStream() {
  if (!token) return;
  if (screenWs && (screenWs.readyState === WebSocket.OPEN || screenWs.readyState === WebSocket.CONNECTING)) return;
  document.getElementById("scr-status").textContent = "Conectando...";
  document.getElementById("scr-toggle-btn").textContent = "Detener";
  const proto = location.protocol === "https:" ? "wss:" : "ws:";
  screenWs = new WebSocket(`${proto}//${location.host}/api/screen/ws?token=${encodeURIComponent(token)}&quality=${encodeURIComponent(screenQuality)}`);
  screenWs.binaryType = "arraybuffer";
  fpsCounter = 0; fpsLastAt = performance.now();
  screenWs.onopen = () => {
    document.getElementById("scr-status").textContent = "En vivo";
    document.getElementById("scr-placeholder").classList.add("hidden");
  };
  screenWs.onmessage = (ev) => {
    if (typeof ev.data === "string") {
      try {
        const msg = JSON.parse(ev.data);
        if (msg.type === "screen_info") screenInfoText = `${msg.width}x${msg.height}`;
        else if (msg.type === "error") { toast(msg.message || "Error"); stopScreenStream(); }
      } catch (_) {}
      return;
    }
    pendingFrameBuf = ev.data; renderNextScreenFrame();
  };
  screenWs.onclose = () => {
    screenWs = null;
    document.getElementById("scr-status").textContent = "En pausa";
    document.getElementById("scr-toggle-btn").textContent = "Conectar";
    document.getElementById("scr-fps").textContent = "Detenido";
    document.getElementById("scr-placeholder").classList.remove("hidden");
  };
}
function stopScreenStream() { if (screenWs) { try { screenWs.close(); } catch (_) {} screenWs = null; } pendingFrameBuf = null; }
function toggleScreenStream() { if (screenWs) stopScreenStream(); else startScreenStream(); }

(function initRemoteScreenTouch() {
  const canvas = document.getElementById("remote-canvas");
  const shell = document.getElementById("screen-shell");
  function spawnRing(cx, cy) {
    const r = shell.getBoundingClientRect();
    const dot = document.createElement("div");
    dot.className = "touch-ring";
    dot.style.left = (cx - r.left) + "px"; dot.style.top = (cy - r.top) + "px";
    shell.appendChild(dot);
    requestAnimationFrame(() => { dot.style.transform = "scale(1.5)"; dot.style.opacity = "0"; });
    setTimeout(() => dot.remove(), 250);
  }
  function clientToNorm(cx, cy) {
    const rect = canvas.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return { nx: 0, ny: 0 };
    return {
      nx: Math.round(Math.max(0, Math.min(1, (cx - rect.left) / rect.width)) * 65535),
      ny: Math.round(Math.max(0, Math.min(1, (cy - rect.top) / rect.height)) * 65535)
    };
  }
  let mode = "idle", maxT = 0, startAt = 0, startX = 0, startY = 0, lastX = 0, lastY = 0, moved = 0;
  let longTimer = null, longFired = false, twoY = 0, scrollAcc = 0;
  canvas.addEventListener("touchstart", (e) => {
    e.preventDefault(); clearTimeout(longTimer); longFired = false;
    const n = e.touches.length; maxT = Math.max(maxT, n);
    if (n === 1 && mode === "idle") {
      const t = e.touches[0]; startX = lastX = t.clientX; startY = lastY = t.clientY;
      moved = 0; startAt = performance.now(); mode = "one";
      if (screenMode === "touch") {
        const { nx, ny } = clientToNorm(t.clientX, t.clientY);
        wsSendBin5(0x06, nx, ny, false);
        longTimer = setTimeout(() => {
          if (mode === "one" && moved < 10) { longFired = true; haptic(20); wsSendBinClickAbs(3, nx, ny); spawnRing(startX, startY); }
        }, 430);
      }
    } else if (n === 2) {
      if (mode === "drag") wsSendBin2(0x05, 1);
      mode = "two"; twoY = (e.touches[0].clientY + e.touches[1].clientY) * 0.5; scrollAcc = 0;
    }
  }, { passive: false });
  canvas.addEventListener("touchmove", (e) => {
    e.preventDefault();
    if ((mode === "one" || mode === "drag") && e.touches.length === 1 && maxT === 1) {
      const t = e.touches[0]; const dx = t.clientX - lastX, dy = t.clientY - lastY;
      lastX = t.clientX; lastY = t.clientY; moved += Math.hypot(dx, dy);
      if (moved > 8) clearTimeout(longTimer);
      if (screenMode === "touch") {
        const { nx, ny } = clientToNorm(t.clientX, t.clientY);
        if (mode === "one" && moved > 10 && !longFired) { mode = "drag"; wsSendBin2(0x04, 1); }
        wsSendBin5(0x06, nx, ny, true);
      } else wsSendBin5(0x01, Math.round(dx * 2.8), Math.round(dy * 2.8), true);
    } else if (mode === "two" && e.touches.length === 2) {
      const midY = (e.touches[0].clientY + e.touches[1].clientY) * 0.5;
      scrollAcc += -(midY - twoY); twoY = midY;
      const sy = Math.trunc(scrollAcc / 14);
      if (sy !== 0) { scrollAcc -= sy * 14; wsSendBin5(0x02, 0, sy, true); }
    }
  }, { passive: false });
  function endTouch(e) {
    e.preventDefault(); clearTimeout(longTimer);
    if (e.touches.length > 0) return;
    if (mode === "drag") wsSendBin2(0x05, 1);
    else if (maxT === 2 && Math.abs(scrollAcc) < 8 && (performance.now() - startAt) < 280) { wsSendBin2(0x03, 3); haptic(14); }
    else if (maxT === 1 && !longFired && moved < 11 && (performance.now() - startAt) < 280) {
      haptic(10); spawnRing(startX, startY);
      if (screenMode === "touch") { const { nx, ny } = clientToNorm(startX, startY); wsSendBinClickAbs(1, nx, ny); }
      else wsSendBin2(0x03, 1);
    }
    mode = "idle"; maxT = 0;
  }
  canvas.addEventListener("touchend", endTouch, { passive: false });
  canvas.addEventListener("touchcancel", endTouch, { passive: false });
})();

// --- TELEMETRÍA Y CONTROL SISTEMA ---
async function refreshStats() {
  if (!token) return;
  try {
    const res = await api("/api/system/stats");
    if (!res.ok) return;
    const s = await res.json();
    const cpu = Math.round(s.cpu_percent || 0);
    const ramPct = s.ram_total_gb > 0 ? Math.round((s.ram_used_gb / s.ram_total_gb) * 100) : 0;
    const temp = s.temp_c != null ? Math.round(s.temp_c) : null;
    const bat = s.battery_percent;

    document.getElementById("st-cpu").textContent = cpu + "%";
    document.getElementById("st-ram").textContent = `${s.ram_used_gb.toFixed(1)}G`;
    document.getElementById("st-temp").textContent = temp != null ? temp + "°" : "--";
    document.getElementById("st-bat").textContent = bat != null ? bat + "%" : "AC";
    document.getElementById("bat-badge").textContent = bat != null ? (s.battery_charging ? "Cargando" : "Batería") : "Escritorio";

    setRing("ring-cpu", cpu);
    setRing("ring-ram", ramPct);
    setRing("ring-temp", temp != null ? Math.min(100, temp) : 0);
    setRing("ring-bat", bat != null ? bat : 100);

    document.getElementById("vol-range").value = s.volume_percent;
    document.getElementById("vol-label").textContent = s.volume_percent + "%";
    document.getElementById("mute-btn").textContent = s.muted ? "🔈" : "🔇";
    document.getElementById("bri-range").value = s.brightness_percent;
    document.getElementById("bri-label").textContent = s.brightness_percent + "%";
    document.getElementById("night-toggle").checked = !!s.night_light;
  } catch (_) {}
}

let volTimer = null, briTimer = null;
function onVolInput(val) {
  const n = parseInt(val, 10);
  document.getElementById("vol-label").textContent = n + "%";
  clearTimeout(volTimer);
  volTimer = setTimeout(() => {
    if (!wsSendJson({ type: "volume", percent: n })) {
      api("/api/system/volume", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ percent: n }) });
    }
  }, 45);
}
function onBriInput(val) {
  const n = parseInt(val, 10);
  document.getElementById("bri-label").textContent = n + "%";
  clearTimeout(briTimer);
  briTimer = setTimeout(() => {
    api("/api/system/brightness", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ percent: n }) });
  }, 60);
}
async function toggleNightLight(enabled) {
  haptic(12);
  const res = await api("/api/system/night-light", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ enabled }) });
  if (res.ok) toast(enabled ? "Luz nocturna activada" : "Luz nocturna desactivada");
}
async function ringPc() { haptic([20, 40, 20]); const res = await api("/api/ring", { method: "POST" }); if (res.ok) toast("Sonando en tu PC..."); }
function askPower(action, msg) { pendingPowerAction = action; document.getElementById("confirm-msg").textContent = msg; document.getElementById("confirm-modal").classList.remove("hidden"); }
function closeConfirm() { pendingPowerAction = null; document.getElementById("confirm-modal").classList.add("hidden"); }
async function runConfirmedPower() {
  const act = pendingPowerAction; closeConfirm(); if (!act) return;
  haptic(25);
  const res = await api("/api/system/power", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ action: act }) });
  if (res.ok) toast("Acción enviada al PC");
}

// --- PORTAPAPELES, URLS, ARCHIVOS, CAPTURA ---
async function openUrlOnPc() {
  const box = document.getElementById("url-box");
  let url = box.value.trim(); if (!url) return;
  if (!/^https?:\/\//i.test(url)) url = "https://" + url;
  const res = await api("/api/open-url", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ url }) });
  if (res.ok) { box.value = ""; haptic(12); toast("Abierto en tu navegador del PC"); } else toast("Enlace inválido");
}
async function sendClipboard() {
  const text = document.getElementById("clip-box").value;
  const res = await api("/api/clipboard", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ text }) });
  if (res.ok) { haptic(10); toast("Copiado al portapapeles del PC"); refreshClipHistory(); }
}
async function pullClipboard() {
  const res = await api("/api/clipboard"); if (!res.ok) return;
  const data = await res.json();
  document.getElementById("clip-box").value = data.text || "";
  if (navigator.clipboard && data.text) { try { await navigator.clipboard.writeText(data.text); } catch (_) {} }
  toast("Portapapeles traído del PC"); refreshClipHistory();
}
async function refreshClipHistory() {
  const res = await api("/api/clipboard/history"); if (!res.ok) return;
  const items = await res.json();
  const box = document.getElementById("clip-hist"); box.innerHTML = "";
  for (const it of items.slice(0, 5)) {
    const d = document.createElement("div"); d.className = "clip-item";
    d.textContent = (it.source === "pc" ? "PC · " : "Móvil · ") + it.text;
    d.onclick = () => {
      document.getElementById("clip-box").value = it.text;
      if (navigator.clipboard) navigator.clipboard.writeText(it.text).catch(() => {});
      toast("Copiado al cuadro");
    };
    box.appendChild(d);
  }
}
async function sendNotify() {
  const box = document.getElementById("notif-text"); const body = box.value.trim(); if (!body) return;
  const res = await api("/api/notify", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ title: "Maca Connect", body }) });
  if (res.ok) { box.value = ""; toast("Notificación enviada al PC"); }
}

async function uploadFiles(input) {
  const files = Array.from(input.files || []); if (!files.length) return;
  const st = document.getElementById("upload-status"), wrap = document.getElementById("prog-wrap"), fill = document.getElementById("prog-fill");
  wrap.style.display = "block"; let okCount = 0;
  for (let i = 0; i < files.length; i++) {
    const file = files[i];
    const ok = await new Promise((resolve) => {
      const fd = new FormData(); fd.append("file", file, file.name);
      const xhr = new XMLHttpRequest(); xhr.open("POST", "/api/files/upload");
      if (token) xhr.setRequestHeader("Authorization", "Bearer " + token);
      xhr.upload.onprogress = (e) => {
        if (e.lengthComputable) {
          const pct = Math.round(((i + e.loaded / e.total) / files.length) * 100);
          fill.style.width = pct + "%"; st.textContent = `Enviando ${i + 1}/${files.length}: ${file.name} (${pct}%)`;
        }
      };
      xhr.onload = () => resolve(xhr.status >= 200 && xhr.status < 300);
      xhr.onerror = () => resolve(false);
      xhr.send(fd);
    });
    if (ok) okCount++;
  }
  input.value = ""; fill.style.width = "100%";
  st.textContent = `${okCount}/${files.length} archivo(s) guardados en Descargas/MacaConnect.`;
  haptic(16); toast(`${okCount} archivo(s) enviados al PC`);
  setTimeout(() => { wrap.style.display = "none"; }, 1800);
}

async function refreshFiles() {
  const res = await api("/api/files"); if (!res.ok) return;
  const files = await res.json();
  const list = document.getElementById("shared-list"); list.innerHTML = "";
  const outgoing = files.filter(f => f.direction === "shared");
  if (!outgoing.length) {
    list.innerHTML = '<div class="sub">Usa <b>maca-connect send &lt;archivo&gt;</b> en tu PC para verlo aquí al instante.</div>';
    return;
  }
  for (const f of outgoing) {
    const div = document.createElement("div"); div.className = "file-item";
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
  if (res.ok) { toast("Quitado de la lista"); refreshFiles(); }
}

async function takeScreenshot(jumpToTab) {
  haptic(12);
  if (jumpToTab) { switchTab("center"); switchCenterSub("files"); }
  document.getElementById("shot-meta").textContent = "Capturando...";
  const res = await api("/api/screenshot", { method: "POST" });
  if (!res.ok) { document.getElementById("shot-meta").textContent = "Error"; return toast("No se pudo capturar pantalla"); }
  const data = await res.json();
  const imgUrl = `/api/screenshot/latest?token=${encodeURIComponent(token)}&t=${data.timestamp}`;
  const img = document.getElementById("shot-img"), dl = document.getElementById("shot-dl");
  img.src = imgUrl; img.style.display = "block"; dl.href = imgUrl; dl.classList.remove("hidden");
  document.getElementById("shot-meta").textContent = `${data.width}x${data.height}`;
  toast("Captura recibida");
}

// --- TECLADO, PRESENTACIÓN Y TRACKPAD ---
function toggleKeyboard() {
  const card = document.getElementById("kb-card"); card.classList.toggle("hidden");
  if (!card.classList.contains("hidden")) document.getElementById("kb-input").focus();
}
async function sendTypedText() {
  const box = document.getElementById("kb-input"); if (!box.value) return;
  haptic(8);
  if (!wsSendJson({ type: "text", text: box.value })) {
    await api("/api/keyboard/text", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ text: box.value }) });
  }
  box.value = "";
}
document.getElementById("kb-input").addEventListener("keydown", (e) => { if (e.key === "Enter") { e.preventDefault(); sendTypedText(); } });
function sendKey(key) {
  haptic(10);
  if (!wsSendJson({ type: "key", key })) {
    api("/api/keyboard/key", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ key }) });
  }
}

let presSecs = 0, presIv = null;
function openPresentation() { document.getElementById("pres-modal").classList.remove("hidden"); }
function closePresentation() { document.getElementById("pres-modal").classList.add("hidden"); }
function togglePresTimer() {
  const btn = document.getElementById("pres-tbtn");
  if (presIv) { clearInterval(presIv); presIv = null; btn.textContent = "Reanudar"; }
  else { presIv = setInterval(() => { presSecs++; document.getElementById("pres-timer").textContent = fmtSecs(presSecs); }, 1000); btn.textContent = "Pausar"; }
}
function resetPresTimer() { presSecs = 0; document.getElementById("pres-timer").textContent = "00:00"; }
function presKey(k) { haptic(16); sendKey(k); }
function padClick(code) { haptic(10); wsSendBin2(0x03, code); }

(function initTouchpad() {
  const pad = document.getElementById("touchpad"), badge = document.getElementById("pad-badge");
  const sensRange = document.getElementById("sens-range"), sensLabel = document.getElementById("sens-label"), natCheck = document.getElementById("nat-scroll");
  let sens = parseFloat(localStorage.getItem("mc_sens_v5") || "3.2");
  let naturalScroll = localStorage.getItem("mc_nat") !== "0";
  sensRange.value = sens; sensLabel.textContent = sens.toFixed(1) + "x"; natCheck.checked = naturalScroll;
  sensRange.addEventListener("input", () => { sens = parseFloat(sensRange.value); sensLabel.textContent = sens.toFixed(1) + "x"; localStorage.setItem("mc_sens_v5", String(sens)); });
  natCheck.addEventListener("change", () => { naturalScroll = natCheck.checked; localStorage.setItem("mc_nat", naturalScroll ? "1" : "0"); });

  let badgeTimer = null;
  function showBadge(txt, sticky) {
    badge.textContent = txt; badge.classList.add("show"); clearTimeout(badgeTimer);
    if (!sticky) badgeTimer = setTimeout(() => badge.classList.remove("show"), 900);
  }
  function spawnRipple(cx, cy) {
    const r = pad.getBoundingClientRect(), dot = document.createElement("div");
    dot.className = "touch-ring"; dot.style.left = (cx - r.left) + "px"; dot.style.top = (cy - r.top) + "px";
    pad.appendChild(dot); requestAnimationFrame(() => { dot.style.transform = "scale(1.65)"; dot.style.opacity = "0"; });
    setTimeout(() => dot.remove(), 250);
  }

  let mode = "idle", maxTouches = 0, lastX = 0, lastY = 0, totalMove = 0, startAt = 0, lastTapAt = 0;
  let smoothDx = 0, smoothDy = 0, accX = 0, accY = 0, rafId = 0;
  let twoX = 0, twoY = 0, twoMove = 0, twoStartAt = 0;
  let scrollAccX = 0, scrollAccY = 0, scrollVelX = 0, scrollVelY = 0, inertiaId = 0;
  let threeStartX = 0, threeStartY = 0, threeFired = false, tapClientX = 0, tapClientY = 0;

  function stopInertia() { if (inertiaId) { cancelAnimationFrame(inertiaId); inertiaId = 0; } scrollVelX = 0; scrollVelY = 0; }
  function startInertia() {
    const STEP = 13;
    function step() {
      scrollVelX *= 0.90; scrollVelY *= 0.90;
      if (Math.abs(scrollVelX) < 0.7 && Math.abs(scrollVelY) < 0.7) { inertiaId = 0; return; }
      scrollAccX += scrollVelX; scrollAccY += scrollVelY;
      const sx = Math.trunc(scrollAccX / STEP), sy = Math.trunc(scrollAccY / STEP);
      if (sx !== 0 || sy !== 0) { scrollAccX -= sx * STEP; scrollAccY -= sy * STEP; wsSendBin5(0x02, sx, sy, true); }
      inertiaId = requestAnimationFrame(step);
    }
    inertiaId = requestAnimationFrame(step);
  }
  function flushMove() {
    rafId = 0;
    const dx = Math.trunc(accX), dy = Math.trunc(accY);
    if (dx !== 0 || dy !== 0) {
      if (wsSendBin5(0x01, dx, dy, true)) { accX -= dx; accY -= dy; }
      else rafId = requestAnimationFrame(flushMove);
    }
  }
  function centroid(touches, count) {
    let x = 0, y = 0;
    for (let i = 0; i < count; i++) { x += touches[i].clientX; y += touches[i].clientY; }
    return { x: x / count, y: y / count };
  }

  pad.addEventListener("touchstart", (e) => {
    e.preventDefault(); stopInertia();
    const n = e.touches.length; maxTouches = Math.max(maxTouches, n); const now = performance.now();
    if (n === 1 && mode === "idle") {
      const t = e.touches[0]; lastX = tapClientX = t.clientX; lastY = tapClientY = t.clientY;
      totalMove = 0; startAt = now; smoothDx = 0; smoothDy = 0; accX = 0; accY = 0;
      if (now - lastTapAt < 240) { mode = "drag"; wsSendBin2(0x04, 1); haptic(14); showBadge("Arrastrando...", true); }
      else mode = "one";
    } else if (n === 2) {
      if (mode === "drag") wsSendBin2(0x05, 1);
      mode = "two"; const m = centroid(e.touches, 2); twoX = m.x; twoY = m.y; twoMove = 0; twoStartAt = now; scrollAccX = 0; scrollAccY = 0;
    } else if (n >= 3) {
      if (mode === "drag") wsSendBin2(0x05, 1);
      mode = "three"; const m = centroid(e.touches, 3); threeStartX = m.x; threeStartY = m.y; threeFired = false;
    }
  }, { passive: false });

  pad.addEventListener("touchmove", (e) => {
    e.preventDefault();
    if ((mode === "one" || mode === "drag") && e.touches.length === 1 && maxTouches === 1) {
      const t = e.touches[0]; const rdx = t.clientX - lastX, rdy = t.clientY - lastY;
      lastX = t.clientX; lastY = t.clientY;
      smoothDx = smoothDx * 0.12 + rdx * 0.88; smoothDy = smoothDy * 0.12 + rdy * 0.88;
      const speed = Math.hypot(smoothDx, smoothDy); totalMove += Math.hypot(rdx, rdy);
      const gain = sens * (0.95 + Math.pow(Math.min(speed, 28) / 10, 1.25) * 0.95);
      accX += smoothDx * gain; accY += smoothDy * gain;
      if (!rafId) rafId = requestAnimationFrame(flushMove);
    } else if (mode === "two" && e.touches.length === 2 && maxTouches === 2) {
      const m = centroid(e.touches, 2); const dx = m.x - twoX, dy = m.y - twoY;
      twoX = m.x; twoY = m.y; twoMove += Math.hypot(dx, dy);
      const dir = naturalScroll ? -1 : 1; const sdx = dx * dir, sdy = dy * dir;
      scrollVelX = scrollVelX * 0.5 + sdx * 0.5; scrollVelY = scrollVelY * 0.5 + sdy * 0.5;
      scrollAccX += sdx; scrollAccY += sdy;
      const STEP = 13, sx = Math.trunc(scrollAccX / STEP), sy = Math.trunc(scrollAccY / STEP);
      if (sx !== 0 || sy !== 0) { scrollAccX -= sx * STEP; scrollAccY -= sy * STEP; wsSendBin5(0x02, sx, sy, true); showBadge("Scroll", false); }
    } else if (mode === "three" && e.touches.length >= 3 && !threeFired) {
      const m = centroid(e.touches, 3); const dx = m.x - threeStartX, dy = m.y - threeStartY;
      if (Math.hypot(dx, dy) > 44) {
        threeFired = true;
        let g = "", label = "";
        if (Math.abs(dx) > Math.abs(dy)) { g = dx < 0 ? "three_left" : "three_right"; label = dx < 0 ? "Escritorio →" : "← Escritorio"; }
        else { g = dy < 0 ? "three_up" : "three_down"; label = dy < 0 ? "Pantalla completa" : "Cambiar ventana"; }
        haptic(20); wsSendJson({ type: "gesture", gesture: g }); showBadge(label, false);
      }
    }
  }, { passive: false });

  function finishTouch(e) {
    e.preventDefault(); if (e.touches.length > 0) return;
    if (rafId) { cancelAnimationFrame(rafId); flushMove(); }
    const now = performance.now();
    if (mode === "drag") { wsSendBin2(0x05, 1); haptic(8); showBadge("Soltado", false); }
    else if (maxTouches === 2) {
      if (twoMove < 18 && (now - twoStartAt) < 280) { wsSendBin2(0x03, 3); haptic(14); spawnRipple(twoX, twoY); showBadge("Clic derecho", false); }
      else if (Math.abs(scrollVelY) > 2.0 || Math.abs(scrollVelX) > 2.0) startInertia();
    } else if (maxTouches === 1 && totalMove < 10 && (now - startAt) < 230) {
      wsSendBin2(0x03, 1); haptic(10); spawnRipple(tapClientX, tapClientY); showBadge("Clic izquierdo", false); lastTapAt = now;
    }
    mode = "idle"; maxTouches = 0;
  }
  pad.addEventListener("touchend", finishTouch, { passive: false });
  pad.addEventListener("touchcancel", finishTouch, { passive: false });
})();

document.addEventListener("visibilitychange", () => {
  if (document.hidden && currentTab === "screen") stopScreenStream();
  else if (!document.hidden && currentTab === "screen" && token) startScreenStream();
  syncSpectrumLifecycle();
});

(async function init() {
  setScreenMode(screenMode);
  document.querySelectorAll("#scr-qual-seg button").forEach(b => b.classList.toggle("active", b.dataset.q === screenQuality));

  const params = new URLSearchParams(window.location.search);
  const pairCode = params.get("pair");
  if (pairCode) { await exchangeCode(pairCode, defaultDeviceName()); return; }
  if (token) await bootApp();
  else showPairMode();

  setInterval(() => {
    if (!token || document.hidden) return;
    if (currentTab === "home" || (currentTab === "center" && centerSub === "system")) refreshStats();
    if (currentTab === "music" || standbyOpen || !document.getElementById("music-pill").classList.contains("hidden")) refreshMedia();
  }, 4000);

  setInterval(() => {
    if (!token || document.hidden || seekingDrag) return;
    if ((mediaState.status || "").toLowerCase() === "playing" && mediaState.length_secs > 0) {
      mediaState.position_secs = Math.min(mediaState.length_secs, (mediaState.position_secs || 0) + 1);
      if (currentTab === "music") renderScrubUi();
    }
  }, 1000);
})();

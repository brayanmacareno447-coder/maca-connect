const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const SVG_PLAY = '<svg viewBox="0 0 24 24"><path d="M8 5v14l11-7z"/></svg>';
const SVG_PAUSE = '<svg viewBox="0 0 24 24"><path d="M6 5h4v14H6zm8 0h4v14h-4z"/></svg>';
const SVG_COPY = '<svg viewBox="0 0 24 24"><rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg>';

let snap = null;
let currentTab = "home";
let currentTicket = null;
let localWs = null;
let wsRetryTimer = null;
let specWs = null;
let specRetryTimer = null;
let lightboxPath = "";
let lastArtSig = "";
let seekingDrag = false;
let mediaState = { status: "", title: "", artist: "", position_secs: 0, length_secs: 0 };
let paletteIdx = 0;

function showToast(msg) {
  const el = document.getElementById("toast");
  el.textContent = msg;
  el.classList.remove("hidden");
  clearTimeout(window._toastT);
  window._toastT = setTimeout(() => el.classList.add("hidden"), 2500);
}

function fmtBytes(b) {
  if (b < 1024) return `${b} B`;
  if (b < 1024 * 1024) return `${(b / 1024).toFixed(1)} KB`;
  if (b < 1024 * 1024 * 1024) return `${(b / (1024 * 1024)).toFixed(1)} MB`;
  return `${(b / (1024 * 1024 * 1024)).toFixed(2)} GB`;
}

function fmtSecs(sec) {
  const s = Math.max(0, Math.floor(sec || 0));
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
}

function fmtRelTime(ts) {
  if (!ts) return "";
  const diff = Math.max(0, Math.floor(Date.now() / 1000) - ts);
  if (diff < 60) return "ahora";
  if (diff < 3600) return `hace ${Math.floor(diff / 60)} min`;
  if (diff < 86400) return `hace ${Math.floor(diff / 3600)} h`;
  return new Date(ts * 1000).toLocaleDateString("es-NI");
}

function detectOtpLocal(text) {
  if (!text) return null;
  const lower = text.toLowerCase();
  const hints = ["código", "codigo", "code", "otp", "pin", "verific", "clave", "token", "seguridad", "acceso"];
  if (!hints.some(k => lower.includes(k))) return null;
  const tokens = text.split(/[^0-9A-Za-z-]+/);
  for (const raw of tokens) {
    const cleaned = raw.replace(/^G-/, "").replace(/^-+|-+$/g, "");
    if (/^\d{4,8}$/.test(cleaned)) return cleaned;
  }
  return null;
}

function updatePhoneClock() {
  const now = new Date();
  const el = document.getElementById("phone-clock");
  if (el) {
    el.textContent = `${String(now.getHours()).padStart(2, "0")}:${String(now.getMinutes()).padStart(2, "0")}`;
  }
}

/* --- VENTANA SIN BORDES --- */
function winMinimize() { invoke("cmd_win_minimize"); }
function winToggleMax() { invoke("cmd_win_toggle_maximize"); }
function hideToTray() { stopSpectrumStream(); invoke("cmd_hide_to_tray"); }
function quitApp() { invoke("cmd_quit_app"); }

(function initWindowChrome() {
  const tb = document.getElementById("titlebar");
  if (!tb) return;
  tb.addEventListener("mousedown", (e) => {
    if (e.button !== 0) return;
    if (e.target.closest("button, input, .win-controls, .cmd-trigger")) return;
    invoke("cmd_win_start_drag");
  });
  tb.addEventListener("dblclick", (e) => {
    if (e.target.closest("button, input, .win-controls, .cmd-trigger")) return;
    winToggleMax();
  });
})();

/* --- FLUENT REVEAL EN TARJETAS --- */
document.addEventListener("mousemove", (e) => {
  const card = e.target.closest && e.target.closest(".card");
  if (!card) return;
  const r = card.getBoundingClientRect();
  card.style.setProperty("--mx", `${(e.clientX - r.left).toFixed(0)}px`);
  card.style.setProperty("--my", `${(e.clientY - r.top).toFixed(0)}px`);
}, { passive: true });

/* --- NAVEGACIÓN --- */
function selectTab(tab) {
  currentTab = tab;
  document.querySelectorAll(".nav-item").forEach(b => b.classList.toggle("active", b.dataset.tab === tab));
  document.querySelectorAll(".pane").forEach(p => p.classList.add("hidden"));
  const target = document.getElementById("pane-" + tab);
  if (target) target.classList.remove("hidden");
  if (tab === "pair" && !currentTicket) loadPairTicket();
  syncSpectrumLifecycle();
}

function applyTheme(t) {
  if (!t) return;
  const r = document.documentElement.style;
  if (t.primary) r.setProperty("--accent", t.primary);
  if (t.secondary) r.setProperty("--accent2", t.secondary);
  if (t.cyan) r.setProperty("--cyan", t.cyan);
}

/* --- WEBSOCKET LOCAL DE EVENTOS --- */
function connectLocalWs(port) {
  if (localWs && (localWs.readyState === WebSocket.OPEN || localWs.readyState === WebSocket.CONNECTING)) return;
  const lbl = document.getElementById("ws-live-lbl");
  try {
    localWs = new WebSocket(`ws://127.0.0.1:${port}/local/ws`);
    localWs.onopen = () => {
      lbl.style.color = "var(--ok)";
      lbl.innerHTML = '<span class="dot"></span>En vivo';
    };
    localWs.onmessage = (ev) => {
      try {
        const msg = JSON.parse(ev.data);
        if (msg.type === "paired") showToast(`Enlazado con ${msg.device_name}`);
        else if (msg.type === "media_updated") applyMediaToUi(msg);
        else if (msg.type === "phone_notification" && msg.notification) {
          showToast(`${msg.notification.app_name}: ${msg.notification.title || msg.notification.body}`);
        }
      } catch (_) {}
      refreshAll(false);
    };
    localWs.onclose = () => {
      lbl.style.color = "var(--warn)";
      lbl.innerHTML = '<span class="dot"></span>Reconectando';
      localWs = null;
      clearTimeout(wsRetryTimer);
      wsRetryTimer = setTimeout(() => {
        if (snap && snap.daemon_port) connectLocalWs(snap.daemon_port);
      }, 2200);
    };
  } catch (_) {}
}

/* --- ESPECTRO DE AUDIO 24 BANDAS (0% CPU EN REPOSO) --- */
function drawDesktopSpectrum(bands) {
  const c = document.getElementById("desktop-spectrum");
  if (!c) return;
  const ctx = c.getContext("2d");
  const w = c.width, h = c.height;
  ctx.clearRect(0, 0, w, h);

  const st = getComputedStyle(document.documentElement);
  const c1 = st.getPropertyValue("--cyan").trim() || "#7dcfff";
  const c2 = st.getPropertyValue("--accent").trim() || "#7aa2f7";
  const c3 = st.getPropertyValue("--accent2").trim() || "#bb9af7";
  const grad = ctx.createLinearGradient(0, h, w, 0);
  grad.addColorStop(0, c1);
  grad.addColorStop(0.5, c2);
  grad.addColorStop(1, c3);
  ctx.fillStyle = grad;

  const count = bands.length;
  const gap = 5;
  const barW = Math.max(4, (w - gap * (count + 1)) / count);
  for (let i = 0; i < count; i++) {
    const norm = (bands[i] || 0) / 255;
    const bh = Math.max(3, norm * (h - 8));
    const x = gap + i * (barW + gap);
    const y = h - bh - 4;
    ctx.beginPath();
    if (ctx.roundRect) ctx.roundRect(x, y, barW, bh, 3.5);
    else ctx.rect(x, y, barW, bh);
    ctx.fill();
  }
}

function setBassPulse(val) {
  const v = val.toFixed(3);
  const mc = document.getElementById("music-card");
  const pc = document.getElementById("phone-card");
  if (mc) mc.style.setProperty("--bass", v);
  if (pc) pc.style.setProperty("--bass", v);
}

function syncSpectrumLifecycle() {
  const want = !!(snap && snap.daemon_online && currentTab === "home" && !document.hidden);
  if (want) startSpectrumStream();
  else stopSpectrumStream();
}

function startSpectrumStream() {
  if (!snap || !snap.daemon_port) return;
  if (specWs && (specWs.readyState === WebSocket.OPEN || specWs.readyState === WebSocket.CONNECTING)) return;
  try {
    specWs = new WebSocket(`ws://127.0.0.1:${snap.daemon_port}/local/audio/spectrum/ws`);
    specWs.binaryType = "arraybuffer";
    specWs.onmessage = (ev) => {
      if (typeof ev.data === "string") return;
      const bands = new Uint8Array(ev.data);
      const bass = ((bands[0] || 0) + (bands[1] || 0) + (bands[2] || 0) + (bands[3] || 0)) / (4 * 255);
      setBassPulse(bass);
      drawDesktopSpectrum(bands);
    };
    specWs.onclose = () => {
      specWs = null;
      setBassPulse(0);
      clearTimeout(specRetryTimer);
      if (snap && snap.daemon_online && currentTab === "home" && !document.hidden) {
        specRetryTimer = setTimeout(startSpectrumStream, 2600);
      }
    };
  } catch (_) {}
}

function stopSpectrumStream() {
  clearTimeout(specRetryTimer);
  if (specWs) {
    try { specWs.close(); } catch (_) {}
    specWs = null;
  }
  setBassPulse(0);
}

/* --- RENDERIZADO DE COMPONENTES --- */
function renderSidebar() {
  const verEl = document.getElementById("brand-ver");
  const nameEl = document.getElementById("phone-name");
  const chip = document.getElementById("phone-status");
  const chipTxt = document.getElementById("phone-status-txt");
  const dot = document.getElementById("phone-dot");
  const wifiEl = document.getElementById("phone-wifi");
  const batTxt = document.getElementById("phone-bat-txt");
  const batFill = document.getElementById("phone-bat-fill");
  const lanEl = document.getElementById("lan-addr");

  if (!snap || !snap.daemon_online || !snap.status) {
    verEl.textContent = "Detenido";
    nameEl.textContent = "Sin conexión";
    chip.className = "status-chip off";
    chipTxt.textContent = "Servicio inactivo";
    dot.classList.add("idle");
    batTxt.textContent = "—";
    batFill.style.width = "0%";
    lanEl.textContent = "Desconectado";
    return;
  }

  const st = snap.status;
  verEl.textContent = `v${st.version} · ${st.host_name}`;
  lanEl.textContent = `${st.lan_ip}:${st.port}`;

  const primaryDev = st.devices && st.devices[0];
  const tel = snap.telemetry && snap.telemetry[0];

  if (primaryDev) {
    nameEl.textContent = tel ? tel.device_name : primaryDev.name;
    chip.className = "status-chip";
    chipTxt.textContent = st.paired_count > 1 ? `${st.paired_count} dispositivos` : "Enlazado por Wi-Fi";
    dot.classList.remove("idle");
  } else {
    nameEl.textContent = "Sin teléfono enlazado";
    chip.className = "status-chip warn";
    chipTxt.textContent = "Listo para enlazar";
    dot.classList.add("idle");
  }

  if (tel && tel.battery_percent != null) {
    wifiEl.textContent = tel.wifi_ssid || "Wi-Fi local";
    batTxt.textContent = `${tel.battery_percent}%${tel.charging ? " · Cargando" : ""}`;
    batFill.style.width = `${tel.battery_percent}%`;
  } else {
    wifiEl.textContent = st.mdns_active ? "mDNS activo" : "Wi-Fi local";
    batTxt.textContent = primaryDev ? "Listo" : "—";
    batFill.style.width = primaryDev ? "100%" : "0%";
  }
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
  try {
    await invoke("cmd_media_seek", { positionSecs: secs });
  } catch (_) {}
}

function applyMediaToUi(m) {
  if (!m) return;
  mediaState = Object.assign({}, mediaState, m);
  const playing = (m.status || "").toLowerCase() === "playing";
  document.getElementById("media-title").textContent = m.title || "Sin reproducción activa";
  document.getElementById("media-artist").textContent = m.artist || "Abre Spotify, YouTube o VLC en tu PC";
  document.getElementById("media-state-lbl").textContent = m.status || "En pausa";
  document.getElementById("media-play-btn").innerHTML = playing ? SVG_PAUSE : SVG_PLAY;

  const cover = document.getElementById("media-cover");
  const fb = document.getElementById("media-fallback");
  const aura = document.getElementById("music-aura");
  const sig = `${m.title || ""}|${m.art_url || ""}|${m.has_local_art ? "1" : "0"}`;
  if (sig !== lastArtSig) {
    lastArtSig = sig;
    let src = "";
    if (m.has_local_art && snap && snap.daemon_port) {
      src = `http://127.0.0.1:${snap.daemon_port}/local/media/art?t=${Date.now()}`;
    } else if (m.art_url && /^https?:\/\//i.test(m.art_url)) {
      src = m.art_url;
    }
    if (src) {
      cover.src = src;
      cover.style.display = "block";
      fb.style.display = "none";
      aura.style.backgroundImage = `url("${src}")`;
      aura.style.opacity = "1";
    } else {
      cover.style.display = "none";
      fb.style.display = "grid";
      aura.style.opacity = "0";
    }
  }
  renderScrubUi();
}

function makePhotoTile(p, port) {
  const tile = document.createElement("div");
  tile.className = "photo-tile";
  const url = `http://127.0.0.1:${port}/local/incoming/raw/${encodeURIComponent(p.name)}`;
  tile.innerHTML = `<img loading="lazy" alt=""><button class="photo-copy-btn" title="Copiar imagen al portapapeles">${SVG_COPY}</button><div class="photo-cap"></div>`;
  const img = tile.querySelector("img");
  img.src = url;
  img.alt = p.name;
  tile.querySelector(".photo-cap").textContent = p.name;
  tile.querySelector(".photo-copy-btn").onclick = (e) => {
    e.stopPropagation();
    copyImageToClipboard(p.path);
  };
  tile.onclick = () => openLightbox(url, p.name, p.path);
  return tile;
}

function renderHomeBento() {
  const clipWrap = document.getElementById("home-clip-preview");
  const clips = (snap && snap.clipboard) || [];
  clipWrap.innerHTML = "";
  if (!clips.length) {
    clipWrap.innerHTML = `<div class="empty-state"><b>Portapapeles listo</b><span>Copia texto en tu PC o teléfono para verlo y sincronizarlo aquí.</span></div>`;
  } else {
    const top = clips[0];
    const otp = detectOtpLocal(top.text);
    const box = document.createElement("div");
    box.className = "clip-card";
    box.innerHTML = `<div style="min-width:0;flex:1;"><span class="clip-tag"></span><div class="clip-text selectable" style="margin-top:6px;"></div></div><button class="btn sm">Copiar</button>`;
    box.querySelector(".clip-tag").textContent = top.source === "pc" ? "Desde PC" : "Desde teléfono";
    box.querySelector(".clip-text").textContent = top.text;
    box.querySelector("button").onclick = async () => {
      await invoke("cmd_set_clipboard", { text: top.text });
      showToast("Copiado al portapapeles");
    };
    clipWrap.appendChild(box);
    if (otp) {
      const btn = document.createElement("button");
      btn.className = "otp-chip";
      btn.textContent = `Copiar código ${otp}`;
      btn.onclick = async () => {
        await invoke("cmd_set_clipboard", { text: otp });
        showToast(`Código ${otp} copiado`);
      };
      clipWrap.appendChild(btn);
    }
  }

  // Última notificación o resumen discreto
  const miniNotif = document.getElementById("home-notif-mini");
  const notifs = (snap && snap.notifications) || [];
  miniNotif.innerHTML = "";
  if (notifs.length) {
    const n = notifs[0];
    const otp = detectOtpLocal(`${n.title || ""} ${n.body || ""}`);
    const row = document.createElement("div");
    row.className = "notif-item";
    row.innerHTML = `<div class="notif-avatar"></div><div class="notif-body"><div class="notif-meta"><span class="notif-app"></span><span></span></div><div class="notif-title"></div><div class="notif-text"></div></div>`;
    row.querySelector(".notif-avatar").textContent = (n.app_name || "T").charAt(0).toUpperCase();
    row.querySelector(".notif-app").textContent = n.app_name || "Teléfono";
    row.querySelector(".notif-meta span:last-child").textContent = fmtRelTime(n.timestamp);
    row.querySelector(".notif-title").textContent = n.title || "";
    row.querySelector(".notif-text").textContent = n.body || "";
    if (otp) {
      const btn = document.createElement("button");
      btn.className = "otp-chip";
      btn.textContent = `Copiar código ${otp}`;
      btn.onclick = async () => {
        await invoke("cmd_set_clipboard", { text: otp });
        showToast(`Código ${otp} copiado`);
      };
      row.querySelector(".notif-body").appendChild(btn);
    }
    miniNotif.appendChild(row);
  }

  // Últimas 4 fotos recibidas
  const homeGrid = document.getElementById("home-photos-grid");
  const incoming = (snap && snap.files && snap.files.incoming) || [];
  const photos = incoming.filter(f => f.is_image).slice(0, 4);
  homeGrid.innerHTML = "";
  if (!photos.length) {
    homeGrid.innerHTML = `<div class="empty-state"><b>Sin fotos recibidas aún</b><span>Envía fotos desde tu teléfono o arrastra archivos sobre esta ventana para mandarlos al móvil.</span></div>`;
  } else {
    const grid = document.createElement("div");
    grid.className = "mini-photo-grid";
    const port = snap.daemon_port || 47291;
    for (const p of photos) grid.appendChild(makePhotoTile(p, port));
    homeGrid.appendChild(grid);
  }
}

function renderNotifications() {
  const list = document.getElementById("notif-list");
  const items = (snap && snap.notifications) || [];
  document.getElementById("cnt-notifs").textContent = String(items.length);
  list.innerHTML = "";

  if (!items.length) {
    list.innerHTML = `<div class="empty-state"><b>Sin notificaciones pendientes</b><span>Los avisos de tu teléfono aparecerán aquí en vivo con detección automática de códigos de verificación.</span></div>`;
    return;
  }

  for (const n of items) {
    const row = document.createElement("div");
    row.className = "notif-item";
    const otp = detectOtpLocal(`${n.title || ""} ${n.body || ""}`);
    row.innerHTML = `<div class="notif-avatar"></div><div class="notif-body"><div class="notif-meta"><span class="notif-app"></span><span></span></div><div class="notif-title"></div><div class="notif-text"></div></div>`;
    row.querySelector(".notif-avatar").textContent = (n.app_name || "T").trim().charAt(0).toUpperCase();
    row.querySelector(".notif-app").textContent = n.app_name || "Teléfono";
    row.querySelector(".notif-meta span:last-child").textContent = fmtRelTime(n.timestamp);
    row.querySelector(".notif-title").textContent = n.title || "";
    row.querySelector(".notif-text").textContent = n.body || "";
    if (otp) {
      const btn = document.createElement("button");
      btn.className = "otp-chip";
      btn.textContent = `Copiar código ${otp}`;
      btn.onclick = async () => {
        await invoke("cmd_set_clipboard", { text: otp });
        showToast(`Código ${otp} copiado`);
      };
      row.querySelector(".notif-body").appendChild(btn);
    }
    list.appendChild(row);
  }
}

function renderFiles() {
  const files = (snap && snap.files) || { shared: [], incoming: [] };
  const shared = files.shared || [];
  const incoming = files.incoming || [];
  const photos = incoming.filter(f => f.is_image);
  const others = incoming.filter(f => !f.is_image);
  document.getElementById("cnt-files").textContent = String(incoming.length + shared.length);

  const sharedWrap = document.getElementById("shared-wrap");
  const sharedList = document.getElementById("shared-list");
  sharedWrap.classList.toggle("hidden", shared.length === 0);
  sharedList.innerHTML = "";
  for (const f of shared) {
    const row = document.createElement("div");
    row.className = "file-row";
    row.innerHTML = `<div><div class="file-name"></div><div class="file-meta"></div></div><button class="btn danger sm">Quitar</button>`;
    row.querySelector(".file-name").textContent = f.name;
    row.querySelector(".file-meta").textContent = `${fmtBytes(f.size_bytes)} · Listo en tu teléfono`;
    row.querySelector("button").onclick = () => unshareFile(f.name);
    sharedList.appendChild(row);
  }

  const grid = document.getElementById("photo-grid");
  grid.innerHTML = "";
  if (!photos.length) {
    grid.style.display = "block";
    grid.innerHTML = `<div class="empty-state"><b>Sin fotos en la galería</b><span>Las fotos que subas desde tu móvil aparecerán aquí con botón de copia rápida al portapapeles.</span></div>`;
  } else {
    grid.style.display = "grid";
    const port = snap.daemon_port || 47291;
    for (const p of photos) grid.appendChild(makePhotoTile(p, port));
  }

  const otherList = document.getElementById("incoming-other-list");
  otherList.innerHTML = "";
  if (!others.length) {
    otherList.innerHTML = `<div class="card-sub">No hay otros archivos recibidos todavía.</div>`;
  } else {
    for (const f of others) {
      const row = document.createElement("div");
      row.className = "file-row";
      row.innerHTML = `<div><div class="file-name"></div><div class="file-meta"></div></div><button class="btn sm">Abrir</button>`;
      row.querySelector(".file-name").textContent = f.name;
      row.querySelector(".file-meta").textContent = fmtBytes(f.size_bytes);
      row.querySelector("button").onclick = () => invoke("cmd_open_file", { path: f.path });
      otherList.appendChild(row);
    }
  }
}

function renderClipboard() {
  const list = document.getElementById("clip-list");
  const items = (snap && snap.clipboard) || [];
  list.innerHTML = "";
  if (!items.length) {
    list.innerHTML = `<div class="empty-state"><b>Historial vacío</b><span>Lo que copies en tu PC o teléfono aparecerá aquí automáticamente.</span></div>`;
    return;
  }
  for (const c of items) {
    const row = document.createElement("div");
    row.className = "clip-card";
    row.innerHTML = `<div style="min-width:0;flex:1;"><span class="clip-tag"></span><div class="clip-text selectable" style="margin-top:6px;"></div></div><button class="btn sm">Copiar</button>`;
    row.querySelector(".clip-tag").textContent = c.source === "pc" ? "PC" : "Teléfono";
    row.querySelector(".clip-text").textContent = c.text;
    row.querySelector("button").onclick = async () => {
      await invoke("cmd_set_clipboard", { text: c.text });
      showToast("Copiado al portapapeles");
    };
    list.appendChild(row);
  }
}

function renderDevices() {
  const list = document.getElementById("devices-list");
  const devs = (snap && snap.status && snap.status.devices) || [];
  document.getElementById("cnt-devs").textContent = String(devs.length);
  list.innerHTML = "";
  if (!devs.length) {
    list.innerHTML = `<div class="empty-state"><b>No hay dispositivos enlazados</b><span>Abre Emparejar QR y escanea el código con tu teléfono.</span></div>`;
    return;
  }
  for (const d of devs) {
    const row = document.createElement("div");
    row.className = "file-row";
    row.innerHTML = `<div><div class="file-name"></div><div class="file-meta"></div></div><button class="btn danger sm">Desvincular</button>`;
    row.querySelector(".file-name").textContent = d.name;
    row.querySelector(".file-meta").textContent = `Enlazado ${fmtRelTime(d.paired_at)} · ID ${d.id}`;
    row.querySelector("button").onclick = () => revokeDevice(d.id, d.name);
    list.appendChild(row);
  }
}

async function refreshAll(manual) {
  try {
    snap = await invoke("cmd_snapshot");
    applyTheme(snap.theme);
    const off = document.getElementById("offline-banner");
    off.classList.toggle("hidden", snap.daemon_online);
    if (!snap.daemon_online && snap.error) {
      document.getElementById("offline-msg").textContent = snap.error;
    }
    renderSidebar();
    if (snap.media) applyMediaToUi(snap.media);
    renderHomeBento();
    renderNotifications();
    renderFiles();
    renderClipboard();
    renderDevices();
    if (snap.daemon_online) {
      connectLocalWs(snap.daemon_port);
      syncSpectrumLifecycle();
    } else {
      stopSpectrumStream();
    }
    if (manual) showToast("Estado actualizado");
  } catch (e) {
    showToast("Error leyendo estado: " + e);
  }
}

/* --- ACCIONES --- */
async function loadPairTicket() {
  const frame = document.getElementById("qr-frame");
  frame.innerHTML = `<span style="color:#334155;font-size:12px;">Generando QR...</span>`;
  try {
    currentTicket = await invoke("cmd_create_pair");
    document.getElementById("pair-pin").textContent = currentTicket.pin;
    document.getElementById("pair-url").textContent = currentTicket.url;
    if (currentTicket.qr_svg) {
      const img = document.createElement("img");
      img.alt = "Código QR de Maca Connect";
      img.src = "data:image/svg+xml;charset=utf-8," + encodeURIComponent(currentTicket.qr_svg);
      frame.innerHTML = "";
      frame.appendChild(img);
    }
  } catch (e) {
    frame.innerHTML = `<span style="color:#dc2626;font-size:12px;text-align:center;">${e}</span>`;
  }
}

async function copyPairUrl() {
  if (!currentTicket) return;
  await invoke("cmd_set_clipboard", { text: currentTicket.url });
  showToast("Enlace copiado al portapapeles");
}

async function copyPairPin() {
  if (!currentTicket) return;
  await invoke("cmd_set_clipboard", { text: currentTicket.pin });
  showToast("PIN copiado al portapapeles");
}

async function copyImageToClipboard(path) {
  try {
    await invoke("cmd_copy_image_clipboard", { path });
    showToast("Imagen copiada al portapapeles (Ctrl+V lista)");
  } catch (e) {
    showToast(String(e));
  }
}

async function pickAndShare() {
  try {
    const n = await invoke("cmd_pick_and_share");
    if (n > 0) {
      showToast(`${n} archivo(s) listos en tu teléfono`);
      await refreshAll(false);
    }
  } catch (e) {
    showToast("Error al compartir: " + e);
  }
}

async function unshareFile(name) {
  try {
    await invoke("cmd_unshare_file", { name });
    showToast(`Quitado: ${name}`);
    await refreshAll(false);
  } catch (e) { showToast(String(e)); }
}

async function clearNotifications() {
  try {
    await invoke("cmd_clear_notifications");
    showToast("Notificaciones limpiadas");
    await refreshAll(false);
  } catch (e) { showToast(String(e)); }
}

async function sendClipboard() {
  const box = document.getElementById("clip-input");
  const text = box.value;
  if (!text.trim()) return;
  try {
    await invoke("cmd_set_clipboard", { text });
    box.value = "";
    showToast("Portapapeles sincronizado");
    await refreshAll(false);
  } catch (e) { showToast(String(e)); }
}

async function revokeDevice(id, name) {
  try {
    await invoke("cmd_revoke_device", { id });
    showToast(`${name} desvinculado`);
    await refreshAll(false);
  } catch (e) { showToast(String(e)); }
}

async function mediaAction(action) {
  try {
    await invoke("cmd_media_action", { action });
    setTimeout(() => refreshAll(false), 240);
  } catch (_) {}
}

async function startDaemon() {
  const ok = await invoke("cmd_start_daemon");
  showToast(ok ? "Servicio iniciado" : "No se pudo iniciar el servicio");
  await refreshAll(false);
}

function openDownloads() {
  if (snap && snap.status && snap.status.incoming_dir) {
    invoke("cmd_open_folder", { path: snap.status.incoming_dir });
  }
}

/* --- LIGHTBOX --- */
function openLightbox(url, name, path) {
  lightboxPath = path;
  document.getElementById("lb-img").src = url;
  document.getElementById("lb-name").textContent = name;
  document.getElementById("lightbox").classList.remove("hidden");
}
function closeLightbox() { document.getElementById("lightbox").classList.add("hidden"); }
function openLightboxExternal() { if (lightboxPath) invoke("cmd_open_file", { path: lightboxPath }); }
function copyLightboxImage() { if (lightboxPath) copyImageToClipboard(lightboxPath); }

/* --- PALETA DE COMANDOS CTRL+K --- */
const PALETTE_COMMANDS = [
  { label: "Enviar archivos al teléfono", hint: "Selector", run: () => pickAndShare() },
  { label: "Mostrar código QR de emparejamiento", hint: "Emparejar", run: () => { selectTab("pair"); loadPairTicket(); } },
  { label: "Abrir carpeta Descargas/MacaConnect", hint: "maca-files", run: () => openDownloads() },
  { label: "Ir a Inicio (Estudio Musical y Bento)", hint: "Pestaña", run: () => selectTab("home") },
  { label: "Ir a Galería de Fotos y Archivos", hint: "Pestaña", run: () => selectTab("files") },
  { label: "Ir a Notificaciones del teléfono", hint: "Pestaña", run: () => selectTab("notifs") },
  { label: "Ir a Portapapeles vivo", hint: "Pestaña", run: () => selectTab("clipboard") },
  { label: "Reproducir / Pausar música", hint: "Multimedia", run: () => mediaAction("play-pause") },
  { label: "Siguiente canción", hint: "Multimedia", run: () => mediaAction("next") },
  { label: "Canción anterior", hint: "Multimedia", run: () => mediaAction("previous") },
  { label: "Actualizar estado ahora", hint: "Sincro", run: () => refreshAll(true) },
  { label: "Ocultar ventana en la bandeja", hint: "Ventana", run: () => hideToTray() },
];

function filteredPaletteCommands() {
  const q = (document.getElementById("palette-input").value || "").trim().toLowerCase();
  if (!q) return PALETTE_COMMANDS;
  return PALETTE_COMMANDS.filter(c =>
    c.label.toLowerCase().includes(q) || c.hint.toLowerCase().includes(q)
  );
}

function renderPaletteList() {
  const list = document.getElementById("palette-list");
  const items = filteredPaletteCommands();
  if (paletteIdx >= items.length) paletteIdx = 0;
  list.innerHTML = "";
  if (!items.length) {
    list.innerHTML = `<div style="padding:14px;text-align:center;color:var(--muted);font-size:12.5px;">Sin coincidencias</div>`;
    return;
  }
  items.forEach((cmd, idx) => {
    const b = document.createElement("button");
    b.className = "palette-item" + (idx === paletteIdx ? " selected" : "");
    b.innerHTML = `<span></span><small></small>`;
    b.querySelector("span").textContent = cmd.label;
    b.querySelector("small").textContent = cmd.hint;
    b.onclick = () => { closePalette(); cmd.run(); };
    list.appendChild(b);
  });
}

function openPalette() {
  const el = document.getElementById("palette");
  el.classList.remove("hidden");
  const inp = document.getElementById("palette-input");
  inp.value = "";
  paletteIdx = 0;
  renderPaletteList();
  inp.focus();
}

function closePalette() {
  document.getElementById("palette").classList.add("hidden");
}

document.addEventListener("keydown", (e) => {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
    e.preventDefault();
    const open = !document.getElementById("palette").classList.contains("hidden");
    if (open) closePalette();
    else openPalette();
    return;
  }
  const paletteOpen = !document.getElementById("palette").classList.contains("hidden");
  if (paletteOpen) {
    const items = filteredPaletteCommands();
    if (e.key === "Escape") { e.preventDefault(); closePalette(); }
    else if (e.key === "ArrowDown" && items.length) { e.preventDefault(); paletteIdx = (paletteIdx + 1) % items.length; renderPaletteList(); }
    else if (e.key === "ArrowUp" && items.length) { e.preventDefault(); paletteIdx = (paletteIdx - 1 + items.length) % items.length; renderPaletteList(); }
    else if (e.key === "Enter" && items[paletteIdx]) { e.preventDefault(); closePalette(); items[paletteIdx].run(); }
    return;
  }
  if (e.key === "Escape") closeLightbox();
});

document.addEventListener("visibilitychange", () => syncSpectrumLifecycle());

(async function boot() {
  updatePhoneClock();
  setInterval(updatePhoneClock, 15000);

  await listen("maca-nav", (e) => selectTab(String(e.payload)));
  await listen("maca-drag-hover", (e) => {
    document.getElementById("drop-overlay").classList.toggle("hidden", !e.payload);
  });
  await listen("maca-toast", (e) => showToast(String(e.payload)));
  await listen("maca-refresh", () => refreshAll(false));

  await refreshAll(false);
  setInterval(() => { if (!document.hidden) refreshAll(false); }, 8000);
  setInterval(() => {
    if (document.hidden || seekingDrag) return;
    if ((mediaState.status || "").toLowerCase() === "playing" && mediaState.length_secs > 0) {
      mediaState.position_secs = Math.min(mediaState.length_secs, (mediaState.position_secs || 0) + 1);
      renderScrubUi();
    }
  }, 1000);
})();

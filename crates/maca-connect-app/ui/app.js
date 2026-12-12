const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const SVG_PLAY = '<svg viewBox="0 0 24 24"><path d="M8 5v14l11-7z"/></svg>';
const SVG_PAUSE = '<svg viewBox="0 0 24 24"><path d="M6 5h4v14H6zm8 0h4v14h-4z"/></svg>';
const SVG_COPY = '<svg viewBox="0 0 24 24"><rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg>';
const SVG_TRASH = '<svg viewBox="0 0 24 24"><polyline points="3 6 5 6 21 6"/><path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/><path d="M10 11v6M14 11v6"/><path d="M9 6V4a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2"/></svg>';

let snap = null;
let currentTab = "files";
let isCompact = false;
let currentTicket = null;
let localWs = null;
let wsRetryTimer = null;
let specWs = null;
let specRetryTimer = null;
let lightboxPath = "";
let lastArtSig = "";
let lastNotifSig = "";
let lastFilesSig = "";
let lastClipSig = "";
let lastDevsSig = "";
let mediaState = { status: "", title: "", artist: "", position_secs: 0, length_secs: 0 };
let scrubDragging = false;
let scrubPreviewSecs = 0;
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
  if (diff < 3600) return `${Math.floor(diff / 60)} min`;
  if (diff < 86400) return `${Math.floor(diff / 3600)} h`;
  return new Date(ts * 1000).toLocaleDateString("es-NI");
}

function detectOtpLocal(text) {
  if (!text) return null;
  const lower = text.toLowerCase();
  const hints = ["código", "codigo", "code", "otp", "pin", "verific", "clave", "token", "seguridad", "acceso"];
  if (!hints.some(k => lower.includes(k))) return null;
  for (const raw of text.split(/[^0-9A-Za-z-]+/)) {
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

/* --- CONTROLES DE VENTANA Y MODO COMPACTO --- */
function winMinimize() { invoke("cmd_win_minimize"); }
function winToggleMax() { if (!isCompact) invoke("cmd_win_toggle_maximize"); }
function hideToTray() { stopSpectrumStream(); invoke("cmd_hide_to_tray"); }
function quitApp() { invoke("cmd_quit_app"); }

function applyCompactUi(flag) {
  isCompact = !!flag;
  document.body.classList.toggle("is-compact", isCompact);
  const btn = document.getElementById("btn-compact");
  if (btn) {
    btn.classList.toggle("active", isCompact);
    btn.title = isCompact ? "Expandir ventana completa" : "Modo rápido compacto";
  }
}

function toggleCompactMode() {
  const next = !isCompact;
  applyCompactUi(next);
  invoke("cmd_set_compact_mode", { compact: next });
}

(function initTitlebar() {
  const tb = document.getElementById("titlebar");
  if (!tb) return;
  tb.addEventListener("mousedown", (e) => {
    if (e.button !== 0) return;
    if (e.target.closest("button, input, nav, .win-controls, .cmd-trigger")) return;
    invoke("cmd_win_start_drag");
  });
  tb.addEventListener("dblclick", (e) => {
    if (isCompact) return;
    if (e.target.closest("button, input, nav, .win-controls, .cmd-trigger")) return;
    winToggleMax();
  });
})();

/* --- NAVEGACIÓN --- */
function selectTab(tab) {
  if (tab === "pair") tab = "devices";
  currentTab = tab;
  if (isCompact) {
    applyCompactUi(false);
    invoke("cmd_set_compact_mode", { compact: false });
  }
  document.querySelectorAll(".tab-btn").forEach(b => b.classList.toggle("active", b.dataset.tab === tab));
  document.querySelectorAll(".pane").forEach(p => p.classList.add("hidden"));
  const target = document.getElementById("pane-" + tab);
  if (target) target.classList.remove("hidden");
  if (tab === "devices" && !currentTicket) loadPairTicket();
}

function applyTheme(t) {
  if (!t || !t.primary) return;
  document.documentElement.style.setProperty("--accent", t.primary);
}

/* --- WEBSOCKET LOCAL --- */
function connectLocalWs(port) {
  if (localWs && (localWs.readyState === WebSocket.OPEN || localWs.readyState === WebSocket.CONNECTING)) return;
  const diagWs = document.getElementById("diag-ws");
  try {
    localWs = new WebSocket(`ws://127.0.0.1:${port}/local/ws`);
    localWs.onopen = () => {
      if (diagWs) diagWs.textContent = "Eventos en vivo";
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
      if (diagWs) diagWs.textContent = "Reconectando...";
      localWs = null;
      clearTimeout(wsRetryTimer);
      wsRetryTimer = setTimeout(() => {
        if (snap && snap.daemon_port) connectLocalWs(snap.daemon_port);
      }, 2400);
    };
  } catch (_) {}
}

/* --- ESPECTRO FINO 24 BANDAS (0% CPU EN REPOSO) --- */
function drawSpectrum(bands) {
  const c = document.getElementById("desktop-spectrum");
  if (!c) return;
  const ctx = c.getContext("2d");
  const w = c.width, h = c.height;
  ctx.clearRect(0, 0, w, h);

  const accent = getComputedStyle(document.documentElement).getPropertyValue("--accent").trim() || "#7aa2f7";
  const count = bands.length;
  const gap = 4;
  const barW = Math.max(2, (w - gap * (count - 1)) / count);

  for (let i = 0; i < count; i++) {
    const norm = (bands[i] || 0) / 255;
    const bh = Math.max(2, norm * (h - 2));
    const x = i * (barW + gap);
    const y = h - bh;
    ctx.fillStyle = norm > 0.08 ? accent : "rgba(255, 255, 255, 0.12)";
    ctx.globalAlpha = norm > 0.08 ? (0.38 + norm * 0.62) : 1;
    ctx.beginPath();
    if (ctx.roundRect) ctx.roundRect(x, y, barW, bh, 1.5);
    else ctx.rect(x, y, barW, bh);
    ctx.fill();
  }
  ctx.globalAlpha = 1;
}

function syncSpectrumLifecycle() {
  const want = !!(snap && snap.daemon_online && !document.hidden);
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
      drawSpectrum(new Uint8Array(ev.data));
    };
    specWs.onclose = () => {
      specWs = null;
      drawSpectrum(new Uint8Array(24));
      clearTimeout(specRetryTimer);
      if (snap && snap.daemon_online && !document.hidden) {
        specRetryTimer = setTimeout(startSpectrumStream, 3000);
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
  drawSpectrum(new Uint8Array(24));
}

/* --- SLIDER DE PROGRESO A MEDIDA (NO NATIVO HTML) --- */
function updateScrubVisual(pos, len) {
  const pct = len > 0 ? Math.max(0, Math.min(100, (pos / len) * 100)) : 0;
  document.getElementById("scrub-fill").style.width = `${pct.toFixed(2)}%`;
  document.getElementById("scrub-thumb").style.left = `${pct.toFixed(2)}%`;
  document.getElementById("seek-cur").textContent = fmtSecs(pos);
  document.getElementById("seek-len").textContent = fmtSecs(len);
}

(function initCustomScrub() {
  const track = document.getElementById("scrub-track");
  if (!track) return;

  function calcSecs(clientX) {
    const r = track.getBoundingClientRect();
    const ratio = r.width > 0 ? Math.max(0, Math.min(1, (clientX - r.left) / r.width)) : 0;
    return ratio * Math.max(0, mediaState.length_secs || 0);
  }

  track.addEventListener("pointerdown", (e) => {
    if (!mediaState.length_secs || mediaState.length_secs <= 0) return;
    scrubDragging = true;
    track.classList.add("dragging");
    track.setPointerCapture(e.pointerId);
    scrubPreviewSecs = calcSecs(e.clientX);
    updateScrubVisual(scrubPreviewSecs, mediaState.length_secs);
  });

  track.addEventListener("pointermove", (e) => {
    if (!scrubDragging) return;
    scrubPreviewSecs = calcSecs(e.clientX);
    updateScrubVisual(scrubPreviewSecs, mediaState.length_secs);
  });

  async function commit(e) {
    if (!scrubDragging) return;
    scrubDragging = false;
    track.classList.remove("dragging");
    try { track.releasePointerCapture(e.pointerId); } catch (_) {}
    mediaState.position_secs = scrubPreviewSecs;
    updateScrubVisual(scrubPreviewSecs, mediaState.length_secs);
    try {
      await invoke("cmd_media_seek", { positionSecs: scrubPreviewSecs });
    } catch (_) {}
  }

  track.addEventListener("pointerup", commit);
  track.addEventListener("pointercancel", commit);
})();

/* --- RENDERIZADO DIFERENCIAL --- */
function renderDeviceColumn() {
  const nameEl = document.getElementById("phone-name");
  const dotEl = document.getElementById("phone-dot");
  const subEl = document.getElementById("phone-sub");
  const batFill = document.getElementById("phone-bat-fill");
  const batTxt = document.getElementById("phone-bat-txt");
  const mirrorBtn = document.getElementById("btn-mirror");
  const mirrorLbl = document.getElementById("mirror-lbl");

  if (!snap || !snap.daemon_online || !snap.status) {
    nameEl.textContent = "Sin conexión";
    dotEl.className = "dot off";
    subEl.textContent = "Servicio detenido";
    batFill.style.width = "0%";
    batTxt.textContent = "—";
    mirrorBtn.classList.remove("ready");
    mirrorLbl.textContent = "Pantalla";
    return;
  }

  const st = snap.status;
  const primaryDev = st.devices && st.devices[0];
  const tel = snap.telemetry && snap.telemetry[0];

  if (primaryDev) {
    nameEl.textContent = tel ? tel.device_name : primaryDev.name;
    dotEl.className = "dot";
    subEl.textContent = st.paired_count > 1 ? `${st.paired_count} enlazados · Wi-Fi` : "Conectado · Wi-Fi local";
  } else {
    nameEl.textContent = "Sin teléfono";
    dotEl.className = "dot warn";
    subEl.textContent = "Listo para emparejar";
  }

  if (tel && tel.battery_percent != null) {
    batFill.style.width = `${tel.battery_percent}%`;
    batTxt.textContent = `${tel.battery_percent}%${tel.charging ? " · Cargando" : ""}`;
  } else {
    batFill.style.width = primaryDev ? "100%" : "0%";
    batTxt.textContent = primaryDev ? "Wi-Fi activo" : "—";
  }

  // Estado espejo scrcpy
  const scr = snap.scrcpy || {};
  mirrorBtn.classList.toggle("ready", !!(scr.scrcpy_installed && scr.device_connected));
  if (scr.scrcpy_installed && scr.device_connected) {
    mirrorLbl.textContent = "Espejo listo";
    mirrorBtn.title = `Abrir pantalla de ${scr.device_label}`;
  } else if (!scr.scrcpy_installed) {
    mirrorLbl.textContent = "Pantalla";
    mirrorBtn.title = "Instala scrcpy para controlar la pantalla del teléfono";
  } else {
    mirrorLbl.textContent = "Pantalla";
    mirrorBtn.title = "Conecta tu teléfono por USB o ADB Wi-Fi para ver su pantalla";
  }

  // Diagnóstico discreto en pestaña Dispositivos
  const dNet = document.getElementById("diag-net");
  const dVer = document.getElementById("diag-ver");
  if (dNet) dNet.textContent = `${st.host_name} · http://${st.lan_ip}:${st.port}${st.mdns_active ? " · mDNS" : ""}`;
  if (dVer) dVer.textContent = `Maca Connect v${st.version}`;
}

function applyMediaToUi(m) {
  if (!m) return;
  mediaState = Object.assign({}, mediaState, m);
  const playing = (m.status || "").toLowerCase() === "playing";
  document.getElementById("media-title").textContent = m.title || "Sin reproducción";
  document.getElementById("media-artist").textContent = m.artist || "Audio del PC";
  document.getElementById("media-play-btn").innerHTML = playing ? SVG_PAUSE : SVG_PLAY;

  const cover = document.getElementById("media-cover");
  const fb = document.getElementById("media-fallback");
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
    } else {
      cover.style.display = "none";
      fb.style.display = "block";
    }
  }
  if (!scrubDragging) {
    updateScrubVisual(mediaState.position_secs || 0, mediaState.length_secs || 0);
  }
}

function renderNotifications() {
  const items = (snap && snap.notifications) || [];
  const sig = JSON.stringify(items);
  if (sig === lastNotifSig) return;
  lastNotifSig = sig;

  document.getElementById("notif-count").textContent = String(items.length);
  document.getElementById("btn-clear-notifs").classList.toggle("hidden", items.length === 0);

  const list = document.getElementById("notif-list");
  list.innerHTML = "";
  if (!items.length) {
    list.innerHTML = `<div class="quiet-note">Sin notificaciones recientes. Cuando lleguen mensajes o códigos de verificación a tu teléfono, aparecerán aquí automáticamente.</div>`;
    return;
  }

  for (const n of items) {
    const card = document.createElement("div");
    card.className = "notif-card";
    const otp = detectOtpLocal(`${n.title || ""} ${n.body || ""}`);
    card.innerHTML = `<div class="notif-ic"></div><div class="notif-body"><div class="notif-top"><span class="notif-app"></span><span></span></div><div class="notif-title"></div><div class="notif-txt"></div></div>`;
    card.querySelector(".notif-ic").textContent = (n.app_name || "T").trim().charAt(0).toUpperCase();
    card.querySelector(".notif-app").textContent = n.app_name || "Teléfono";
    card.querySelector(".notif-top span:last-child").textContent = fmtRelTime(n.timestamp);
    card.querySelector(".notif-title").textContent = n.title || "";
    card.querySelector(".notif-txt").textContent = n.body || "";
    if (otp) {
      const btn = document.createElement("button");
      btn.className = "otp-btn";
      btn.textContent = `Copiar código ${otp}`;
      btn.onclick = async () => {
        await invoke("cmd_set_clipboard", { text: otp });
        showToast(`Código ${otp} copiado`);
      };
      card.querySelector(".notif-body").appendChild(btn);
    }
    list.appendChild(card);
  }
}

function renderFiles() {
  const files = (snap && snap.files) || { shared: [], incoming: [] };
  const sig = JSON.stringify(files);
  if (sig === lastFilesSig) return;
  lastFilesSig = sig;

  const shared = files.shared || [];
  const incoming = files.incoming || [];
  const photos = incoming.filter(f => f.is_image);
  const others = incoming.filter(f => !f.is_image);
  document.getElementById("cnt-files").textContent = String(incoming.length + shared.length);

  // Compartidos hacia el teléfono
  const sharedWrap = document.getElementById("shared-wrap");
  const sharedList = document.getElementById("shared-list");
  sharedWrap.classList.toggle("hidden", shared.length === 0);
  sharedList.innerHTML = "";
  for (const f of shared) {
    const row = document.createElement("div");
    row.className = "row-item";
    row.innerHTML = `<div class="row-main"><div class="row-title"></div><div class="row-meta"></div></div><div class="row-acts"><button class="btn danger xs">Quitar</button></div>`;
    row.querySelector(".row-title").textContent = f.name;
    row.querySelector(".row-meta").textContent = `${fmtBytes(f.size_bytes)} · Disponible en tu teléfono`;
    row.querySelector("button").onclick = () => unshareFile(f.name);
    sharedList.appendChild(row);
  }

  // Galería principal de fotos recibidas
  const port = (snap && snap.daemon_port) || 47291;
  const grid = document.getElementById("photo-grid");
  grid.innerHTML = "";
  if (!photos.length) {
    grid.style.display = "block";
    grid.innerHTML = `<div class="quiet-note" style="margin:0;">Las fotos que envíes desde tu teléfono aparecerán aquí con vista previa y copia directa al portapapeles.</div>`;
  } else {
    grid.style.display = "grid";
    for (const p of photos) {
      const url = `http://127.0.0.1:${port}/local/incoming/raw/${encodeURIComponent(p.name)}`;
      const tile = document.createElement("div");
      tile.className = "photo-tile";
      tile.innerHTML = `
        <img loading="lazy" alt="">
        <div class="photo-tools">
          <button class="photo-tool-btn copy" title="Copiar imagen (Ctrl+V)">${SVG_COPY}</button>
          <button class="photo-tool-btn del" title="Eliminar archivo">${SVG_TRASH}</button>
        </div>
        <div class="photo-cap"></div>`;
      const img = tile.querySelector("img");
      img.src = url;
      img.alt = p.name;
      tile.querySelector(".photo-cap").textContent = p.name;
      tile.querySelector(".copy").onclick = (e) => { e.stopPropagation(); copyImageToClipboard(p.path); };
      tile.querySelector(".del").onclick = (e) => { e.stopPropagation(); deleteIncomingFile(p.name); };
      tile.onclick = () => openLightbox(url, p.name, p.path);
      grid.appendChild(tile);
    }
  }

  // Mini tira de 4 fotos para Modo Compacto (Quick Popover)
  const cPhotos = document.getElementById("compact-photos");
  cPhotos.innerHTML = "";
  cPhotos.classList.toggle("hidden", photos.length === 0);
  for (const p of photos.slice(0, 4)) {
    const url = `http://127.0.0.1:${port}/local/incoming/raw/${encodeURIComponent(p.name)}`;
    const box = document.createElement("div");
    box.className = "compact-photo";
    box.title = `${p.name} (clic para copiar imagen)`;
    box.innerHTML = `<img loading="lazy" alt="">`;
    box.querySelector("img").src = url;
    box.onclick = () => copyImageToClipboard(p.path);
    cPhotos.appendChild(box);
  }

  // Otros archivos recibidos
  const othersWrap = document.getElementById("others-wrap");
  const otherList = document.getElementById("incoming-other-list");
  othersWrap.classList.toggle("hidden", others.length === 0);
  otherList.innerHTML = "";
  for (const f of others) {
    const row = document.createElement("div");
    row.className = "row-item";
    row.innerHTML = `<div class="row-main"><div class="row-title"></div><div class="row-meta"></div></div><div class="row-acts"><button class="btn xs open">Abrir</button><button class="btn danger xs del">Borrar</button></div>`;
    row.querySelector(".row-title").textContent = f.name;
    row.querySelector(".row-meta").textContent = fmtBytes(f.size_bytes);
    row.querySelector(".open").onclick = () => invoke("cmd_open_file", { path: f.path });
    row.querySelector(".del").onclick = () => deleteIncomingFile(f.name);
    otherList.appendChild(row);
  }
}

function renderClipboard() {
  const items = (snap && snap.clipboard) || [];
  const sig = JSON.stringify(items);
  if (sig === lastClipSig) return;
  lastClipSig = sig;

  // Botón rápido en modo compacto
  const cClip = document.getElementById("compact-clip");
  if (items.length) {
    cClip.classList.remove("hidden");
    cClip.textContent = `Portapapeles: ${items[0].text.replace(/\s+/g, " ").slice(0, 52)}`;
  } else {
    cClip.classList.add("hidden");
  }

  const list = document.getElementById("clip-list");
  list.innerHTML = "";
  if (!items.length) {
    list.innerHTML = `<div class="row-item"><div class="row-meta">El historial está vacío. Copia texto en tu PC o teléfono para sincronizarlo.</div></div>`;
    return;
  }

  for (const c of items) {
    const otp = detectOtpLocal(c.text);
    const row = document.createElement("div");
    row.className = "row-item";
    row.innerHTML = `<div class="row-main"><div><span class="clip-tag"></span></div><div class="clip-txt selectable"></div></div><div class="row-acts"><button class="btn xs copy">Copiar</button></div>`;
    row.querySelector(".clip-tag").textContent = c.source === "pc" ? "PC" : "Teléfono";
    row.querySelector(".clip-txt").textContent = c.text;
    row.querySelector(".copy").onclick = async () => {
      await invoke("cmd_set_clipboard", { text: c.text });
      showToast("Copiado al portapapeles");
    };
    if (otp) {
      const ob = document.createElement("button");
      ob.className = "btn accent xs";
      ob.textContent = otp;
      ob.title = `Copiar código ${otp}`;
      ob.onclick = async () => {
        await invoke("cmd_set_clipboard", { text: otp });
        showToast(`Código ${otp} copiado`);
      };
      row.querySelector(".row-acts").prepend(ob);
    }
    list.appendChild(row);
  }
}

function renderDevices() {
  const devs = (snap && snap.status && snap.status.devices) || [];
  const sig = JSON.stringify(devs);
  if (sig === lastDevsSig) return;
  lastDevsSig = sig;

  document.getElementById("cnt-devs").textContent = String(devs.length);
  const list = document.getElementById("devices-list");
  list.innerHTML = "";
  if (!devs.length) {
    list.innerHTML = `<div class="row-item"><div class="row-meta">Ningún teléfono enlazado todavía. Escanea el código QR de arriba.</div></div>`;
    return;
  }

  for (const d of devs) {
    const row = document.createElement("div");
    row.className = "row-item";
    row.innerHTML = `<div class="row-main"><div class="row-title"></div><div class="row-meta"></div></div><div class="row-acts"><button class="btn danger xs">Desvincular</button></div>`;
    row.querySelector(".row-title").textContent = d.name;
    row.querySelector(".row-meta").textContent = `Enlazado hace ${fmtRelTime(d.paired_at)}`;
    row.querySelector("button").onclick = () => revokeDevice(d.id, d.name);
    list.appendChild(row);
  }
}

async function refreshAll(manual) {
  try {
    snap = await invoke("cmd_snapshot");
    applyTheme(snap.theme);
    if (typeof snap.compact_mode === "boolean" && snap.compact_mode !== isCompact && !window._booted) {
      applyCompactUi(snap.compact_mode);
    }
    window._booted = true;

    const off = document.getElementById("offline-banner");
    off.classList.toggle("hidden", snap.daemon_online);
    if (!snap.daemon_online && snap.error) {
      document.getElementById("offline-msg").textContent = snap.error;
    }

    renderDeviceColumn();
    if (snap.media) applyMediaToUi(snap.media);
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
    if (manual) showToast("Actualizado");
  } catch (e) {
    showToast("Error: " + e);
  }
}

/* --- ACCIONES --- */
async function launchMirror() {
  try {
    const label = await invoke("cmd_launch_scrcpy");
    showToast(`Abriendo pantalla de ${label}`);
  } catch (e) {
    showToast(String(e));
  }
}

async function loadPairTicket() {
  const frame = document.getElementById("qr-frame");
  frame.innerHTML = `<span style="color:#52525b;font-size:11.5px;">Generando QR...</span>`;
  try {
    currentTicket = await invoke("cmd_create_pair");
    document.getElementById("pair-pin").textContent = currentTicket.pin;
    document.getElementById("pair-url").textContent = currentTicket.url;
    if (currentTicket.qr_svg) {
      const img = document.createElement("img");
      img.alt = "Código QR";
      img.src = "data:image/svg+xml;charset=utf-8," + encodeURIComponent(currentTicket.qr_svg);
      frame.innerHTML = "";
      frame.appendChild(img);
    }
  } catch (e) {
    frame.innerHTML = `<span style="color:#dc2626;font-size:11.5px;text-align:center;">${e}</span>`;
  }
}

async function copyPairUrl() {
  if (!currentTicket) return;
  await invoke("cmd_set_clipboard", { text: currentTicket.url });
  showToast("Enlace copiado");
}

async function copyPairPin() {
  if (!currentTicket) return;
  await invoke("cmd_set_clipboard", { text: currentTicket.pin });
  showToast("PIN copiado");
}

async function copyLatestClip() {
  const items = (snap && snap.clipboard) || [];
  if (!items.length) return;
  await invoke("cmd_set_clipboard", { text: items[0].text });
  showToast("Portapapeles copiado");
}

async function copyImageToClipboard(path) {
  try {
    await invoke("cmd_copy_image_clipboard", { path });
    showToast("Imagen copiada (lista para Ctrl+V)");
  } catch (e) { showToast(String(e)); }
}

async function deleteIncomingFile(name) {
  try {
    await invoke("cmd_delete_incoming_file", { name });
    showToast(`Eliminado: ${name}`);
    await refreshAll(false);
  } catch (e) { showToast(String(e)); }
}

async function pickAndShare() {
  try {
    const n = await invoke("cmd_pick_and_share");
    if (n > 0) {
      showToast(`${n} archivo(s) listos en tu teléfono`);
      await refreshAll(false);
    }
  } catch (e) { showToast(String(e)); }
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
    setTimeout(() => refreshAll(false), 220);
  } catch (_) {}
}

async function startDaemon() {
  const ok = await invoke("cmd_start_daemon");
  showToast(ok ? "Servicio iniciado" : "No se pudo iniciar");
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
  { label: "Abrir pantalla del teléfono (scrcpy)", hint: "Espejo", run: () => launchMirror() },
  { label: "Alternar modo rápido compacto", hint: "Vista", run: () => toggleCompactMode() },
  { label: "Mostrar código QR de emparejamiento", hint: "Dispositivos", run: () => { selectTab("devices"); loadPairTicket(); } },
  { label: "Abrir carpeta Descargas/MacaConnect", hint: "Archivos", run: () => openDownloads() },
  { label: "Ver Fotos y Archivos", hint: "Pestaña", run: () => selectTab("files") },
  { label: "Ver Portapapeles vivo", hint: "Pestaña", run: () => selectTab("clipboard") },
  { label: "Reproducir / Pausar audio", hint: "Multimedia", run: () => mediaAction("play-pause") },
  { label: "Siguiente pista", hint: "Multimedia", run: () => mediaAction("next") },
  { label: "Pista anterior", hint: "Multimedia", run: () => mediaAction("previous") },
  { label: "Limpiar notificaciones", hint: "Avisos", run: () => clearNotifications() },
  { label: "Ocultar ventana en la bandeja", hint: "Ventana", run: () => hideToTray() },
];

function filteredPalette() {
  const q = (document.getElementById("palette-input").value || "").trim().toLowerCase();
  if (!q) return PALETTE_COMMANDS;
  return PALETTE_COMMANDS.filter(c =>
    c.label.toLowerCase().includes(q) || c.hint.toLowerCase().includes(q)
  );
}

function renderPaletteList() {
  const list = document.getElementById("palette-list");
  const items = filteredPalette();
  if (paletteIdx >= items.length) paletteIdx = 0;
  list.innerHTML = "";
  if (!items.length) {
    list.innerHTML = `<div style="padding:12px;text-align:center;color:var(--t4);font-size:12px;">Sin coincidencias</div>`;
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
  document.getElementById("palette").classList.remove("hidden");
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
  const palOpen = !document.getElementById("palette").classList.contains("hidden");
  if (palOpen) {
    const items = filteredPalette();
    if (e.key === "Escape") { e.preventDefault(); closePalette(); }
    else if (e.key === "ArrowDown" && items.length) { e.preventDefault(); paletteIdx = (paletteIdx + 1) % items.length; renderPaletteList(); }
    else if (e.key === "ArrowUp" && items.length) { e.preventDefault(); paletteIdx = (paletteIdx - 1 + items.length) % items.length; renderPaletteList(); }
    else if (e.key === "Enter" && items[paletteIdx]) { e.preventDefault(); closePalette(); items[paletteIdx].run(); }
    return;
  }
  if (e.key === "Escape") {
    if (!document.getElementById("lightbox").classList.contains("hidden")) closeLightbox();
    else if (isCompact) hideToTray();
  }
});

document.addEventListener("visibilitychange", () => syncSpectrumLifecycle());

(async function boot() {
  updatePhoneClock();
  setInterval(updatePhoneClock, 15000);

  await listen("maca-nav", (e) => selectTab(String(e.payload)));
  await listen("maca-compact", (e) => applyCompactUi(!!e.payload));
  await listen("maca-drag-hover", (e) => {
    document.getElementById("drop-overlay").classList.toggle("hidden", !e.payload);
  });
  await listen("maca-toast", (e) => showToast(String(e.payload)));
  await listen("maca-refresh", () => refreshAll(false));

  await refreshAll(false);
  setInterval(() => { if (!document.hidden) refreshAll(false); }, 8000);
  setInterval(() => {
    if (document.hidden || scrubDragging) return;
    if ((mediaState.status || "").toLowerCase() === "playing" && mediaState.length_secs > 0) {
      mediaState.position_secs = Math.min(mediaState.length_secs, (mediaState.position_secs || 0) + 1);
      updateScrubVisual(mediaState.position_secs, mediaState.length_secs);
    }
  }, 1000);
})();

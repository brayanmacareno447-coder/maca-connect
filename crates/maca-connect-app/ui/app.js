const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const SVG_PLAY = '<svg viewBox="0 0 24 24"><path d="M8 5v14l11-7z"/></svg>';
const SVG_PAUSE = '<svg viewBox="0 0 24 24"><path d="M6 5h4v14H6zm8 0h4v14h-4z"/></svg>';
const SVG_VOL_ON = '<svg viewBox="0 0 24 24"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/></svg>';
const SVG_VOL_OFF = '<svg viewBox="0 0 24 24"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><line x1="23" y1="9" x2="17" y2="15"/><line x1="17" y1="9" x2="23" y2="15"/></svg>';
const SVG_COPY = '<svg viewBox="0 0 24 24"><rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg>';
const SVG_TRASH = '<svg viewBox="0 0 24 24"><polyline points="3 6 5 6 21 6"/><path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/><path d="M10 11v6M14 11v6"/><path d="M9 6V4a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2"/></svg>';

let snap = null;
let currentTab = "files";
let isCompact = false;
let dialMode = "vol";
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
let lastSpectrumBands = new Uint8Array(24);
let volumeState = { percent: 50, muted: false, available: false };
let mediaState = { status: "", title: "", artist: "", position_secs: 0, length_secs: 0 };
let dialDragging = false;
let windowFocused = true;
let lastSpecDrawTs = 0;
let specRafPending = false;
let volThrottleTimer = null;
let pendingVol = null;
let installState = { running: false, stage: "", message: "" };
let islandAutoCloseTimer = null;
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

function updateOledClock() {
  const now = new Date();
  const el = document.getElementById("oled-clock");
  if (el) {
    el.textContent = `${String(now.getHours()).padStart(2, "0")}:${String(now.getMinutes()).padStart(2, "0")}`;
  }
}

function setOledTicker(text, tag) {
  const t = document.getElementById("oled-ticker");
  const g = document.getElementById("oled-tag");
  if (t && text) t.textContent = text;
  if (g && tag) g.textContent = tag;
}

/* --- VENTANA SIN BORDES Y MODO COMPACTO --- */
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
    btn.title = isCompact ? "Expandir Optical Deck" : "Modo rápido compacto";
  }
  if (!isCompact) requestAnimationFrame(updateTabSpring);
}

function toggleCompactMode() {
  const next = !isCompact;
  applyCompactUi(next);
  invoke("cmd_set_compact_mode", { compact: next });
}

(function initDragChrome() {
  const dragPill = document.getElementById("drag-pill");
  if (dragPill) {
    dragPill.addEventListener("mousedown", (e) => {
      if (e.button !== 0) return;
      invoke("cmd_win_start_drag");
    });
    dragPill.addEventListener("dblclick", () => {
      if (!isCompact) winToggleMax();
    });
  }
})();

/* --- ISLA ÓPTICA: RESORTE DE PESTAÑAS + BANDEJA EXPANSIVA --- */
function updateTabSpring() {
  const spring = document.getElementById("tab-spring");
  const active = document.querySelector(".tab-btn.active");
  if (!spring || !active || isCompact) return;
  spring.style.width = `${active.offsetWidth}px`;
  spring.style.transform = `translateX(${active.offsetLeft}px)`;
}

function openIsland({ title, sub, led = "warn", progress = null, actions = [], autoCloseMs = 0 }) {
  clearTimeout(islandAutoCloseTimer);
  if (isCompact) {
    applyCompactUi(false);
    invoke("cmd_set_compact_mode", { compact: false });
  }
  const island = document.getElementById("optical-island");
  document.getElementById("island-title").textContent = title || "Maca Optical Deck";
  document.getElementById("island-sub").textContent = sub || "";

  const ledEl = document.getElementById("island-led");
  ledEl.className = "key-led " + led;

  const bar = document.getElementById("island-bar");
  const fill = document.getElementById("island-bar-fill");
  if (typeof progress === "number") {
    bar.classList.remove("hidden");
    fill.style.width = `${Math.max(4, Math.min(100, progress))}%`;
  } else {
    bar.classList.add("hidden");
  }

  const acts = document.getElementById("island-actions");
  acts.innerHTML = "";
  for (const a of actions) {
    const b = document.createElement("button");
    b.className = "btn xs " + (a.variant || "");
    b.textContent = a.label;
    if (a.disabled) b.disabled = true;
    b.onclick = a.onClick;
    acts.appendChild(b);
  }
  acts.classList.toggle("hidden", actions.length === 0);

  island.classList.add("expanded");
  if (autoCloseMs > 0) {
    islandAutoCloseTimer = setTimeout(() => {
      if (!installState.running) closeIsland();
    }, autoCloseMs);
  }
}

function closeIsland() {
  clearTimeout(islandAutoCloseTimer);
  document.getElementById("optical-island").classList.remove("expanded");
}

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
  requestAnimationFrame(updateTabSpring);
  if (tab === "devices" && !currentTicket) loadPairTicket();
}

function applyTheme(t) {
  if (!t || !t.primary) return;
  document.documentElement.style.setProperty("--accent", t.primary);
}

/* --- DIAL ÓPTICO ROTATORIO (VOLUMEN / PISTA) + ESPECTRO RADIAL 24 SEGMENTOS --- */
function valueToDialDeg(ratio) {
  const r = Math.max(0, Math.min(1, ratio));
  return -135 + r * 270;
}

function renderDialVisual() {
  const knob = document.getElementById("rotary-knob");
  const readout = document.getElementById("dial-readout");
  const sub = document.getElementById("dial-sub");
  const modeLbl = document.getElementById("dial-mode-lbl");
  const muteBtn = document.getElementById("btn-mute");

  document.getElementById("mode-vol").classList.toggle("active", dialMode === "vol");
  document.getElementById("mode-seek").classList.toggle("active", dialMode === "seek");

  if (muteBtn) {
    muteBtn.classList.toggle("muted-key", !!volumeState.muted);
    muteBtn.innerHTML = volumeState.muted ? SVG_VOL_OFF : SVG_VOL_ON;
  }

  let ratio = 0;
  if (dialMode === "vol") {
    ratio = (volumeState.percent || 0) / 100;
    modeLbl.textContent = volumeState.muted ? "CONTROL · SILENCIO" : "CONTROL · VOLUMEN";
    readout.textContent = volumeState.muted ? "MUTE" : `${volumeState.percent}%`;
    sub.textContent = "AUDIO PC";
  } else {
    const len = Math.max(0, mediaState.length_secs || 0);
    const pos = Math.max(0, Math.min(len || 0, mediaState.position_secs || 0));
    ratio = len > 0 ? pos / len : 0;
    modeLbl.textContent = "CONTROL · PISTA";
    readout.textContent = fmtSecs(pos);
    sub.textContent = len > 0 ? `DE ${fmtSecs(len)}` : "SIN PISTA";
  }

  if (knob) {
    knob.style.setProperty("--dial-deg", `${valueToDialDeg(ratio).toFixed(1)}deg`);
  }
  drawRadialSpectrum(lastSpectrumBands);
}

function setDialMode(mode) {
  dialMode = mode === "seek" ? "seek" : "vol";
  renderDialVisual();
}

function queueVolumeCommit(pct) {
  const clamped = Math.max(0, Math.min(100, Math.round(pct)));
  volumeState.percent = clamped;
  volumeState.muted = false;
  pendingVol = clamped;
  renderDialVisual();
  setOledTicker(`VOLUMEN DEL SISTEMA · ${clamped}%`, "VOL");

  if (!volThrottleTimer) {
    volThrottleTimer = setTimeout(async () => {
      volThrottleTimer = null;
      if (pendingVol === null) return;
      const target = pendingVol;
      pendingVol = null;
      try {
        volumeState = await invoke("cmd_set_volume", { percent: target });
        renderDialVisual();
      } catch (_) {}
    }, 55);
  }
}

async function toggleMute() {
  try {
    volumeState = await invoke("cmd_toggle_mute");
    renderDialVisual();
    setOledTicker(volumeState.muted ? "AUDIO SILENCIADO" : `AUDIO ACTIVO · ${volumeState.percent}%`, "VOL");
  } catch (e) { showToast(String(e)); }
}

(function initRotaryKnob() {
  const knob = document.getElementById("rotary-knob");
  if (!knob) return;

  function ratioFromPointer(e) {
    const r = knob.getBoundingClientRect();
    const cx = r.left + r.width / 2;
    const cy = r.top + r.height / 2;
    let deg = Math.atan2(e.clientY - cy, e.clientX - cx) * (180 / Math.PI) + 90;
    if (deg > 180) deg -= 360;
    const clamped = Math.max(-135, Math.min(135, deg));
    return (clamped + 135) / 270;
  }

  knob.addEventListener("pointerdown", (e) => {
    if (e.button !== 0) return;
    dialDragging = true;
    knob.setPointerCapture(e.pointerId);
    const ratio = ratioFromPointer(e);
    if (dialMode === "vol") {
      queueVolumeCommit(ratio * 100);
    } else if (mediaState.length_secs > 0) {
      mediaState.position_secs = ratio * mediaState.length_secs;
      renderDialVisual();
    }
  });

  knob.addEventListener("pointermove", (e) => {
    if (!dialDragging) return;
    const ratio = ratioFromPointer(e);
    if (dialMode === "vol") {
      queueVolumeCommit(ratio * 100);
    } else if (mediaState.length_secs > 0) {
      mediaState.position_secs = ratio * mediaState.length_secs;
      renderDialVisual();
    }
  });

  async function finishDrag(e) {
    if (!dialDragging) return;
    dialDragging = false;
    try { knob.releasePointerCapture(e.pointerId); } catch (_) {}
    if (dialMode === "seek" && mediaState.length_secs > 0) {
      try {
        await invoke("cmd_media_seek", { positionSecs: mediaState.position_secs });
      } catch (_) {}
    }
  }

  knob.addEventListener("pointerup", finishDrag);
  knob.addEventListener("pointercancel", finishDrag);

  knob.addEventListener("wheel", (e) => {
    e.preventDefault();
    const step = e.deltaY < 0 ? 1 : -1;
    if (dialMode === "vol") {
      queueVolumeCommit((volumeState.percent || 0) + step * 4);
    } else if (mediaState.length_secs > 0) {
      const next = Math.max(0, Math.min(mediaState.length_secs, (mediaState.position_secs || 0) + step * 5));
      mediaState.position_secs = next;
      renderDialVisual();
      invoke("cmd_media_seek", { positionSecs: next }).catch(() => {});
    }
  }, { passive: false });

  knob.addEventListener("dblclick", () => {
    if (dialMode === "vol") toggleMute();
    else mediaAction("play-pause");
  });
})();

function drawRadialSpectrum(bands) {
  const c = document.getElementById("radial-spectrum");
  if (!c) return;
  const ctx = c.getContext("2d");
  const w = c.width, h = c.height;
  const cx = w / 2, cy = h / 2;
  ctx.clearRect(0, 0, w, h);

  const accent = getComputedStyle(document.documentElement).getPropertyValue("--accent").trim() || "#7aa2f7";
  const count = 24;
  const startAngle = (-225 * Math.PI) / 180;
  const sweep = (270 * Math.PI) / 180;
  const activeRatio = dialMode === "vol"
    ? (volumeState.percent || 0) / 100
    : (mediaState.length_secs > 0 ? (mediaState.position_secs || 0) / mediaState.length_secs : 0);

  for (let i = 0; i < count; i++) {
    const frac = i / (count - 1);
    const angle = startAngle + frac * sweep;
    const norm = (bands[i] || 0) / 255;
    const r0 = 76;
    const r1 = r0 + 8 + norm * 16;
    const isFilled = frac <= activeRatio + 0.015;

    const x0 = cx + Math.cos(angle) * r0;
    const y0 = cy + Math.sin(angle) * r0;
    const x1 = cx + Math.cos(angle) * r1;
    const y1 = cy + Math.sin(angle) * r1;
    ctx.lineCap = "round";

    if (norm > 0.08 || isFilled) {
      ctx.beginPath();
      ctx.moveTo(x0, y0);
      ctx.lineTo(x1, y1);
      ctx.lineWidth = 6.2;
      ctx.strokeStyle = accent;
      ctx.globalAlpha = norm > 0.08 ? 0.18 : 0.14;
      ctx.stroke();

      ctx.beginPath();
      ctx.moveTo(x0, y0);
      ctx.lineTo(x1, y1);
      ctx.lineWidth = 3.2;
      ctx.strokeStyle = accent;
      ctx.globalAlpha = norm > 0.08 ? (0.55 + norm * 0.45) : 0.88;
      ctx.stroke();
    } else {
      ctx.beginPath();
      ctx.moveTo(x0, y0);
      ctx.lineTo(x1, y1);
      ctx.lineWidth = 2.5;
      ctx.strokeStyle = "rgba(255, 255, 255, 0.20)";
      ctx.globalAlpha = 1;
      ctx.stroke();
    }
  }
  ctx.globalAlpha = 1;
}

/* --- WEBSOCKET LOCAL + ESPECTRO --- */
function connectLocalWs(port) {
  if (localWs && (localWs.readyState === WebSocket.OPEN || localWs.readyState === WebSocket.CONNECTING)) return;
  const diagWs = document.getElementById("diag-ws");
  try {
    localWs = new WebSocket(`ws://127.0.0.1:${port}/local/ws`);
    localWs.onopen = () => {
      if (diagWs) diagWs.textContent = "EVENTOS EN VIVO";
    };
    localWs.onmessage = (ev) => {
      try {
        const msg = JSON.parse(ev.data);
        if (msg.type === "paired") {
          showToast(`Enlazado con ${msg.device_name}`);
          setOledTicker(`ENLAZADO · ${msg.device_name.toUpperCase()}`, "LIVE");
        } else if (msg.type === "media_updated") {
          applyMediaToUi(msg);
        } else if (msg.type === "phone_notification" && msg.notification) {
          const n = msg.notification;
          const otp = detectOtpLocal(`${n.title || ""} ${n.body || ""}`);
          if (otp) {
            openIsland({
              title: `Código detectado (${n.app_name || "Teléfono"})`,
              sub: `${n.title || ""} ${n.body || ""}`.trim().slice(0, 96),
              led: "ok",
              actions: [
                {
                  label: `Copiar ${otp}`,
                  variant: "primary",
                  onClick: async () => {
                    await invoke("cmd_set_clipboard", { text: otp });
                    showToast(`Código ${otp} copiado`);
                    closeIsland();
                  },
                },
              ],
              autoCloseMs: 9000,
            });
          } else {
            showToast(`${n.app_name}: ${n.title || n.body}`);
          }
        }
      } catch (_) {}
      refreshAll(false);
    };
    localWs.onclose = () => {
      if (diagWs) diagWs.textContent = "RECONECTANDO...";
      localWs = null;
      clearTimeout(wsRetryTimer);
      wsRetryTimer = setTimeout(() => {
        if (snap && snap.daemon_port) connectLocalWs(snap.daemon_port);
      }, 2400);
    };
  } catch (_) {}
}

function syncSpectrumLifecycle() {
  const isPlaying = (mediaState.status || "").toLowerCase() === "playing";
  const want = !!(snap && snap.daemon_online && !document.hidden && windowFocused && isPlaying);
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
      lastSpectrumBands = new Uint8Array(ev.data);
      if (specRafPending) return;
      specRafPending = true;
      requestAnimationFrame((now) => {
        specRafPending = false;
        if (now - lastSpecDrawTs < 48) return;
        lastSpecDrawTs = now;
        drawRadialSpectrum(lastSpectrumBands);
      });
    };
    specWs.onclose = () => {
      specWs = null;
      lastSpectrumBands = new Uint8Array(24);
      const dm = document.getElementById("dial-module");
      if (dm) dm.style.setProperty("--bass", "0");
      drawRadialSpectrum(lastSpectrumBands);
      clearTimeout(specRetryTimer);
      if (snap && snap.daemon_online && !document.hidden && windowFocused && (mediaState.status || '').toLowerCase() === 'playing') {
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
  lastSpectrumBands = new Uint8Array(24);
  drawRadialSpectrum(lastSpectrumBands);
}

/* --- RENDERIZADO OLED + TECLAS DE CRISTAL --- */
function renderOledAndKeycaps() {
  const brandLed = document.getElementById("brand-led");
  const oledLed = document.getElementById("oled-led");
  const oledDev = document.getElementById("oled-device");
  const oledBatTxt = document.getElementById("oled-bat-txt");
  const segs = document.querySelectorAll("#oled-bat-segs .led-seg");
  const mirrorLed = document.getElementById("mirror-led");
  const mirrorLbl = document.getElementById("mirror-lbl");
  const mirrorSub = document.getElementById("mirror-sub");

  if (!snap || !snap.daemon_online || !snap.status) {
    brandLed.className = "brand-led off";
    oledLed.className = "brand-led off";
    oledDev.textContent = "Servicio detenido";
    oledBatTxt.textContent = "OFF";
    segs.forEach(s => { s.className = "led-seg"; });
    setOledTicker("SERVICIO MACA-CONNECTD INACTIVO", "OFF");
    openIsland({
      title: "Servicio de Maca Connect detenido",
      sub: (snap && snap.error) || "Activa el servicio local para conectar con tu teléfono.",
      led: "hot",
      actions: [{ label: "Iniciar servicio", variant: "primary", onClick: () => startDaemon() }],
    });
    return;
  }

  const st = snap.status;
  const primaryDev = st.devices && st.devices[0];
  const tel = snap.telemetry && snap.telemetry[0];

  if (primaryDev) {
    brandLed.className = "brand-led";
    oledLed.className = "brand-led";
    oledDev.textContent = tel ? tel.device_name : primaryDev.name;
    if (!installState.running) {
      setOledTicker(st.paired_count > 1 ? `${st.paired_count} DISPOSITIVOS EN RED LOCAL` : "ENLACE WI-FI SEGURO ACTIVO", "LIVE");
    }
  } else {
    brandLed.className = "brand-led warn";
    oledLed.className = "brand-led warn";
    oledDev.textContent = "Sin teléfono";
    if (!installState.running) {
      setOledTicker("ABRE ENLACE PARA ESCANEAR QR", "WAIT");
    }
  }

  if (tel && tel.battery_percent != null) {
    const lit = Math.round((tel.battery_percent / 100) * segs.length);
    const low = tel.battery_percent <= 20;
    segs.forEach((s, idx) => {
      s.className = "led-seg" + (idx < lit ? (low ? " on low" : " on") : "");
    });
    oledBatTxt.textContent = `${tel.battery_percent}%${tel.charging ? "+" : ""}`;
  } else {
    segs.forEach((s, idx) => {
      s.className = "led-seg" + (primaryDev && idx < 10 ? " on idle-link" : "");
    });
    oledBatTxt.textContent = primaryDev ? "WI-FI" : "IDLE";
  }

  // Estado de la tecla Pantalla (Instalador 1-clic sin terminal)
  const scr = snap.scrcpy || {};
  if (installState.running || snap.mirror_installing) {
    mirrorLed.className = "key-led hot";
    mirrorLbl.textContent = "Instalando...";
    mirrorSub.textContent = "Ver progreso arriba";
  } else if (!scr.scrcpy_installed) {
    mirrorLed.className = "key-led warn";
    mirrorLbl.textContent = "Pantalla";
    mirrorSub.textContent = "Instalar en 1 clic";
  } else if (scr.device_connected) {
    mirrorLed.className = "key-led ok";
    mirrorLbl.textContent = "Espejo listo";
    mirrorSub.textContent = scr.device_label || "Abrir pantalla";
  } else {
    mirrorLed.className = "key-led";
    mirrorLbl.textContent = "Pantalla";
    mirrorSub.textContent = "Conecta USB / ADB";
  }

  const dNet = document.getElementById("diag-net");
  const dVer = document.getElementById("diag-ver");
  if (dNet) dNet.textContent = `${st.host_name.toUpperCase()} · ${st.lan_ip}:${st.port}${st.mdns_active ? " · MDNS" : ""}`;
  if (dVer) dVer.textContent = `MACA OPTICAL DECK v${st.version}`;
}

function applyMediaToUi(m) {
  if (!m) return;
  mediaState = Object.assign({}, mediaState, m);
  const playing = (m.status || "").toLowerCase() === "playing";
  document.getElementById("media-title").textContent = m.title || "Sin reproducción";
  document.getElementById("media-artist").textContent = m.artist || "Gira el dial para ajustar el audio";
  document.getElementById("media-play-btn").innerHTML = playing ? SVG_PAUSE : SVG_PLAY;

  const cover = document.getElementById("media-cover");
  const aura = document.getElementById("dial-aura");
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
      aura.style.backgroundImage = `url("${src}")`;
      aura.style.opacity = "0.95";
    } else {
      cover.style.display = "none";
      aura.style.opacity = "0";
    }
  }
  if (!dialDragging) renderDialVisual();
  syncSpectrumLifecycle();
}

/* --- INSTALADOR EN 1 CLIC SIN TERMINAL (ISLA ÓPTICA) --- */
async function startMirrorInstall() {
  installState = { running: true, stage: "auth", message: "Esperando autorización en Maca OS..." };
  renderOledAndKeycaps();
  setOledTicker("INSTALANDO COMPLEMENTO DE PANTALLA...", "INST");
  openIsland({
    title: "Instalando pantalla del teléfono",
    sub: "Autoriza con tu contraseña de Maca OS en la ventana del sistema.",
    led: "hot",
    progress: 18,
    actions: [{ label: "Instalando...", disabled: true, onClick: () => {} }],
  });
  try {
    await invoke("cmd_install_mirror_deps");
  } catch (e) {
    installState.running = false;
    openIsland({
      title: "No se pudo iniciar la instalación",
      sub: String(e),
      led: "hot",
      actions: [{ label: "Reintentar", variant: "primary", onClick: () => startMirrorInstall() }],
    });
    renderOledAndKeycaps();
  }
}

async function handleMirrorKey() {
  const scr = (snap && snap.scrcpy) || {};
  if (installState.running || (snap && snap.mirror_installing)) {
    openIsland({
      title: "Instalando pantalla del teléfono",
      sub: installState.message || "Descargando scrcpy y herramientas ADB...",
      led: "hot",
      progress: 55,
    });
    return;
  }

  if (!scr.scrcpy_installed) {
    openIsland({
      title: "Complemento de pantalla del teléfono",
      sub: "Instala scrcpy y herramientas ADB en 1 clic sin abrir la terminal.",
      led: "warn",
      actions: [
        { label: "Instalar complemento", variant: "primary", onClick: () => startMirrorInstall() },
      ],
    });
    return;
  }

  if (!scr.device_connected) {
    openIsland({
      title: "Esperando teléfono por USB o ADB",
      sub: "Conecta el cable USB con Depuración USB activada en tu teléfono y vuelve a pulsar.",
      led: "warn",
      actions: [
        {
          label: "Verificar ahora",
          variant: "primary",
          onClick: async () => {
            await refreshAll(false);
            const updated = (snap && snap.scrcpy) || {};
            if (updated.device_connected) {
              closeIsland();
              launchMirror();
            } else {
              showToast("Aún no se detecta el teléfono por ADB");
            }
          },
        },
      ],
    });
    return;
  }

  launchMirror();
}

async function launchMirror() {
  try {
    const label = await invoke("cmd_launch_scrcpy");
    showToast(`Abriendo pantalla de ${label}`);
    setOledTicker(`ESPEJO ACTIVO · ${label.toUpperCase()}`, "SCR");
  } catch (e) {
    showToast(String(e));
  }
}

/* --- RENDERIZADO DIFERENCIAL DE LISTAS --- */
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
    list.innerHTML = `<div class="quiet-note">Sin notificaciones nuevas. Los mensajes y códigos de verificación aparecerán aquí automáticamente.</div>`;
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
      btn.textContent = `Copiar ${otp}`;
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
  requestAnimationFrame(updateTabSpring);

  const sharedWrap = document.getElementById("shared-wrap");
  const sharedList = document.getElementById("shared-list");
  sharedWrap.classList.toggle("hidden", shared.length === 0);
  sharedList.innerHTML = "";
  for (const f of shared) {
    const row = document.createElement("div");
    row.className = "row-item";
    row.innerHTML = `<div class="row-main"><div class="row-title"></div><div class="row-meta"></div></div><div class="row-acts"><button class="btn danger xs">Quitar</button></div>`;
    row.querySelector(".row-title").textContent = f.name;
    row.querySelector(".row-meta").textContent = `${fmtBytes(f.size_bytes)} · Listo en tu teléfono`;
    row.querySelector("button").onclick = () => unshareFile(f.name);
    sharedList.appendChild(row);
  }

  const port = (snap && snap.daemon_port) || 47291;
  const grid = document.getElementById("photo-grid");
  grid.innerHTML = "";
  if (!photos.length) {
    grid.style.display = "block";
    grid.innerHTML = `<div class="quiet-note">Las fotos enviadas desde tu teléfono aparecerán aquí con vista previa y copia al portapapeles.</div>`;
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

  const cPhotos = document.getElementById("compact-photos");
  cPhotos.innerHTML = "";
  cPhotos.classList.toggle("hidden", photos.length === 0);
  for (const p of photos.slice(0, 4)) {
    const url = `http://127.0.0.1:${port}/local/incoming/raw/${encodeURIComponent(p.name)}`;
    const box = document.createElement("div");
    box.className = "compact-photo";
    box.title = `${p.name} (clic para copiar)`;
    box.innerHTML = `<img loading="lazy" alt="">`;
    box.querySelector("img").src = url;
    box.onclick = () => copyImageToClipboard(p.path);
    cPhotos.appendChild(box);
  }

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

  const cClip = document.getElementById("compact-clip");
  if (items.length) {
    cClip.classList.remove("hidden");
    cClip.textContent = `Portapapeles: ${items[0].text.replace(/\s+/g, " ").slice(0, 50)}`;
  } else {
    cClip.classList.add("hidden");
  }

  const list = document.getElementById("clip-list");
  list.innerHTML = "";
  if (!items.length) {
    list.innerHTML = `<div class="row-item"><div class="row-meta">Historial vacío. Copia texto en tu PC o teléfono para verlo aquí.</div></div>`;
    return;
  }

  for (const c of items) {
    const otp = detectOtpLocal(c.text);
    const row = document.createElement("div");
    row.className = "row-item";
    row.innerHTML = `<div class="row-main"><div><span class="clip-tag"></span></div><div class="clip-txt selectable"></div></div><div class="row-acts"><button class="btn xs copy">Copiar</button></div>`;
    row.querySelector(".clip-tag").textContent = c.source === "pc" ? "PC" : "MÓVIL";
    row.querySelector(".clip-txt").textContent = c.text;
    row.querySelector(".copy").onclick = async () => {
      await invoke("cmd_set_clipboard", { text: c.text });
      showToast("Copiado al portapapeles");
    };
    if (otp) {
      const ob = document.createElement("button");
      ob.className = "btn accent xs";
      ob.textContent = otp;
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
  requestAnimationFrame(updateTabSpring);

  const list = document.getElementById("devices-list");
  list.innerHTML = "";
  if (!devs.length) {
    list.innerHTML = `<div class="row-item"><div class="row-meta">Ningún teléfono autorizado todavía. Escanea el código QR de arriba.</div></div>`;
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
    if (snap.volume && snap.volume.available && !dialDragging && pendingVol === null) {
      volumeState = snap.volume;
    }
    if (typeof snap.compact_mode === "boolean" && !window._booted) {
      applyCompactUi(snap.compact_mode);
    }
    window._booted = true;

    renderOledAndKeycaps();
    if (snap.media) applyMediaToUi(snap.media);
    renderDialVisual();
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

/* --- ACCIONES GENERALES --- */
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
    showToast("Imagen copiada (Ctrl+V listo)");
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
  if (ok) closeIsland();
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
  { label: "Abrir o instalar pantalla del teléfono", hint: "Espejo", run: () => handleMirrorKey() },
  { label: "Enviar archivos al teléfono", hint: "Selector", run: () => pickAndShare() },
  { label: "Dial Óptico en modo Volumen", hint: "Audio", run: () => setDialMode("vol") },
  { label: "Dial Óptico en modo Pista", hint: "Audio", run: () => setDialMode("seek") },
  { label: "Silenciar / Reactivar audio del PC", hint: "Audio", run: () => toggleMute() },
  { label: "Alternar modo rápido compacto", hint: "Ventana", run: () => toggleCompactMode() },
  { label: "Mostrar código QR de emparejamiento", hint: "Enlace", run: () => { selectTab("devices"); loadPairTicket(); } },
  { label: "Abrir carpeta Descargas/MacaConnect", hint: "Archivos", run: () => openDownloads() },
  { label: "Reproducir / Pausar música", hint: "Multimedia", run: () => mediaAction("play-pause") },
  { label: "Siguiente pista", hint: "Multimedia", run: () => mediaAction("next") },
  { label: "Pista anterior", hint: "Multimedia", run: () => mediaAction("previous") },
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
    else if (document.getElementById("optical-island").classList.contains("expanded") && !installState.running) closeIsland();
    else if (isCompact) hideToTray();
  }
});

window.addEventListener("resize", () => requestAnimationFrame(updateTabSpring));
document.addEventListener("visibilitychange", () => syncSpectrumLifecycle());

(async function boot() {
  updateOledClock();
  setInterval(updateOledClock, 15000);

  await listen("maca-nav", (e) => selectTab(String(e.payload)));
  await listen("maca-compact", (e) => applyCompactUi(!!e.payload));
  await listen("maca-drag-hover", (e) => {
    document.getElementById("drop-overlay").classList.toggle("hidden", !e.payload);
  });
  await listen("maca-toast", (e) => showToast(String(e.payload)));
  await listen("maca-refresh", () => refreshAll(false));
  await listen("maca-window-active", (e) => {
    windowFocused = !!e.payload;
    syncSpectrumLifecycle();
    if (windowFocused) refreshAll(false);
  });

  await listen("maca-install-progress", (e) => {
    const p = e.payload || {};
    installState = { running: !!p.running, stage: p.stage || "", message: p.message || "" };
    const pctMap = { auth: 20, sync: 42, download: 66, verify: 82, install: 92, done: 100 };
    const pct = pctMap[p.stage] || 50;

    if (p.running) {
      setOledTicker((p.message || "INSTALANDO...").toUpperCase(), "INST");
      openIsland({
        title: "Instalando pantalla del teléfono",
        sub: p.message || "Procesando paquetes en Maca OS...",
        led: "hot",
        progress: pct,
      });
    } else if (p.success) {
      setOledTicker("COMPLEMENTO DE PANTALLA LISTO", "OK");
      openIsland({
        title: "Pantalla del teléfono instalada",
        sub: "Conecta tu móvil por USB (o ADB Wi-Fi) y pulsa la tecla Pantalla.",
        led: "ok",
        progress: 100,
        autoCloseMs: 5500,
      });
    } else {
      setOledTicker("INSTALACIÓN CANCELADA O CON ERROR", "ERR");
      openIsland({
        title: "No se completó la instalación",
        sub: p.message || "Inténtalo nuevamente.",
        led: "hot",
        actions: [{ label: "Reintentar", variant: "primary", onClick: () => startMirrorInstall() }],
      });
    }
    renderOledAndKeycaps();
  });

  await refreshAll(false);
  requestAnimationFrame(updateTabSpring);
  setTimeout(updateTabSpring, 180);

  setInterval(() => { if (!document.hidden && windowFocused) refreshAll(false); }, 12000);
  setInterval(() => {
    if (document.hidden || !windowFocused || dialDragging) return;
    if ((mediaState.status || "").toLowerCase() === "playing" && mediaState.length_secs > 0) {
      mediaState.position_secs = Math.min(mediaState.length_secs, (mediaState.position_secs || 0) + 1);
      if (dialMode === "seek") renderDialVisual();
    }
  }, 1000);
})();

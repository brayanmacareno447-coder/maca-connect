(() => {
  "use strict";

  const TAURI = window.__TAURI__ || {};
  const invoke = (cmd, args = {}) =>
    (TAURI.core?.invoke || TAURI.tauri?.invoke)(cmd, args);
  const listen = (ev, cb) =>
    TAURI.event?.listen ? TAURI.event.listen(ev, cb) : Promise.resolve(() => {});

  const ACTIONS = {
    mediaPlayPause: "play-pause",
    mediaPrev: "previous",
    mediaNext: "next",
    powerLock: "lock",
    powerSuspend: "suspend",
  };

  let snap = null;
  let activeTab = "deck";
  let windowActive = true;
  let isCompact = false;
  let currentTicket = null;
  let localWs = null;
  let wsRetryMs = 1000;
  let specWs = null;
  let targetBands = new Float32Array(24);
  let smoothBands = new Float32Array(24);
  let waveRafId = null;
  let waveScrubbing = false;
  let waveSeed = Array.from({ length: 42 }, (_, i) =>
    0.26 + 0.56 * Math.abs(Math.sin(i * 0.43 + 0.8) * Math.cos(i * 0.19))
  );
  let cpuHistory = [];
  let ramHistory = [];
  let statsTimer = null;
  let mediaTickTimer = null;
  let refreshTimer = null;
  let toastTimer = null;
  let volDebounce = null;
  let volDragging = false;
  let lastArtSig = "";
  let lightboxPath = null;
  let nightLightOn = false;
  let paletteIdx = 0;

  const $ = (id) => document.getElementById(id);

  const BAUHAUS_FALLBACK_SVG = `
    <svg viewBox="0 0 180 180" xmlns="http://www.w3.org/2000/svg" width="100%" height="100%">
      <rect width="180" height="180" fill="#E6E0D6"/>
      <path d="M0 0 H90 V90 A90 90 0 0 1 0 0 Z" fill="#DC4E2A"/>
      <path d="M90 0 H180 V90 H90 Z" fill="#234DE0"/>
      <circle cx="135" cy="45" r="30" fill="#F1EDE6"/>
      <path d="M0 90 H90 V180 H0 Z" fill="#16181D"/>
      <path d="M0 180 A90 90 0 0 1 90 90 V180 Z" fill="#F1EDE6"/>
      <path d="M90 90 H180 V180 H90 Z" fill="#DC4E2A"/>
      <circle cx="135" cy="135" r="32" fill="#16181D"/>
    </svg>`;

  function esc(str) {
    return String(str ?? "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  function fmtBytes(b) {
    if (!Number.isFinite(b) || b <= 0) return "0 B";
    const u = ["B", "KB", "MB", "GB"];
    let idx = 0;
    let val = b;
    while (val >= 1024 && idx < u.length - 1) {
      val /= 1024;
      idx++;
    }
    return `${val < 10 && idx > 0 ? val.toFixed(1) : Math.round(val)} ${u[idx]}`;
  }

  function fmtSecs(sec) {
    if (!Number.isFinite(sec) || sec <= 0) return "00:00";
    const total = Math.floor(sec);
    const m = Math.floor(total / 60);
    const s = total % 60;
    return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
  }

  function fmtRelTime(ts) {
    if (!ts) return "";
    const diff = Math.max(0, Math.floor(Date.now() / 1000) - ts);
    if (diff < 60) return "Ahora";
    if (diff < 3600) return `Hace ${Math.floor(diff / 60)} min`;
    if (diff < 86400) return `Hace ${Math.floor(diff / 3600)} h`;
    return `Hace ${Math.floor(diff / 86400)} d`;
  }

  function detectOtp(text) {
    const raw = String(text || "");
    if (!/(c[oó]digo|otp|verific|pin|clave|token|auth|seguridad|ingresa)/i.test(raw)) return null;
    const m = raw.match(/\b(\d{4,8})\b/);
    return m ? m[1] : null;
  }

  function shortenSink(desc) {
    const clean = String(desc || "").trim();
    if (!clean) return "Salida por defecto";
    if (/built-in|analog stereo|internal/i.test(clean)) return "Altavoces PC";
    if (/hdmi|displayport/i.test(clean)) return "Audio HDMI";
    return clean.length > 22 ? clean.slice(0, 21) + "…" : clean;
  }

  function drawRoundedRect(ctx, x, y, w, h, r) {
    const rad = Math.min(r, w / 2, h / 2);
    ctx.beginPath();
    ctx.moveTo(x + rad, y);
    ctx.arcTo(x + w, y, x + w, y + h, rad);
    ctx.arcTo(x + w, y + h, x, y + h, rad);
    ctx.arcTo(x, y + h, x, y, rad);
    ctx.arcTo(x, y, x + w, y, rad);
    ctx.closePath();
    ctx.fill();
  }

  function showToast(msg) {
    const el = $("toast");
    el.textContent = msg;
    el.classList.remove("hidden");
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => el.classList.add("hidden"), 2500);
  }

  function updateClock() {
    const now = new Date();
    const hh = String(now.getHours()).padStart(2, "0");
    const mm = String(now.getMinutes()).padStart(2, "0");
    $("deck-clock").textContent = `${hh}:${mm}`;
  }

  function hydrateIcons() {
    document.querySelectorAll("[data-icon]").forEach((slot) => {
      slot.innerHTML = window.macaIcon(slot.getAttribute("data-icon"));
    });
    const ticks = $("fader-ticks");
    if (ticks && !ticks.childElementCount) {
      let html = "";
      for (let i = 0; i <= 20; i++) {
        html += `<i class="${i % 5 === 0 ? "major" : ""}"></i>`;
      }
      ticks.innerHTML = html;
    }
    $("album-fallback").innerHTML = BAUHAUS_FALLBACK_SVG;
  }

  function updateTabSpring() {
    const nav = $("topnav");
    const spring = $("tab-spring");
    if (!nav || !spring || isCompact) return;
    const btn = nav.querySelector(".nav-tab.active");
    if (!btn) return;
    spring.style.width = `${btn.offsetWidth}px`;
    spring.style.transform = `translate3d(${btn.offsetLeft}px, 0, 0)`;
  }

  function setCompactUi(flag) {
    isCompact = Boolean(flag);
    document.body.classList.toggle("compact", isCompact);
    $("btn-compact").classList.toggle("active", isCompact);
    if (isCompact && activeTab !== "deck") {
      selectTab("deck", false);
    } else {
      requestAnimationFrame(updateTabSpring);
    }
    syncBackgroundLoops();
  }

  function selectTab(rawTab, exitCompact = true) {
    const map = { devices: "link", clipboard: "activity" };
    const tab = map[rawTab] || rawTab;
    if (!["deck", "files", "activity", "link"].includes(tab)) return;

    if (exitCompact && isCompact && tab !== "deck") {
      invoke("cmd_set_compact_mode", { compact: false }).catch(() => {});
      setCompactUi(false);
    }

    activeTab = tab;
    document.querySelectorAll(".nav-tab").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.tab === tab);
    });
    document.querySelectorAll(".view").forEach((view) => {
      view.classList.toggle("hidden", view.id !== `view-${tab}`);
    });
    requestAnimationFrame(updateTabSpring);

    if (tab === "link" && !currentTicket && snap?.daemon_online) {
      loadPairTicket();
    }
    if (tab === "deck") {
      drawWaveform();
      drawTelemetryChart();
    }
    syncBackgroundLoops();
  }

  // ==================== RENDERIZADO ====================
  function renderAll() {
    if (!snap) return;

    const online = Boolean(snap.daemon_online);
    $("offline-banner").classList.toggle("hidden", online);
    if (!online) {
      $("offline-text").textContent = snap.error || "El servicio local maca-connectd no está activo.";
    }

    const status = snap.status;
    const paired = status?.paired_count || 0;
    const hostDot = $("host-dot");
    hostDot.className = "status-dot " + (!online ? "offline" : paired > 0 ? "online" : "warn");

    if (!online) {
      $("host-label").textContent = "Servicio detenido";
      $("status-left").textContent = "maca-connectd sin conexión local";
    } else {
      const host = status?.host_name || "maca-os";
      $("host-label").textContent = paired > 0 ? `${host} · Enlazado` : `${host} · Sin enlace`;
      $("status-left").textContent = `Wi-Fi local · ${status?.lan_ip || "127.0.0.1"}:${snap.daemon_port} · v${status?.version || "1.1.2"}`;
      $("lan-meta-label").textContent = `${status?.lan_ip || "127.0.0.1"}:${snap.daemon_port} · mDNS ${status?.mdns_active ? "activo" : "inactivo"}`;
      $("incoming-dir-label").textContent = status?.incoming_dir || "Carpeta de descargas";
    }

    const incomingCount = snap.files?.incoming?.length || 0;
    const bFiles = $("badge-files");
    bFiles.textContent = String(incomingCount);
    bFiles.classList.toggle("hidden", incomingCount === 0);

    const notifCount = snap.notifications?.length || 0;
    const bAct = $("badge-activity");
    bAct.textContent = String(notifCount);
    bAct.classList.toggle("hidden", notifCount === 0);

    const bDevs = $("badge-devs");
    bDevs.textContent = String(paired);
    bDevs.classList.toggle("hidden", paired === 0);
    requestAnimationFrame(updateTabSpring);

    renderMusic(snap.media);
    renderVolume(snap.volume);
    renderSinks(snap.audio_sinks || []);
    renderDeviceHero();
    renderDeckHub();
    renderCompactDock();
    if (snap.system_stats) pushSystemStats(snap.system_stats);
    renderFiles();
    renderNotifications();
    renderClipboard();
    renderDevices();
    syncBackgroundLoops();
  }

  function renderMusic(m) {
    const playing = m && String(m.status).toLowerCase() === "playing";
    const paused = m && String(m.status).toLowerCase() === "paused";
    const hasTrack = m && (m.title || m.artist);

    $("music-dot").classList.toggle("playing", Boolean(playing));
    $("album-stage").classList.toggle("playing", Boolean(playing));
    $("music-state-label").textContent = playing ? "EN REPRODUCCIÓN" : paused ? "EN PAUSA" : "AUDIO LOCAL";

    $("media-title").textContent = hasTrack ? (m.title || "Sin título") : "Sin reproducción";
    $("media-artist").textContent = hasTrack
      ? (m.artist || "Artista desconocido")
      : "Reproduce audio en tu PC o ajusta el volumen";

    $("media-pos").textContent = fmtSecs(m?.position_secs || 0);
    $("media-len").textContent = fmtSecs(m?.length_secs || 0);
    $("play-icon-slot").innerHTML = window.macaIcon(playing ? "pause" : "play");

    // Soporte completo de carátula: archivo local del daemon (/local/media/art) + URLs HTTPS (Spotify/YouTube/Browser)
    const img = $("album-img");
    const fallback = $("album-fallback");
    const sig = `${m?.title || ""}|${m?.art_url || ""}|${m?.has_local_art ? "1" : "0"}`;

    if (sig !== lastArtSig) {
      lastArtSig = sig;
      const localUrl = m?.has_local_art && snap?.daemon_port
        ? `http://127.0.0.1:${snap.daemon_port}/local/media/art?t=${Date.now()}`
        : "";
      const remoteUrl = m?.art_url && /^https?:\/\//i.test(m.art_url) ? m.art_url : "";
      const primaryUrl = localUrl || remoteUrl;

      if (primaryUrl) {
        let triedRemote = primaryUrl === remoteUrl;
        img.onload = () => {
          img.classList.remove("hidden");
          fallback.classList.add("hidden");
        };
        img.onerror = () => {
          if (!triedRemote && remoteUrl) {
            triedRemote = true;
            img.src = remoteUrl;
            return;
          }
          img.classList.add("hidden");
          fallback.classList.remove("hidden");
        };
        img.src = primaryUrl;
      } else {
        img.removeAttribute("src");
        img.classList.add("hidden");
        fallback.classList.remove("hidden");
      }
    }

    drawWaveform();
  }

  function drawWaveform() {
    const canvas = $("wave-canvas");
    if (!canvas) return;
    const dpr = window.devicePixelRatio || 1;
    const rect = canvas.getBoundingClientRect();
    const w = Math.max(120, Math.round(rect.width || 316));
    const h = Math.max(36, Math.round(rect.height || 44));
    if (canvas.width !== Math.round(w * dpr) || canvas.height !== Math.round(h * dpr)) {
      canvas.width = Math.round(w * dpr);
      canvas.height = Math.round(h * dpr);
    }

    const ctx = canvas.getContext("2d");
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);

    const m = snap?.media;
    const playing = m && String(m.status).toLowerCase() === "playing";
    const ratio = m && m.length_secs > 0 ? Math.max(0, Math.min(1, m.position_secs / m.length_secs)) : 0;

    const bars = waveSeed.length;
    const gap = 3;
    const barW = Math.max(2, (w - gap * (bars - 1)) / bars);
    const playedBars = Math.round(ratio * bars);

    for (let i = 0; i < bars; i++) {
      const bandIdx = Math.min(23, Math.floor((i / bars) * 24));
      const liveBoost = playing ? (smoothBands[bandIdx] || 0) * 0.62 : 0;
      const amp = Math.min(1, waveSeed[i] * (playing ? 0.56 : 0.44) + liveBoost);
      const bh = Math.max(5, Math.round(amp * (h - 6)));
      const x = i * (barW + gap);
      const y = (h - bh) / 2;

      ctx.fillStyle = i < playedBars ? "#DC4E2A" : "#C9C2B6";
      drawRoundedRect(ctx, x, y, barW, bh, 2);
    }

    if (m && m.length_secs > 0) {
      const cx = Math.max(1, Math.min(w - 2, ratio * w));
      ctx.fillStyle = "#16181D";
      ctx.fillRect(cx - 1, 2, 2, h - 4);
    }
  }

  function startWaveAnimation() {
    if (waveRafId) return;
    const step = () => {
      for (let i = 0; i < 24; i++) {
        smoothBands[i] += (targetBands[i] - smoothBands[i]) * 0.24;
      }
      drawWaveform();
      waveRafId = requestAnimationFrame(step);
    };
    waveRafId = requestAnimationFrame(step);
  }

  function stopWaveAnimation() {
    if (waveRafId) {
      cancelAnimationFrame(waveRafId);
      waveRafId = null;
    }
    targetBands.fill(0);
    smoothBands.fill(0);
    drawWaveform();
  }

  function renderVolume(v) {
    if (!v) return;
    const pct = Math.max(0, Math.min(100, Number(v.percent) || 0));
    const muted = Boolean(v.muted);
    $("vol-readout").textContent = muted ? "SILENCIO" : `${pct}% VOL`;
    $("btn-mute").classList.toggle("muted", muted);
    $("mute-icon-slot").innerHTML = window.macaIcon(muted ? "mute" : "volume");
    if (!volDragging) {
      const slider = $("vol-slider");
      slider.value = String(pct);
      slider.style.setProperty("--vol-pct", `${muted ? 0 : pct}%`);
    }
  }

  function renderSinks(sinks) {
    const active = sinks.find((s) => s.is_default) || sinks[0];
    $("sink-label").textContent = active ? shortenSink(active.description) : "Salida del sistema";

    const list = $("sink-list");
    if (!sinks.length) {
      list.innerHTML = `<div class="sink-popover-title">No se detectaron salidas</div>`;
      return;
    }
    list.innerHTML = sinks
      .map(
        (s) => `
      <button class="sink-option ${s.is_default ? "active" : ""}" data-sink="${esc(s.name)}">
        <span>${esc(s.description)}</span>
        <span>${s.is_default ? "Activa" : ""}</span>
      </button>`
      )
      .join("");

    list.querySelectorAll(".sink-option").forEach((btn) => {
      btn.onclick = async () => {
        const name = btn.getAttribute("data-sink");
        $("sink-popover").classList.add("hidden");
        try {
          await invoke("cmd_set_audio_sink", { name });
          showToast("Salida de audio cambiada");
          const updated = await invoke("cmd_list_audio_sinks");
          if (snap) snap.audio_sinks = updated;
          renderSinks(updated);
        } catch (e) {
          showToast(String(e));
        }
      };
    });
  }

  function renderDeviceHero() {
    const tele = snap?.telemetry?.[0] || null;
    const devices = snap?.status?.devices || [];
    const sc = snap?.scrcpy || {};

    const name = tele?.device_name || devices[0]?.name || "Sin teléfono enlazado";
    $("device-hero-title").textContent = name;
    $("phone-count-val").textContent = `${devices.length} ${devices.length === 1 ? "equipo" : "equipos"}`;

    if (tele) {
      $("device-hero-sub").textContent = `Conectado por Wi-Fi local · ${fmtRelTime(tele.updated_at)}`;
      $("device-hero-badge").className = "badge-vermilion";
      $("device-hero-badge").textContent = "ENLAZADO · WI-FI";
      const bat = tele.battery_percent;
      $("phone-bat-val").textContent = bat != null ? `${bat}%${tele.charging ? " ⚡" : ""}` : "--";
      $("phone-bat-fill").style.width = `${bat != null ? Math.min(100, bat) : 0}%`;
      $("phone-wifi-val").textContent = tele.wifi_ssid || "Red local";
    } else if (devices.length > 0) {
      $("device-hero-sub").textContent = "Teléfono vinculado. Abre Maca Connect en tu móvil para sincronizar en vivo.";
      $("device-hero-badge").className = "badge-cobalt-soft";
      $("device-hero-badge").textContent = "VINCULADO";
      $("phone-bat-val").textContent = "--";
      $("phone-bat-fill").style.width = "0%";
      $("phone-wifi-val").textContent = "En espera";
    } else {
      $("device-hero-sub").textContent = "Escanea el QR en Enlace o conecta tu teléfono por USB.";
      $("device-hero-badge").className = "badge-cobalt-soft";
      $("device-hero-badge").textContent = "SIN ENLACE";
      $("phone-bat-val").textContent = "--";
      $("phone-bat-fill").style.width = "0%";
      $("phone-wifi-val").textContent = "Sin reporte";
    }

    const mirrorReady = sc.scrcpy_installed && sc.adb_installed;
    if (!mirrorReady) {
      $("phone-usb-val").textContent = "Falta complemento";
      $("btn-mirror-label").textContent = snap?.mirror_installing ? "Instalando…" : "Instalar espejo móvil";
    } else if (sc.device_connected) {
      $("phone-usb-val").textContent = sc.device_label || "USB listo";
      $("btn-mirror-label").textContent = "Abrir espejo móvil";
    } else {
      $("phone-usb-val").textContent = "Conecta cable USB";
      $("btn-mirror-label").textContent = "Abrir espejo móvil";
    }
  }

  // Hub útil del Deck: Notificaciones + OTP + Portapapeles rápido + Últimas fotos
  function renderDeckHub() {
    const notifs = (snap?.notifications || []).slice(0, 3);
    $("btn-deck-clear-notifs").classList.toggle("hidden", notifs.length === 0);
    const nBox = $("deck-notif-list");
    if (!notifs.length) {
      nBox.innerHTML = `<div class="empty-state">Sin notificaciones recientes del teléfono.</div>`;
    } else {
      nBox.innerHTML = notifs
        .map((n) => {
          const otp = detectOtp(`${n.title} ${n.body}`);
          return `
            <div class="mini-notif">
              <div class="mini-notif-main">
                <div class="mini-notif-title">${esc(n.title || n.app_name)}</div>
                <div class="mini-notif-body">${esc(n.body || n.app_name)}</div>
              </div>
              ${otp ? `<button class="otp-btn" data-otp="${esc(otp)}">${esc(otp)}</button>` : ""}
            </div>`;
        })
        .join("");

      nBox.querySelectorAll(".otp-btn").forEach((b) => {
        b.onclick = async () => {
          await invoke("cmd_set_clipboard", { text: b.dataset.otp });
          showToast(`Código ${b.dataset.otp} copiado`);
        };
      });
    }

    // Último portapapeles
    const latestClip = (snap?.clipboard || [])[0] || null;
    const clipText = $("deck-clip-text");
    const clipBtn = $("btn-deck-clip-copy");
    if (latestClip) {
      const otp = detectOtp(latestClip.text);
      clipText.textContent = latestClip.text;
      clipBtn.textContent = otp ? `OTP ${otp}` : "Copiar";
      clipBtn.className = otp ? "otp-btn" : "btn-xs";
      clipBtn.classList.remove("hidden");
      clipBtn.onclick = async () => {
        const val = otp || latestClip.text;
        await invoke("cmd_set_clipboard", { text: val });
        showToast(otp ? `Código ${otp} copiado` : "Portapapeles copiado");
      };
    } else {
      clipText.textContent = "Sin texto en el portapapeles compartido";
      clipBtn.classList.add("hidden");
    }

    // 3 fotos recientes del móvil
    const port = snap?.daemon_port || 47291;
    const imgs = (snap?.files?.incoming || []).filter((f) => f.is_image).slice(0, 3);
    const row = $("deck-photos-row");
    if (!imgs.length) {
      row.innerHTML = `<div class="empty-state" style="grid-column:1/-1;display:flex;align-items:center;justify-content:center;">Las fotos que envíes desde el teléfono aparecerán aquí.</div>`;
    } else {
      row.innerHTML = imgs
        .map((f) => {
          const url = `http://127.0.0.1:${port}/local/incoming/raw/${encodeURIComponent(f.name)}`;
          return `<div class="recent-thumb" data-url="${esc(url)}" data-name="${esc(f.name)}" data-path="${esc(f.path)}"><img src="${esc(url)}" alt="${esc(f.name)}" loading="lazy" /></div>`;
        })
        .join("");

      row.querySelectorAll(".recent-thumb").forEach((el) => {
        el.onclick = () => openLightbox(el.dataset.url, el.dataset.name, el.dataset.path);
      });
    }
  }

  function renderCompactDock() {
    const port = snap?.daemon_port || 47291;
    const imgs = (snap?.files?.incoming || []).filter((f) => f.is_image).slice(0, 4);
    const photosEl = $("compact-photos");
    photosEl.classList.toggle("hidden", imgs.length === 0);
    if (imgs.length) {
      photosEl.innerHTML = imgs
        .map((f) => {
          const url = `http://127.0.0.1:${port}/local/incoming/raw/${encodeURIComponent(f.name)}`;
          return `<div class="compact-photo" data-url="${esc(url)}" data-name="${esc(f.name)}" data-path="${esc(f.path)}"><img src="${esc(url)}" alt="${esc(f.name)}" loading="lazy" /></div>`;
        })
        .join("");
      photosEl.querySelectorAll(".compact-photo").forEach((el) => {
        el.onclick = () => openLightbox(el.dataset.url, el.dataset.name, el.dataset.path);
      });
    }

    const latestClip = (snap?.clipboard || [])[0] || null;
    const cBtn = $("compact-clip");
    cBtn.classList.toggle("hidden", !latestClip);
    if (latestClip) {
      cBtn.textContent = `Portapapeles: ${latestClip.text}`;
      cBtn.onclick = async () => {
        await invoke("cmd_set_clipboard", { text: latestClip.text });
        showToast("Portapapeles copiado");
      };
    }
  }

  function pushSystemStats(st) {
    if (!st) return;
    const cpu = Math.max(0, Math.min(100, Number(st.cpu_percent) || 0));
    const ramPct = st.ram_total_gb > 0 ? Math.min(100, (st.ram_used_gb / st.ram_total_gb) * 100) : 0;

    cpuHistory.push(cpu);
    ramHistory.push(ramPct);
    if (cpuHistory.length > 32) cpuHistory.shift();
    if (ramHistory.length > 32) ramHistory.shift();

    $("stat-cpu").textContent = `${Math.round(cpu)}%`;
    $("stat-ram").textContent = `${st.ram_used_gb.toFixed(1)}/${st.ram_total_gb.toFixed(0)}G`;
    $("stat-temp").textContent = st.temp_c != null ? `${Math.round(st.temp_c)}°C` : "N/D";

    const hot = (st.temp_c != null && st.temp_c >= 78) || cpu >= 85;
    const badge = $("stat-health");
    badge.textContent = hot ? "ALTA" : "ESTABLE";
    badge.classList.toggle("warm", hot);

    nightLightOn = Boolean(st.night_light);
    $("night-dot").classList.toggle("on", nightLightOn);
    $("night-state-tag").textContent = nightLightOn ? "ACTIVA" : "APAGADA";
    $("night-sub").textContent = nightLightOn ? "Tono cálido" : "Filtro cálido";

    drawTelemetryChart();
  }

  function drawTelemetryChart() {
    const canvas = $("tele-canvas");
    if (!canvas) return;
    const dpr = window.devicePixelRatio || 1;
    const rect = canvas.getBoundingClientRect();
    const w = Math.max(120, Math.round(rect.width || 220));
    const h = Math.max(48, Math.round(rect.height || 60));
    if (canvas.width !== Math.round(w * dpr) || canvas.height !== Math.round(h * dpr)) {
      canvas.width = Math.round(w * dpr);
      canvas.height = Math.round(h * dpr);
    }

    const ctx = canvas.getContext("2d");
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);

    ctx.strokeStyle = "rgba(255,255,255,0.05)";
    ctx.lineWidth = 1;
    for (let y = 1; y <= 2; y++) {
      const py = Math.round((h / 3) * y) + 0.5;
      ctx.beginPath();
      ctx.moveTo(0, py);
      ctx.lineTo(w, py);
      ctx.stroke();
    }

    const drawSeries = (arr, stroke, fill) => {
      if (arr.length < 2) return;
      const step = w / 31;
      const offset = w - (arr.length - 1) * step;

      ctx.beginPath();
      arr.forEach((v, i) => {
        const x = offset + i * step;
        const y = h - 5 - (Math.max(0, Math.min(100, v)) / 100) * (h - 10);
        if (i === 0) ctx.moveTo(x, y);
        else ctx.lineTo(x, y);
      });

      if (fill) {
        ctx.save();
        ctx.lineTo(offset + (arr.length - 1) * step, h);
        ctx.lineTo(offset, h);
        ctx.closePath();
        ctx.fillStyle = fill;
        ctx.fill();
        ctx.restore();
      }

      ctx.strokeStyle = stroke;
      ctx.lineWidth = 1.9;
      ctx.lineJoin = "round";
      ctx.stroke();
    };

    drawSeries(ramHistory, "rgba(138, 160, 196, 0.7)", null);
    drawSeries(cpuHistory, "#2FA87C", "rgba(47, 168, 124, 0.16)");
  }

  function renderFiles() {
    const incoming = snap?.files?.incoming || [];
    const shared = snap?.files?.shared || [];
    const port = snap?.daemon_port || 47291;

    const images = incoming.filter((f) => f.is_image);
    const others = incoming.filter((f) => !f.is_image);

    const grid = $("photo-grid");
    grid.classList.toggle("hidden", images.length === 0);
    grid.innerHTML = images
      .map((f) => {
        const url = `http://127.0.0.1:${port}/local/incoming/raw/${encodeURIComponent(f.name)}`;
        return `
          <div class="photo-card" data-open-img="${esc(url)}" data-name="${esc(f.name)}" data-path="${esc(f.path)}">
            <img src="${esc(url)}" alt="${esc(f.name)}" loading="lazy" />
            <div class="photo-card-bar">
              <button class="photo-mini copy-img" data-path="${esc(f.path)}" title="Copiar imagen">${window.macaIcon("copy")}</button>
              <button class="photo-mini del del-inc" data-name="${esc(f.name)}" title="Eliminar">${window.macaIcon("trash")}</button>
            </div>
          </div>`;
      })
      .join("");

    grid.querySelectorAll(".photo-card").forEach((card) => {
      card.onclick = (e) => {
        if (e.target.closest("button")) return;
        openLightbox(card.dataset.openImg, card.dataset.name, card.dataset.path);
      };
    });
    grid.querySelectorAll(".copy-img").forEach((b) => {
      b.onclick = async (e) => {
        e.stopPropagation();
        try {
          await invoke("cmd_copy_image_clipboard", { path: b.dataset.path });
          showToast("Imagen copiada al portapapeles");
        } catch (err) {
          showToast(String(err));
        }
      };
    });
    grid.querySelectorAll(".del-inc").forEach((b) => {
      b.onclick = async (e) => {
        e.stopPropagation();
        try {
          await invoke("cmd_delete_incoming_file", { name: b.dataset.name });
          refreshAll();
        } catch (err) {
          showToast(String(err));
        }
      };
    });

    const incList = $("incoming-list");
    if (!others.length && !images.length) {
      incList.innerHTML = `<div class="empty-state">Aún no has recibido archivos desde tu teléfono.</div>`;
    } else {
      incList.innerHTML = others
        .map(
          (f) => `
        <div class="item-row">
          <div class="item-main">
            <div class="item-title">${esc(f.name)}</div>
            <div class="item-sub">${fmtBytes(f.size_bytes)}</div>
          </div>
          <div class="item-actions">
            <button class="btn-secondary open-file" data-path="${esc(f.path)}">Abrir</button>
            <button class="btn-danger-soft del-file" data-name="${esc(f.name)}">Borrar</button>
          </div>
        </div>`
        )
        .join("");

      incList.querySelectorAll(".open-file").forEach((b) => {
        b.onclick = () => invoke("cmd_open_file", { path: b.dataset.path });
      });
      incList.querySelectorAll(".del-file").forEach((b) => {
        b.onclick = async () => {
          try {
            await invoke("cmd_delete_incoming_file", { name: b.dataset.name });
            refreshAll();
          } catch (err) {
            showToast(String(err));
          }
        };
      });
    }

    const shList = $("shared-list");
    if (!shared.length) {
      shList.innerHTML = `<div class="empty-state">Elige archivos o arrástralos aquí para descargarlos desde tu teléfono.</div>`;
    } else {
      shList.innerHTML = shared
        .map(
          (f) => `
        <div class="item-row">
          <div class="item-main">
            <div class="item-title">${esc(f.name)}</div>
            <div class="item-sub">${fmtBytes(f.size_bytes)}</div>
          </div>
          <div class="item-actions">
            <button class="btn-danger-soft unshare-file" data-name="${esc(f.name)}">Quitar</button>
          </div>
        </div>`
        )
        .join("");

      shList.querySelectorAll(".unshare-file").forEach((b) => {
        b.onclick = async () => {
          try {
            await invoke("cmd_unshare_file", { name: b.dataset.name });
            refreshAll();
          } catch (err) {
            showToast(String(err));
          }
        };
      });
    }
  }

  function renderNotifications() {
    const list = $("notif-list");
    const items = snap?.notifications || [];
    if (!items.length) {
      list.innerHTML = `<div class="empty-state">Sin notificaciones recientes del teléfono.</div>`;
      return;
    }
    list.innerHTML = items
      .map((n) => {
        const otp = detectOtp(`${n.title} ${n.body}`);
        return `
          <div class="item-row">
            <div class="item-main">
              <div class="item-title">${esc(n.title || n.app_name)}</div>
              <div class="item-sub">${esc(n.app_name)} · ${esc(n.device_name)} · ${fmtRelTime(n.timestamp)}</div>
              ${n.body ? `<div class="item-body">${esc(n.body)}</div>` : ""}
            </div>
            ${otp ? `<button class="otp-btn" data-otp="${esc(otp)}">Copiar ${esc(otp)}</button>` : ""}
          </div>`;
      })
      .join("");

    list.querySelectorAll(".otp-btn").forEach((b) => {
      b.onclick = async () => {
        await invoke("cmd_set_clipboard", { text: b.dataset.otp });
        showToast(`Código ${b.dataset.otp} copiado`);
      };
    });
  }

  function renderClipboard() {
    const list = $("clip-list");
    const items = snap?.clipboard || [];
    if (!items.length) {
      list.innerHTML = `<div class="empty-state">El historial del portapapeles compartido está vacío.</div>`;
      return;
    }
    list.innerHTML = items
      .map((c, idx) => {
        const otp = detectOtp(c.text);
        return `
          <div class="item-row">
            <div class="item-main">
              <div class="item-sub">${esc(c.source || "Dispositivo")} · ${fmtRelTime(c.timestamp)}</div>
              <div class="item-body selectable">${esc(c.text)}</div>
            </div>
            <div class="item-actions">
              ${otp ? `<button class="otp-btn" data-otp="${esc(otp)}">${esc(otp)}</button>` : ""}
              <button class="btn-secondary copy-clip" data-idx="${idx}">Copiar</button>
            </div>
          </div>`;
      })
      .join("");

    list.querySelectorAll(".otp-btn").forEach((b) => {
      b.onclick = async () => {
        await invoke("cmd_set_clipboard", { text: b.dataset.otp });
        showToast(`Código ${b.dataset.otp} copiado`);
      };
    });
    list.querySelectorAll(".copy-clip").forEach((b) => {
      b.onclick = async () => {
        const entry = items[Number(b.dataset.idx)];
        if (!entry) return;
        await invoke("cmd_set_clipboard", { text: entry.text });
        showToast("Copiado al portapapeles");
      };
    });
  }

  function renderDevices() {
    const list = $("devices-list");
    const devices = snap?.status?.devices || [];
    if (!devices.length) {
      list.innerHTML = `<div class="empty-state">Ningún teléfono vinculado todavía. Escanea el QR de la izquierda.</div>`;
      return;
    }
    list.innerHTML = devices
      .map(
        (d) => `
      <div class="item-row">
        <div class="item-main">
          <div class="item-title">${esc(d.name)}</div>
          <div class="item-sub">ID ${esc(d.id.slice(0, 8))} · Enlazado ${fmtRelTime(d.paired_at)}</div>
        </div>
        <button class="btn-danger-soft revoke-dev" data-id="${esc(d.id)}" data-name="${esc(d.name)}">Desvincular</button>
      </div>`
      )
      .join("");

    list.querySelectorAll(".revoke-dev").forEach((b) => {
      b.onclick = async () => {
        try {
          await invoke("cmd_revoke_device", { id: b.dataset.id });
          showToast(`${b.dataset.name} desvinculado`);
          refreshAll();
        } catch (err) {
          showToast(String(err));
        }
      };
    });
  }

  // ==================== PALETA DE COMANDOS CTRL+K ====================
  const PALETTE_COMMANDS = [
    { label: "Abrir o instalar espejo del teléfono", hint: "Espejo", run: () => handleMirrorClick() },
    { label: "Enviar archivos al teléfono", hint: "Galería", run: () => shareFiles() },
    { label: "Reproducir / Pausar música", hint: "Audio", run: () => invoke("cmd_media_action", { action: ACTIONS.mediaPlayPause }) },
    { label: "Siguiente pista", hint: "Audio", run: () => invoke("cmd_media_action", { action: ACTIONS.mediaNext }) },
    { label: "Pista anterior", hint: "Audio", run: () => invoke("cmd_media_action", { action: ACTIONS.mediaPrev }) },
    { label: "Silenciar / Reactivar audio del PC", hint: "Audio", run: () => toggleMute() },
    { label: "Cambiar salida de audio", hint: "Audio", run: () => { selectTab("deck"); $("btn-sink-pill").click(); } },
    { label: "Alternar luz nocturna", hint: "Pantalla", run: () => toggleNightLight() },
    { label: "Alternar modo rápido compacto", hint: "Ventana", run: () => toggleCompact() },
    { label: "Mostrar código QR de enlace", hint: "Enlace", run: () => { selectTab("link"); loadPairTicket(); } },
    { label: "Abrir carpeta Descargas/MacaConnect", hint: "Archivos", run: () => openDownloads() },
    { label: "Bloquear PC", hint: "Energía", run: () => invoke("cmd_power_action", { action: ACTIONS.powerLock }) },
    { label: "Ocultar ventana en la bandeja", hint: "Ventana", run: () => { stopSpectrumWs(); invoke("cmd_hide_to_tray"); } },
  ];

  function filteredPalette() {
    const q = ($("palette-input").value || "").trim().toLowerCase();
    if (!q) return PALETTE_COMMANDS;
    return PALETTE_COMMANDS.filter((c) => c.label.toLowerCase().includes(q) || c.hint.toLowerCase().includes(q));
  }

  function renderPalette() {
    const list = $("palette-list");
    const items = filteredPalette();
    if (paletteIdx >= items.length) paletteIdx = 0;
    if (!items.length) {
      list.innerHTML = `<div class="empty-state" style="margin:6px;">Sin coincidencias</div>`;
      return;
    }
    list.innerHTML = items
      .map(
        (c, idx) => `
      <button class="palette-item ${idx === paletteIdx ? "selected" : ""}" data-idx="${idx}">
        <span>${esc(c.label)}</span>
        <small>${esc(c.hint)}</small>
      </button>`
      )
      .join("");
    list.querySelectorAll(".palette-item").forEach((b) => {
      b.onclick = () => {
        const item = items[Number(b.dataset.idx)];
        closePalette();
        if (item) item.run();
      };
    });
  }

  function openPalette() {
    $("palette").classList.remove("hidden");
    const inp = $("palette-input");
    inp.value = "";
    paletteIdx = 0;
    renderPalette();
    inp.focus();
  }

  function closePalette() {
    $("palette").classList.add("hidden");
  }

  // ==================== WEBSOCKETS Y BUCLES EFICIENTES ====================
  function connectLocalWs(port) {
    if (!port) return;
    if (localWs && (localWs.readyState === WebSocket.OPEN || localWs.readyState === WebSocket.CONNECTING)) return;

    try {
      localWs = new WebSocket(`ws://127.0.0.1:${port}/local/ws`);
      localWs.onopen = () => { wsRetryMs = 1000; };
      localWs.onmessage = (ev) => {
        try { handleWsEvent(JSON.parse(ev.data)); } catch {}
      };
      localWs.onclose = () => {
        localWs = null;
        setTimeout(() => {
          wsRetryMs = Math.min(8000, wsRetryMs * 1.5);
          if (snap?.daemon_port) connectLocalWs(snap.daemon_port);
        }, wsRetryMs);
      };
    } catch {}
  }

  function handleWsEvent(ev) {
    if (!ev || !ev.type) return;
    switch (ev.type) {
      case "media_updated":
        if (snap) {
          snap.media = {
            status: ev.status,
            title: ev.title,
            artist: ev.artist,
            art_url: ev.art_url,
            has_local_art: ev.has_local_art,
            volume_percent: ev.volume_percent,
            muted: ev.muted,
            position_secs: ev.position_secs || 0,
            length_secs: ev.length_secs || 0,
          };
          snap.volume = { percent: ev.volume_percent, muted: ev.muted, available: true };
          renderMusic(snap.media);
          renderVolume(snap.volume);
          syncBackgroundLoops();
        }
        break;
      case "telemetry_updated":
        if (snap && ev.telemetry) {
          const rest = (snap.telemetry || []).filter((t) => t.device_id !== ev.telemetry.device_id);
          snap.telemetry = [ev.telemetry, ...rest];
          renderDeviceHero();
        }
        break;
      case "phone_notification":
        if (ev.notification) {
          const otp = detectOtp(`${ev.notification.title} ${ev.notification.body}`);
          if (otp) showToast(`Código OTP detectado: ${otp}`);
        }
        refreshAll();
        break;
      case "paired":
        showToast(`${ev.device_name || "Teléfono"} enlazado`);
        currentTicket = null;
        refreshAll();
        break;
      default:
        refreshAll();
        break;
    }
  }

  function startSpectrumWs() {
    if (!snap?.daemon_online || !snap?.daemon_port) return;
    if (specWs && (specWs.readyState === WebSocket.OPEN || specWs.readyState === WebSocket.CONNECTING)) return;

    try {
      specWs = new WebSocket(`ws://127.0.0.1:${snap.daemon_port}/local/audio/spectrum/ws`);
      specWs.binaryType = "arraybuffer";
      specWs.onmessage = (ev) => {
        if (ev.data instanceof ArrayBuffer) {
          const bytes = new Uint8Array(ev.data);
          for (let i = 0; i < Math.min(24, bytes.length); i++) targetBands[i] = bytes[i] / 255;
        } else if (typeof ev.data === "string") {
          try {
            const parsed = JSON.parse(ev.data);
            const arr = Array.isArray(parsed) ? parsed : parsed.bands;
            if (Array.isArray(arr)) {
              for (let i = 0; i < Math.min(24, arr.length); i++) {
                targetBands[i] = arr[i] > 1 ? arr[i] / 255 : arr[i];
              }
            }
          } catch {}
        }
      };
      specWs.onclose = () => { specWs = null; };
    } catch {}
    startWaveAnimation();
  }

  function stopSpectrumWs() {
    if (specWs) {
      try { specWs.close(); } catch {}
      specWs = null;
    }
    stopWaveAnimation();
  }

  function syncBackgroundLoops() {
    const visible = windowActive && !document.hidden && Boolean(snap?.daemon_online);
    const onDeck = visible && activeTab === "deck";
    const playing = snap?.media && String(snap.media.status).toLowerCase() === "playing";

    if (onDeck && playing) startSpectrumWs();
    else stopSpectrumWs();

    clearInterval(statsTimer);
    if (onDeck && !isCompact) {
      statsTimer = setInterval(async () => {
        try {
          const st = await invoke("cmd_system_stats");
          pushSystemStats(st);
        } catch {}
      }, 2800);
    }

    clearInterval(mediaTickTimer);
    if (onDeck && playing) {
      mediaTickTimer = setInterval(() => {
        if (!waveScrubbing && snap?.media && snap.media.length_secs > 0) {
          snap.media.position_secs = Math.min(snap.media.length_secs, snap.media.position_secs + 1);
          $("media-pos").textContent = fmtSecs(snap.media.position_secs);
          if (!waveRafId) drawWaveform();
        }
      }, 1000);
    }

    clearInterval(refreshTimer);
    if (visible) {
      refreshTimer = setInterval(() => refreshAll(), 14000);
    }
  }

  // ==================== ACCIONES ====================
  async function refreshAll() {
    try {
      snap = await invoke("cmd_snapshot");
      setCompactUi(snap.compact_mode);
      renderAll();
      if (snap.daemon_online) {
        connectLocalWs(snap.daemon_port);
        if (activeTab === "link" && !currentTicket) loadPairTicket();
      }
    } catch (e) {
      showToast(`Error cargando estado: ${e}`);
    }
  }

  async function loadPairTicket() {
    try {
      $("qr-box").textContent = "Generando QR…";
      currentTicket = await invoke("cmd_create_pair");
      $("qr-box").innerHTML = currentTicket.qr_svg || "QR no disponible";
      $("pair-pin").textContent = currentTicket.pin || "------";
      $("pair-url").textContent = currentTicket.url || "";
    } catch (e) {
      $("qr-box").textContent = "Sin conexión con el servicio";
      showToast(String(e));
    }
  }

  function openLightbox(imgUrl, name, path) {
    lightboxPath = path || null;
    $("lightbox-img").src = imgUrl;
    $("lightbox-name").textContent = name || "";
    $("lightbox-copy").classList.toggle("hidden", !lightboxPath);
    $("lightbox-open").classList.toggle("hidden", !lightboxPath);
    $("lightbox").classList.remove("hidden");
  }

  function closeLightbox() {
    $("lightbox").classList.add("hidden");
    lightboxPath = null;
  }

  async function shareFiles() {
    try {
      const n = await invoke("cmd_pick_and_share");
      if (n > 0) {
        showToast(`${n} archivo(s) listos en tu teléfono`);
        refreshAll();
      }
    } catch (e) {
      showToast(String(e));
    }
  }

  function openDownloads() {
    if (snap?.status?.incoming_dir) invoke("cmd_open_folder", { path: snap.status.incoming_dir });
  }

  function toggleCompact() {
    const next = !isCompact;
    invoke("cmd_set_compact_mode", { compact: next });
    setCompactUi(next);
  }

  async function toggleMute() {
    try {
      const st = await invoke("cmd_toggle_mute");
      if (snap) snap.volume = st;
      renderVolume(st);
    } catch (e) {
      showToast(String(e));
    }
  }

  async function toggleNightLight() {
    const next = !nightLightOn;
    try {
      await invoke("cmd_set_night_light", { enabled: next });
      nightLightOn = next;
      $("night-dot").classList.toggle("on", nightLightOn);
      $("night-state-tag").textContent = nightLightOn ? "ACTIVA" : "APAGADA";
      $("night-sub").textContent = nightLightOn ? "Tono cálido" : "Filtro cálido";
      showToast(nightLightOn ? "Luz nocturna activada" : "Luz nocturna desactivada");
    } catch (e) {
      showToast(String(e));
    }
  }

  async function handleMirrorClick() {
    const sc = snap?.scrcpy || {};
    if (!sc.scrcpy_installed || !sc.adb_installed) {
      try {
        $("install-wrap").classList.remove("hidden");
        $("btn-install-retry").classList.add("hidden");
        $("install-msg").textContent = "Esperando autorización en Maca OS…";
        $("install-fill").style.width = "18%";
        await invoke("cmd_install_mirror_deps");
      } catch (e) {
        showToast(String(e));
      }
      return;
    }
    try {
      const label = await invoke("cmd_launch_scrcpy");
      showToast(`Espejo abierto (${label || "Android"})`);
    } catch (e) {
      showToast(String(e));
    }
  }

  function seekFromPointer(clientX) {
    const m = snap?.media;
    if (!m || !m.length_secs) return null;
    const rect = $("wave-canvas").getBoundingClientRect();
    const ratio = Math.max(0, Math.min(1, (clientX - rect.left) / rect.width));
    const pos = ratio * m.length_secs;
    m.position_secs = pos;
    $("media-pos").textContent = fmtSecs(pos);
    drawWaveform();
    return pos;
  }

  function bindEvents() {
    // Arrastre nativo (cabecera izquierda y zona reservada derecha)
    ["drag-area", "drag-area-right"].forEach((id) => {
      const el = $(id);
      if (!el) return;
      el.addEventListener("mousedown", (e) => {
        if (e.button === 0 && !e.target.closest("button")) invoke("cmd_win_start_drag");
      });
      el.addEventListener("dblclick", (e) => {
        if (!e.target.closest("button") && !isCompact) invoke("cmd_win_toggle_maximize");
      });
    });

    $("btn-compact").onclick = toggleCompact;
    $("btn-tray").onclick = () => { stopSpectrumWs(); invoke("cmd_hide_to_tray"); };
    $("btn-palette").onclick = openPalette;

    document.querySelectorAll(".nav-tab").forEach((btn) => {
      btn.onclick = () => selectTab(btn.dataset.tab);
    });

    $("btn-start-daemon").onclick = async () => {
      try {
        await invoke("cmd_start_daemon");
        showToast("Iniciando maca-connectd…");
        setTimeout(refreshAll, 900);
      } catch (e) {
        showToast(String(e));
      }
    };

    // Controles multimedia + scrubbing arrastrable
    $("btn-play").onclick = () => invoke("cmd_media_action", { action: ACTIONS.mediaPlayPause }).catch((e) => showToast(String(e)));
    $("btn-prev").onclick = () => invoke("cmd_media_action", { action: ACTIONS.mediaPrev }).catch((e) => showToast(String(e)));
    $("btn-next").onclick = () => invoke("cmd_media_action", { action: ACTIONS.mediaNext }).catch((e) => showToast(String(e)));

    const wave = $("wave-canvas");
    wave.addEventListener("pointerdown", (e) => {
      if (!snap?.media?.length_secs) return;
      waveScrubbing = true;
      wave.setPointerCapture(e.pointerId);
      seekFromPointer(e.clientX);
    });
    wave.addEventListener("pointermove", (e) => {
      if (waveScrubbing) seekFromPointer(e.clientX);
    });
    const finishScrub = (e) => {
      if (!waveScrubbing) return;
      waveScrubbing = false;
      const pos = seekFromPointer(e.clientX);
      if (pos != null) invoke("cmd_media_seek", { positionSecs: pos }).catch(() => {});
    };
    wave.addEventListener("pointerup", finishScrub);
    wave.addEventListener("pointercancel", () => { waveScrubbing = false; });

    // Fader de volumen + rueda del mouse
    const slider = $("vol-slider");
    const commitVol = (pct) => {
      clearTimeout(volDebounce);
      volDebounce = setTimeout(async () => {
        try {
          const st = await invoke("cmd_set_volume", { percent: pct });
          if (snap) snap.volume = st;
        } catch {}
      }, 55);
    };
    slider.addEventListener("input", () => {
      volDragging = true;
      const pct = Number(slider.value);
      slider.style.setProperty("--vol-pct", `${pct}%`);
      $("vol-readout").textContent = `${pct}% VOL`;
      commitVol(pct);
    });
    slider.addEventListener("change", () => {
      volDragging = false;
      const pct = Number(slider.value);
      invoke("cmd_set_volume", { percent: pct }).then((st) => {
        if (snap) snap.volume = st;
        renderVolume(st);
      }).catch(() => {});
    });
    $("volume-deck").addEventListener("wheel", (e) => {
      e.preventDefault();
      const cur = Number(slider.value) || 0;
      const next = Math.max(0, Math.min(100, cur + (e.deltaY < 0 ? 4 : -4)));
      slider.value = String(next);
      slider.style.setProperty("--vol-pct", `${next}%`);
      $("vol-readout").textContent = `${next}% VOL`;
      commitVol(next);
    }, { passive: false });

    $("btn-mute").onclick = toggleMute;

    // Salidas de audio
    $("btn-sink-pill").onclick = async (e) => {
      e.stopPropagation();
      const pop = $("sink-popover");
      const willOpen = pop.classList.contains("hidden");
      pop.classList.toggle("hidden", !willOpen);
      if (willOpen) {
        try {
          const sinks = await invoke("cmd_list_audio_sinks");
          if (snap) snap.audio_sinks = sinks;
          renderSinks(sinks);
        } catch {}
      }
    };
    document.addEventListener("click", (e) => {
      if (!e.target.closest("#sink-popover") && !e.target.closest("#btn-sink-pill")) {
        $("sink-popover").classList.add("hidden");
      }
    });

    // Módulo cobalto, hub y fila inferior
    $("btn-mirror").onclick = handleMirrorClick;
    $("compact-mirror").onclick = handleMirrorClick;
    $("btn-install-retry").onclick = handleMirrorClick;
    $("btn-goto-link").onclick = () => selectTab("link");
    $("btn-goto-activity").onclick = () => selectTab("activity");
    $("btn-goto-files").onclick = () => selectTab("files");

    $("btn-quick-share").onclick = shareFiles;
    $("btn-pick-share").onclick = shareFiles;
    $("compact-share").onclick = shareFiles;

    $("tile-night").onclick = toggleNightLight;

    const lockHandler = () => invoke("cmd_power_action", { action: ACTIONS.powerLock }).catch((e) => showToast(String(e)));
    $("tile-lock").onclick = (e) => {
      if (e.target.closest("#btn-suspend")) return;
      lockHandler();
    };
    $("compact-lock").onclick = lockHandler;
    $("btn-suspend").onclick = (e) => {
      e.stopPropagation();
      invoke("cmd_power_action", { action: ACTIONS.powerSuspend }).catch((err) => showToast(String(err)));
    };

    // Vistas secundarias
    $("btn-open-incoming").onclick = openDownloads;
    const clearNotifs = async () => {
      await invoke("cmd_clear_notifications");
      showToast("Notificaciones limpiadas");
      refreshAll();
    };
    $("btn-clear-notifs").onclick = clearNotifs;
    $("btn-deck-clear-notifs").onclick = clearNotifs;

    $("clip-form").onsubmit = async (e) => {
      e.preventDefault();
      const input = $("clip-input");
      const text = input.value.trim();
      if (!text) return;
      try {
        await invoke("cmd_set_clipboard", { text });
        input.value = "";
        showToast("Enviado al portapapeles compartido");
        refreshAll();
      } catch (err) {
        showToast(String(err));
      }
    };

    $("btn-copy-pin").onclick = async () => {
      if (!currentTicket?.pin) return;
      await invoke("cmd_set_clipboard", { text: currentTicket.pin });
      showToast("PIN copiado");
    };
    $("btn-copy-url").onclick = async () => {
      if (!currentTicket?.url) return;
      await invoke("cmd_set_clipboard", { text: currentTicket.url });
      showToast("Enlace copiado");
    };
    $("btn-regen-pair").onclick = loadPairTicket;

    // Paleta de comandos
    $("palette").onclick = (e) => { if (e.target.id === "palette") closePalette(); };
    $("palette-input").addEventListener("input", () => {
      paletteIdx = 0;
      renderPalette();
    });

    // Lightbox completo
    $("lightbox-close").onclick = closeLightbox;
    $("lightbox").onclick = (e) => { if (e.target.id === "lightbox") closeLightbox(); };
    $("lightbox-copy").onclick = async () => {
      if (!lightboxPath) return;
      try {
        await invoke("cmd_copy_image_clipboard", { path: lightboxPath });
        showToast("Imagen copiada al portapapeles");
      } catch (e) {
        showToast(String(e));
      }
    };
    $("lightbox-open").onclick = () => {
      if (lightboxPath) invoke("cmd_open_file", { path: lightboxPath });
    };

    // Atajos de teclado
    document.addEventListener("keydown", (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        if ($("palette").classList.contains("hidden")) openPalette();
        else closePalette();
        return;
      }
      if (!$("palette").classList.contains("hidden")) {
        const items = filteredPalette();
        if (e.key === "Escape") { e.preventDefault(); closePalette(); }
        else if (e.key === "ArrowDown" && items.length) { e.preventDefault(); paletteIdx = (paletteIdx + 1) % items.length; renderPalette(); }
        else if (e.key === "ArrowUp" && items.length) { e.preventDefault(); paletteIdx = (paletteIdx - 1 + items.length) % items.length; renderPalette(); }
        else if (e.key === "Enter" && items[paletteIdx]) { e.preventDefault(); const it = items[paletteIdx]; closePalette(); it.run(); }
        return;
      }
      if (e.key === "Escape") {
        if (!$("lightbox").classList.contains("hidden")) closeLightbox();
        else if (!$("sink-popover").classList.contains("hidden")) $("sink-popover").classList.add("hidden");
        else if (isCompact) { stopSpectrumWs(); invoke("cmd_hide_to_tray"); }
      }
    });

    document.addEventListener("visibilitychange", syncBackgroundLoops);
    window.addEventListener("resize", () => {
      requestAnimationFrame(updateTabSpring);
      drawWaveform();
      drawTelemetryChart();
    });
  }

  async function bindTauriEvents() {
    await listen("maca-nav", (ev) => selectTab(String(ev.payload || "deck")));
    await listen("maca-refresh", () => refreshAll());
    await listen("maca-toast", (ev) => showToast(String(ev.payload || "")));
    await listen("maca-drag-hover", (ev) => {
      $("drop-overlay").classList.toggle("hidden", !ev.payload);
    });
    await listen("maca-window-active", (ev) => {
      windowActive = Boolean(ev.payload);
      syncBackgroundLoops();
      if (windowActive) refreshAll();
    });
    await listen("maca-compact", (ev) => setCompactUi(Boolean(ev.payload)));
    await listen("maca-install-progress", (ev) => {
      const p = ev.payload || {};
      const wrap = $("install-wrap");
      const retry = $("btn-install-retry");
      const pctMap = { auth: 20, check: 25, sync: 45, download: 68, verify: 84, install: 92, done: 100 };

      if (p.running) {
        wrap.classList.remove("hidden");
        retry.classList.add("hidden");
        $("install-msg").textContent = p.message || "Instalando complemento…";
        $("install-fill").style.width = `${pctMap[p.stage] || 55}%`;
      } else if (p.success) {
        $("install-msg").textContent = "Complemento listo";
        $("install-fill").style.width = "100%";
        setTimeout(() => wrap.classList.add("hidden"), 2500);
        refreshAll();
      } else {
        wrap.classList.remove("hidden");
        retry.classList.remove("hidden");
        $("install-msg").textContent = p.message || "No se completó la instalación";
        $("install-fill").style.width = "0%";
      }
    });
  }

  hydrateIcons();
  updateClock();
  setInterval(updateClock, 15000);
  bindEvents();
  bindTauriEvents();
  requestAnimationFrame(updateTabSpring);
  refreshAll();
})();

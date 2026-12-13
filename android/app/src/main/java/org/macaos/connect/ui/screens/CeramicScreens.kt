package org.macaos.connect.ui.screens

import android.Manifest
import android.graphics.Bitmap
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import okhttp3.WebSocket
import org.macaos.connect.InstalledAppInfo
import org.macaos.connect.NativeCore
import org.macaos.connect.data.ClipboardHistoryItem
import org.macaos.connect.data.DiscoveredHost
import org.macaos.connect.data.MacaApiClient
import org.macaos.connect.data.PairedSession
import org.macaos.connect.data.PcFileItem
import org.macaos.connect.data.PcMacro
import org.macaos.connect.data.PcMediaStatus
import org.macaos.connect.data.PcSystemStats
import org.macaos.connect.data.TrackpadBatcher
import org.macaos.connect.ui.components.CeramicActionTile
import org.macaos.connect.ui.components.CeramicCobaltLiveCard
import org.macaos.connect.ui.components.CeramicMusicCard
import org.macaos.connect.ui.components.CeramicTelemetryCard
import org.macaos.connect.ui.components.CeramicTrackpadSurface
import org.macaos.connect.ui.components.FullscreenLiveScreenDialog
import org.macaos.connect.ui.components.LivePcScreenViewer
import org.macaos.connect.ui.components.MacaIcons
import org.macaos.connect.ui.components.QrScannerDialog
import org.macaos.connect.ui.theme.CeramicColors
import org.macaos.connect.ui.theme.CeramicRadius

private fun fmtSecs(sec: Double): String {
    val s = sec.toInt().coerceAtLeast(0)
    return "%02d:%02d".format(s / 60, s % 60)
}

private fun fmtBytes(b: Long): String = when {
    b < 1024L -> "$b B"
    b < 1024L * 1024L -> "%.1f KB".format(b / 1024.0)
    b < 1024L * 1024L * 1024L -> "%.1f MB".format(b / (1024.0 * 1024.0))
    else -> "%.2f GB".format(b / (1024.0 * 1024.0 * 1024.0))
}

@Composable
private fun ceramicInputColors() = OutlinedTextFieldDefaults.colors(
    focusedBorderColor = CeramicColors.Cobalt,
    unfocusedBorderColor = CeramicColors.BorderStrong,
    focusedContainerColor = CeramicColors.Card,
    unfocusedContainerColor = CeramicColors.Card,
    focusedTextColor = CeramicColors.Ink,
    unfocusedTextColor = CeramicColors.Ink,
    focusedLabelColor = CeramicColors.Cobalt,
    unfocusedLabelColor = CeramicColors.InkSecondary,
    cursorColor = CeramicColors.Cobalt,
)

@Composable
private fun CeramicSegmentBar(
    leftLabel: String,
    leftIcon: ImageVector,
    rightLabel: String,
    rightIcon: ImageVector,
    selected: Int,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
) {
    Row(
        modifier = modifier
            .clip(RoundedCornerShape(CeramicRadius.Inner))
            .background(CeramicColors.CardSubtle)
            .border(1.dp, CeramicColors.Border, RoundedCornerShape(CeramicRadius.Inner))
            .padding(3.dp),
        horizontalArrangement = Arrangement.spacedBy(3.dp),
    ) {
        listOf(leftLabel to leftIcon, rightLabel to rightIcon).forEachIndexed { idx, (label, icon) ->
            val active = selected == idx
            Row(
                modifier = Modifier
                    .weight(1f)
                    .clip(RoundedCornerShape(9.dp))
                    .background(if (active) CeramicColors.Ink else Color.Transparent)
                    .clickable { onSelect(idx) }
                    .padding(vertical = 8.dp, horizontal = 8.dp),
                horizontalArrangement = Arrangement.Center,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Icon(
                    imageVector = icon,
                    contentDescription = null,
                    tint = if (active) CeramicColors.Canvas else CeramicColors.InkSecondary,
                    modifier = Modifier.size(14.dp),
                )
                Spacer(Modifier.width(6.dp))
                Text(
                    text = label,
                    color = if (active) CeramicColors.Canvas else CeramicColors.InkSecondary,
                    fontSize = 11.5.sp,
                    fontWeight = if (active) FontWeight.Bold else FontWeight.SemiBold,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}

/* =========================================================================
   PANTALLA 1: DECK PRINCIPAL (Cerámica Alabastro + Cobalto + Grafito + Bermellón)
   ========================================================================= */
@Composable
fun DeckScreen(
    session: PairedSession?,
    online: Boolean,
    stats: PcSystemStats,
    cpuHistory: List<Float>,
    ramHistory: List<Float>,
    media: PcMediaStatus,
    coverBitmap: Bitmap?,
    faderMode: String,
    faderOverride: Int?,
    onFaderModeChange: (String) -> Unit,
    onFaderDrag: (Int) -> Unit,
    onFaderCommit: (Int) -> Unit,
    onSeekCommit: (Double) -> Unit,
    onMediaAction: (String) -> Unit,
    onToggleMute: () -> Unit,
    onOpenLiveScreen: () -> Unit,
    onTakeScreenshot: () -> Unit,
    onToggleNightLight: () -> Unit,
    onOpenAudioSinks: () -> Unit,
    onRingPc: () -> Unit,
    onOpenPower: () -> Unit,
) {
    // Espectro vivo solo dentro de DeckScreen y solo mientras suena música
    var spectrumBands by remember { mutableStateOf(ByteArray(24)) }
    val playing = media.status.equals("playing", ignoreCase = true)

    DisposableEffect(session, online, playing) {
        val s = session
        var ws: WebSocket? = null
        if (s != null && online && playing) {
            ws = MacaApiClient.openSpectrumSocket(s) { bands ->
                spectrumBands = bands
            }
        } else {
            spectrumBands = ByteArray(24)
        }
        onDispose { ws?.close(1000, "deck_dispose") }
    }

    LazyColumn(
        contentPadding = PaddingValues(horizontal = 14.dp, vertical = 6.dp),
        verticalArrangement = Arrangement.spacedBy(11.dp),
    ) {
        item {
            CeramicMusicCard(
                media = media,
                stats = stats,
                coverBitmap = coverBitmap,
                spectrumBands = spectrumBands,
                faderMode = faderMode,
                faderOverride = faderOverride,
                onFaderModeChange = onFaderModeChange,
                onFaderDrag = onFaderDrag,
                onFaderCommit = onFaderCommit,
                onSeekCommit = onSeekCommit,
                onMediaAction = onMediaAction,
                onToggleMute = onToggleMute,
                onOpenAudioSinks = onOpenAudioSinks,
                formatTime = ::fmtSecs,
            )
        }

        item {
            CeramicCobaltLiveCard(
                hostName = session?.hostName ?: "Maca OS",
                online = online,
                onClick = onOpenLiveScreen,
            )
        }

        item {
            CeramicTelemetryCard(
                stats = stats,
                online = online,
                cpuHistory = cpuHistory,
                ramHistory = ramHistory,
            )
        }

        // Fila principal de 3 acciones táctiles (Captura, Luz nocturna, Bloquear/Energía)
        item {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(9.dp),
            ) {
                CeramicActionTile(
                    title = "Captura",
                    subtitle = "Guardar PC",
                    icon = MacaIcons.Shutter,
                    modifier = Modifier.weight(1f),
                    onClick = onTakeScreenshot,
                )
                CeramicActionTile(
                    title = "Nocturna",
                    subtitle = if (stats.nightLight) "Activa" else "Apagada",
                    icon = MacaIcons.Moon,
                    activeDot = if (stats.nightLight) CeramicColors.Amber else CeramicColors.GraphiteMuted,
                    modifier = Modifier.weight(1f),
                    onClick = onToggleNightLight,
                )
                CeramicActionTile(
                    title = "Energía",
                    subtitle = "Bloquear PC",
                    icon = MacaIcons.Lock,
                    vermilion = true,
                    modifier = Modifier.weight(1f),
                    onClick = onOpenPower,
                )
            }
        }

        // Fila secundaria en cerámica clara (Salida de audio + Timbrar PC)
        item {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(9.dp),
            ) {
                CeramicSecondaryChip(
                    title = "Salida de audio",
                    subtitle = "Altavoz / BT",
                    icon = MacaIcons.Headphones,
                    modifier = Modifier.weight(1f),
                    onClick = onOpenAudioSinks,
                )
                CeramicSecondaryChip(
                    title = "Timbrar PC",
                    subtitle = "Encontrar equipo",
                    icon = MacaIcons.Bell,
                    modifier = Modifier.weight(1f),
                    onClick = onRingPc,
                )
            }
        }
    }
}

@Composable
private fun CeramicSecondaryChip(
    title: String,
    subtitle: String,
    icon: ImageVector,
    modifier: Modifier = Modifier,
    onClick: () -> Unit,
) {
    Row(
        modifier = modifier
            .clip(RoundedCornerShape(15.dp))
            .background(CeramicColors.Card)
            .border(1.dp, CeramicColors.Border, RoundedCornerShape(15.dp))
            .clickable(onClick = onClick)
            .padding(horizontal = 13.dp, vertical = 11.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Box(
            modifier = Modifier
                .size(32.dp)
                .clip(RoundedCornerShape(9.dp))
                .background(CeramicColors.CardSubtle),
            contentAlignment = Alignment.Center,
        ) {
            Icon(icon, contentDescription = title, tint = CeramicColors.Ink, modifier = Modifier.size(16.dp))
        }
        Column(modifier = Modifier.weight(1f)) {
            Text(title, color = CeramicColors.Ink, fontSize = 12.sp, fontWeight = FontWeight.Bold, maxLines = 1, overflow = TextOverflow.Ellipsis)
            Text(subtitle, color = CeramicColors.InkSecondary, fontSize = 10.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
    }
}

/* =========================================================================
   PANTALLA 2: PAD (TRACKPAD TÁCTIL + EN VIVO PC)
   ========================================================================= */
@Composable
fun TrackpadAndScreenView(
    connected: Boolean,
    session: PairedSession?,
    batcher: TrackpadBatcher,
    subTab: Int,
    onSubTabChange: (Int) -> Unit,
    useUdpMode: Boolean,
    onToggleTransport: () -> Unit,
    onToast: (String) -> Unit,
) {
    val scope = rememberCoroutineScope()
    var kbText by remember { mutableStateOf("") }
    var sensitivityIdx by remember { mutableIntStateOf(1) }
    val sensValue = when (sensitivityIdx) {
        0 -> 0.72f
        2 -> 1.45f
        else -> 1.0f
    }
    var screenFrame by remember { mutableStateOf<Bitmap?>(null) }
    var screenStatus by remember { mutableStateOf("Conectando a pantalla de Maca OS...") }
    var screenQuality by remember { mutableStateOf("fast") }
    var cursorMode by remember { mutableStateOf(true) }
    var fullscreenLive by remember { mutableStateOf(false) }
    var streamRetry by remember { mutableIntStateOf(0) }

    DisposableEffect(session, subTab, screenQuality, streamRetry) {
        val s = session
        var closeStream: (() -> Unit)? = null
        if (subTab == 1 && s != null) {
            screenStatus = "Conectando (${screenQuality.uppercase()})..."
            closeStream = MacaApiClient.openScreenSocket(
                session = s,
                quality = screenQuality,
                onFrame = { bmp -> screenFrame = bmp },
                onError = { msg ->
                    screenStatus = msg
                    scope.launch {
                        delay(1800L)
                        if (subTab == 1) streamRetry++
                    }
                },
            )
        } else {
            screenFrame = null
        }
        onDispose { closeStream?.invoke() }
    }

    val isUrl = remember(kbText) {
        runCatching { NativeCore.isValidHttpUrl(kbText.trim()) }.getOrDefault(false)
    }

    fun cycleQuality() {
        screenQuality = when (screenQuality) {
            "fast" -> "balanced"
            "balanced" -> "hd"
            else -> "fast"
        }
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(horizontal = 14.dp, vertical = 6.dp),
        verticalArrangement = Arrangement.spacedBy(9.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(7.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            CeramicSegmentBar(
                leftLabel = "Trackpad",
                leftIcon = MacaIcons.Pad,
                rightLabel = "En Vivo PC",
                rightIcon = MacaIcons.Screen,
                selected = subTab,
                onSelect = onSubTabChange,
                modifier = Modifier.weight(1f),
            )

            if (subTab == 0) {
                Box(
                    modifier = Modifier
                        .clip(RoundedCornerShape(CeramicRadius.Control))
                        .background(CeramicColors.Card)
                        .border(1.dp, CeramicColors.BorderStrong, RoundedCornerShape(CeramicRadius.Control))
                        .clickable { sensitivityIdx = (sensitivityIdx + 1) % 3 }
                        .padding(horizontal = 10.dp, vertical = 10.dp),
                ) {
                    Text(
                        text = when (sensitivityIdx) {
                            0 -> "S·1"
                            2 -> "S·3"
                            else -> "S·2"
                        },
                        color = CeramicColors.Ink,
                        fontFamily = FontFamily.Monospace,
                        fontSize = 10.5.sp,
                        fontWeight = FontWeight.Bold,
                    )
                }
            }

            Box(
                modifier = Modifier
                    .clip(RoundedCornerShape(CeramicRadius.Control))
                    .background(if (useUdpMode) CeramicColors.AmberSoft else CeramicColors.Card)
                    .border(
                        1.dp,
                        if (useUdpMode) CeramicColors.Amber else CeramicColors.BorderStrong,
                        RoundedCornerShape(CeramicRadius.Control),
                    )
                    .clickable(onClick = onToggleTransport)
                    .padding(horizontal = 10.dp, vertical = 10.dp),
            ) {
                Text(
                    text = if (useUdpMode) "UDP" else "WS",
                    color = CeramicColors.Ink,
                    fontFamily = FontFamily.Monospace,
                    fontSize = 10.5.sp,
                    fontWeight = FontWeight.Bold,
                )
            }
        }

        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            OutlinedTextField(
                value = kbText,
                onValueChange = { kbText = it },
                placeholder = { Text("Escribir o abrir URL en PC…", color = CeramicColors.InkMuted, fontSize = 12.sp) },
                singleLine = true,
                modifier = Modifier.weight(1f),
                shape = RoundedCornerShape(CeramicRadius.Inner),
                colors = ceramicInputColors(),
            )
            Box(
                modifier = Modifier
                    .size(52.dp)
                    .clip(RoundedCornerShape(CeramicRadius.Inner))
                    .background(if (kbText.isNotBlank()) CeramicColors.Vermilion else CeramicColors.Ink)
                    .clickable {
                        val s = session ?: run { onToast("Enlaza tu PC primero"); return@clickable }
                        val payload = kbText.trim()
                        if (payload.isBlank()) return@clickable
                        kbText = ""
                        scope.launch(Dispatchers.IO) {
                            if (isUrl) {
                                val r = MacaApiClient.openUrlOnPc(s, payload)
                                withContext(Dispatchers.Main) {
                                    onToast(if (r.isSuccess) "Enlace abierto en ${s.hostName}" else "Error abriendo enlace")
                                }
                            } else {
                                MacaApiClient.sendKeyboardText(s, payload)
                            }
                        }
                    },
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    imageVector = if (isUrl) MacaIcons.Fullscreen else MacaIcons.Send,
                    contentDescription = if (isUrl) "Abrir en PC" else "Enviar texto",
                    tint = CeramicColors.VermilionInk,
                    modifier = Modifier.size(20.dp),
                )
            }
        }

        if (subTab == 0) {
            CeramicTrackpadSurface(
                connected = connected,
                transportLabel = if (useUdpMode) "UDP · 60 HZ" else "WS · 60 HZ",
                sensitivity = sensValue,
                onQueueMove = { dx, dy -> batcher.queueMove(dx, dy) },
                onQueueScroll = { dx, dy -> batcher.queueScroll(dx, dy) },
                onLeftClick = { scope.launch(Dispatchers.IO) { batcher.sendClick(1) } },
                onRightClick = { scope.launch(Dispatchers.IO) { batcher.sendClick(3) } },
                onDragStart = { scope.launch(Dispatchers.IO) { batcher.sendButtonDown(1) } },
                onDragEnd = { scope.launch(Dispatchers.IO) { batcher.sendButtonUp(1) } },
                modifier = Modifier.weight(1f),
            )
        } else {
            LivePcScreenViewer(
                frame = screenFrame,
                statusMsg = screenStatus,
                quality = screenQuality,
                cursorMode = cursorMode,
                isFullscreen = false,
                onToggleCursorMode = { cursorMode = !cursorMode },
                onCycleQuality = ::cycleQuality,
                onToggleFullscreen = { fullscreenLive = true },
                onQueueMove = { dx, dy -> batcher.queueMove(dx, dy) },
                onLeftClick = { scope.launch(Dispatchers.IO) { batcher.sendClick(1) } },
                onRightClick = { scope.launch(Dispatchers.IO) { batcher.sendClick(3) } },
                onAbsClick = { btn, nx, ny -> scope.launch(Dispatchers.IO) { batcher.sendAbsClick(btn, nx, ny) } },
                modifier = Modifier.weight(1f),
            )
        }

        // Botones de clic físicos en cerámica clara
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(7.dp),
        ) {
            CeramicPadKey("CLIC IZQ", light = true, modifier = Modifier.weight(1.4f)) {
                scope.launch(Dispatchers.IO) { batcher.sendClick(1) }
            }
            CeramicPadKey("MEDIO", light = true, modifier = Modifier.weight(0.8f)) {
                scope.launch(Dispatchers.IO) { batcher.sendClick(2) }
            }
            CeramicPadKey("CLIC DER", light = true, modifier = Modifier.weight(1.4f)) {
                scope.launch(Dispatchers.IO) { batcher.sendClick(3) }
            }
        }

        // Atajos físicos en grafito oscuro (ENTER destacado en cobalto)
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(5.dp),
        ) {
            val keys = listOf(
                "ESC" to "escape",
                "BORRAR" to "backspace",
                "ENTER" to "enter",
                "SUPER" to "super",
                "ALT+TAB" to "alt_tab",
            )
            for ((label, key) in keys) {
                CeramicPadKey(
                    label = label,
                    light = false,
                    accentCobalt = key == "enter",
                    modifier = Modifier.weight(1f),
                ) {
                    val s = session ?: return@CeramicPadKey
                    scope.launch(Dispatchers.IO) { MacaApiClient.sendKeyboardKey(s, key) }
                }
            }
        }
    }

    if (fullscreenLive && subTab == 1) {
        FullscreenLiveScreenDialog(
            frame = screenFrame,
            statusMsg = screenStatus,
            quality = screenQuality,
            cursorMode = cursorMode,
            onToggleCursorMode = { cursorMode = !cursorMode },
            onCycleQuality = ::cycleQuality,
            onQueueMove = { dx, dy -> batcher.queueMove(dx, dy) },
            onLeftClick = { scope.launch(Dispatchers.IO) { batcher.sendClick(1) } },
            onRightClick = { scope.launch(Dispatchers.IO) { batcher.sendClick(3) } },
            onAbsClick = { btn, nx, ny -> scope.launch(Dispatchers.IO) { batcher.sendAbsClick(btn, nx, ny) } },
            onDismiss = { fullscreenLive = false },
        )
    }
}

@Composable
private fun CeramicPadKey(
    label: String,
    light: Boolean,
    accentCobalt: Boolean = false,
    modifier: Modifier = Modifier,
    onClick: () -> Unit,
) {
    val bg = when {
        accentCobalt -> CeramicColors.Cobalt
        light -> CeramicColors.Card
        else -> CeramicColors.Graphite
    }
    val border = when {
        accentCobalt -> CeramicColors.Cobalt
        light -> CeramicColors.BorderStrong
        else -> CeramicColors.GraphiteBorder
    }
    val fg = when {
        accentCobalt -> CeramicColors.CobaltInk
        light -> CeramicColors.Ink
        else -> CeramicColors.GraphiteInk
    }

    Box(
        modifier = modifier
            .height(38.dp)
            .clip(RoundedCornerShape(CeramicRadius.Control))
            .background(bg)
            .border(1.dp, border, RoundedCornerShape(CeramicRadius.Control))
            .clickable(onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            text = label,
            color = fg,
            fontFamily = FontFamily.Monospace,
            fontSize = 9.5.sp,
            fontWeight = FontWeight.Bold,
            maxLines = 1,
        )
    }
}

/* =========================================================================
   PANTALLA 3: APPS Y MACROS DE MACA OS
   ========================================================================= */
@Composable
fun AppsScreen(
    session: PairedSession?,
    online: Boolean,
    macros: List<PcMacro>,
    installedApps: List<InstalledAppInfo>,
    syncedApps: Set<String>,
    onToggleSyncedApp: (String, Boolean) -> Unit,
    onRunMacro: (PcMacro) -> Unit,
) {
    var mode by remember { mutableIntStateOf(0) }
    var search by remember { mutableStateOf("") }
    val fallbackMacros = remember {
        listOf(
            PcMacro("files", "Archivos", "folder"),
            PcMacro("settings", "Ajustes", "sliders"),
            PcMacro("store", "Tienda Maca", "bag"),
            PcMacro("terminal", "Terminal", "terminal"),
            PcMacro("mic_mute", "Micrófono", "mic"),
            PcMacro("screenshot", "Capturar", "camera"),
            PcMacro("ws_prev", "Espacio ←", "left"),
            PcMacro("ws_next", "Espacio →", "right"),
        )
    }
    val listToShow = if (macros.isNotEmpty()) macros else fallbackMacros
    val filteredPhoneApps = remember(installedApps, search) {
        val q = search.trim().lowercase()
        if (q.isBlank()) installedApps
        else installedApps.filter { it.label.lowercase().contains(q) || it.packageName.lowercase().contains(q) }
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(horizontal = 14.dp, vertical = 6.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        CeramicSegmentBar(
            leftLabel = "Apps Maca OS",
            leftIcon = MacaIcons.Screen,
            rightLabel = "Apps móvil (${installedApps.size})",
            rightIcon = MacaIcons.Apps,
            selected = mode,
            onSelect = { mode = it },
            modifier = Modifier.fillMaxWidth(),
        )

        if (mode == 0) {
            LazyColumn(verticalArrangement = Arrangement.spacedBy(9.dp)) {
                val pairs = listToShow.chunked(2)
                items(pairs) { rowItems ->
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(9.dp),
                    ) {
                        for (m in rowItems) {
                            CeramicActionTile(
                                title = m.label,
                                subtitle = if (online) "Abrir en ${session?.hostName ?: "PC"}" else "Enlazar PC",
                                icon = when (m.id) {
                                    "files" -> MacaIcons.Files
                                    "screenshot" -> MacaIcons.Shutter
                                    else -> MacaIcons.Screen
                                },
                                activeDot = if (online) CeramicColors.Jade else CeramicColors.Amber,
                                modifier = Modifier.weight(1f),
                                onClick = { onRunMacro(m) },
                            )
                        }
                        if (rowItems.size == 1) Spacer(Modifier.weight(1f))
                    }
                }
            }
        } else {
            OutlinedTextField(
                value = search,
                onValueChange = { search = it },
                placeholder = { Text("Buscar app instalada (${syncedApps.size} activas)…", color = CeramicColors.InkMuted, fontSize = 12.sp) },
                singleLine = true,
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(CeramicRadius.Inner),
                colors = ceramicInputColors(),
            )
            LazyColumn(verticalArrangement = Arrangement.spacedBy(7.dp)) {
                items(filteredPhoneApps, key = { it.packageName }) { app ->
                    val enabled = syncedApps.contains(app.packageName)
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(14.dp))
                            .background(CeramicColors.Card)
                            .border(1.dp, CeramicColors.Border, RoundedCornerShape(14.dp))
                            .padding(horizontal = 14.dp, vertical = 8.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Column(modifier = Modifier.weight(1f)) {
                            Text(app.label, color = CeramicColors.Ink, fontWeight = FontWeight.SemiBold, fontSize = 13.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
                            Text(app.packageName, color = CeramicColors.InkMuted, fontFamily = FontFamily.Monospace, fontSize = 10.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        }
                        Spacer(Modifier.width(10.dp))
                        Switch(
                            checked = enabled,
                            onCheckedChange = { onToggleSyncedApp(app.packageName, it) },
                            colors = SwitchDefaults.colors(
                                checkedThumbColor = CeramicColors.Card,
                                checkedTrackColor = CeramicColors.Jade,
                                uncheckedThumbColor = CeramicColors.Card,
                                uncheckedTrackColor = CeramicColors.Track,
                                uncheckedBorderColor = CeramicColors.BorderStrong,
                            ),
                        )
                    }
                }
            }
        }
    }
}

/* =========================================================================
   PANTALLA 4: ARCHIVOS Y PORTAPAPELES
   ========================================================================= */
@Composable
fun FilesClipboardScreen(
    session: PairedSession?,
    pcFiles: List<PcFileItem>,
    clipHistory: List<ClipboardHistoryItem>,
    onPickFiles: () -> Unit,
    onDownloadPcFile: (PcFileItem) -> Unit,
    onSendText: (String) -> Unit,
    onOpenUrlOnPc: (String) -> Unit,
    onCopyLocal: (String) -> Unit,
) {
    var clipInput by remember { mutableStateOf("") }
    val sharedFromPc = remember(pcFiles) { pcFiles.filter { it.direction == "shared" || it.direction.isBlank() } }
    val isUrl = remember(clipInput) {
        runCatching { NativeCore.isValidHttpUrl(clipInput.trim()) }.getOrDefault(false)
    }

    LazyColumn(
        contentPadding = PaddingValues(horizontal = 14.dp, vertical = 6.dp),
        verticalArrangement = Arrangement.spacedBy(11.dp),
    ) {
        item {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(CeramicRadius.Card))
                    .background(CeramicColors.Cobalt)
                    .clickable(onClick = onPickFiles)
                    .padding(18.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text(
                        text = "Enviar archivos a ${session?.hostName ?: "Maca OS"}",
                        color = CeramicColors.CobaltInk,
                        fontSize = 16.sp,
                        fontWeight = FontWeight.Bold,
                    )
                    Text(
                        text = "Fotos, documentos o desde Compartir → Maca Connect",
                        color = CeramicColors.CobaltInk.copy(alpha = 0.84f),
                        fontSize = 11.5.sp,
                    )
                }
                Spacer(Modifier.width(12.dp))
                Box(
                    modifier = Modifier
                        .size(44.dp)
                        .clip(RoundedCornerShape(CeramicRadius.Inner))
                        .background(CeramicColors.Canvas),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(MacaIcons.Upload, contentDescription = "Subir", tint = CeramicColors.Ink, modifier = Modifier.size(21.dp))
                }
            }
        }

        if (sharedFromPc.isNotEmpty()) {
            item {
                Text(
                    "DISPONIBLES DESDE TU PC (${sharedFromPc.size})",
                    color = CeramicColors.InkMuted,
                    fontFamily = FontFamily.Monospace,
                    fontSize = 10.sp,
                    fontWeight = FontWeight.Bold,
                )
            }
            items(sharedFromPc) { item ->
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(15.dp))
                        .background(CeramicColors.Card)
                        .border(1.dp, CeramicColors.Border, RoundedCornerShape(15.dp))
                        .clickable { onDownloadPcFile(item) }
                        .padding(horizontal = 14.dp, vertical = 12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Column(modifier = Modifier.weight(1f)) {
                        Text(item.name, color = CeramicColors.Ink, fontSize = 13.sp, fontWeight = FontWeight.SemiBold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        Text("${fmtBytes(item.sizeBytes)} · Toca para descargar", color = CeramicColors.InkSecondary, fontSize = 10.5.sp)
                    }
                    Spacer(Modifier.width(8.dp))
                    Box(
                        modifier = Modifier
                            .size(34.dp)
                            .clip(RoundedCornerShape(9.dp))
                            .background(CeramicColors.CardSubtle),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(MacaIcons.Download, contentDescription = "Descargar", tint = CeramicColors.Cobalt, modifier = Modifier.size(18.dp))
                    }
                }
            }
        }

        item {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(CeramicRadius.Card))
                    .background(CeramicColors.Card)
                    .border(1.dp, CeramicColors.Border, RoundedCornerShape(CeramicRadius.Card))
                    .padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Text(
                    "PORTAPAPELES Y ENLACES",
                    color = CeramicColors.InkMuted,
                    fontFamily = FontFamily.Monospace,
                    fontSize = 10.sp,
                    fontWeight = FontWeight.Bold,
                )
                OutlinedTextField(
                    value = clipInput,
                    onValueChange = { clipInput = it },
                    placeholder = { Text("Pega texto, código o URL para enviar a tu PC…", color = CeramicColors.InkMuted, fontSize = 12.sp) },
                    modifier = Modifier.fillMaxWidth(),
                    shape = RoundedCornerShape(CeramicRadius.Inner),
                    colors = ceramicInputColors(),
                )
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.End),
                ) {
                    if (isUrl) {
                        Button(
                            onClick = {
                                onOpenUrlOnPc(clipInput.trim())
                                clipInput = ""
                            },
                            shape = RoundedCornerShape(CeramicRadius.Pill),
                            colors = ButtonDefaults.buttonColors(containerColor = CeramicColors.Cobalt, contentColor = CeramicColors.CobaltInk),
                        ) {
                            Text("Abrir en PC", fontWeight = FontWeight.Bold, fontSize = 12.sp)
                        }
                    }
                    Button(
                        onClick = {
                            if (clipInput.isNotBlank()) {
                                onSendText(clipInput)
                                clipInput = ""
                            }
                        },
                        shape = RoundedCornerShape(CeramicRadius.Pill),
                        colors = ButtonDefaults.buttonColors(containerColor = CeramicColors.Ink, contentColor = CeramicColors.Canvas),
                    ) {
                        Text("Copiar al PC", fontWeight = FontWeight.Bold, fontSize = 12.sp)
                    }
                }
            }
        }

        if (clipHistory.isNotEmpty()) {
            item {
                Text(
                    "HISTORIAL RECIENTE",
                    color = CeramicColors.InkMuted,
                    fontFamily = FontFamily.Monospace,
                    fontSize = 10.sp,
                    fontWeight = FontWeight.Bold,
                )
            }
            items(clipHistory.take(12)) { item ->
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(14.dp))
                        .background(CeramicColors.Card)
                        .border(1.dp, CeramicColors.Border, RoundedCornerShape(14.dp))
                        .clickable { onCopyLocal(item.text) }
                        .padding(13.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Column(modifier = Modifier.weight(1f)) {
                        Text(item.source.uppercase(), color = CeramicColors.Cobalt, fontFamily = FontFamily.Monospace, fontSize = 9.5.sp, fontWeight = FontWeight.Bold)
                        Spacer(Modifier.height(3.dp))
                        Text(item.text, color = CeramicColors.Ink, fontSize = 12.5.sp, maxLines = 3, overflow = TextOverflow.Ellipsis)
                    }
                    Spacer(Modifier.width(10.dp))
                    Icon(MacaIcons.Copy, contentDescription = "Copiar", tint = CeramicColors.InkSecondary, modifier = Modifier.size(17.dp))
                }
            }
        }
    }
}

/* =========================================================================
   PANTALLA 5: ENLACE QR / PIN Y WIDGETS DE PANTALLA DE INICIO
   ========================================================================= */
@Composable
fun LinkAndWidgetsScreen(
    session: PairedSession?,
    online: Boolean,
    rustVersion: String,
    discoveredHosts: List<DiscoveredHost>,
    onPair: (String, Int, String, (String?) -> Unit) -> Unit,
    onDisconnect: () -> Unit,
    onPinDeckWidget: () -> Unit,
    onPinStatusWidget: () -> Unit,
) {
    var hostInput by remember { mutableStateOf(session?.host ?: "") }
    var portInput by remember { mutableStateOf((session?.port ?: 47291).toString()) }
    var pinInput by remember { mutableStateOf("") }
    var pairing by remember { mutableStateOf(false) }
    var errorMsg by remember { mutableStateOf<String?>(null) }
    var showQrScanner by remember { mutableStateOf(false) }
    val camPermLauncher = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        if (granted) showQrScanner = true
        else errorMsg = "Permiso de cámara denegado. Puedes escribir el PIN manualmente."
    }

    LaunchedEffect(discoveredHosts.size) {
        if (hostInput.isBlank() && discoveredHosts.isNotEmpty()) {
            hostInput = discoveredHosts.first().host
            portInput = discoveredHosts.first().port.toString()
        }
    }

    LazyColumn(
        contentPadding = PaddingValues(horizontal = 14.dp, vertical = 6.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        item {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(CeramicRadius.Card))
                    .background(CeramicColors.Card)
                    .border(1.dp, CeramicColors.Border, RoundedCornerShape(CeramicRadius.Card))
                    .padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        "ENLAZAR CON MACA OS",
                        color = CeramicColors.InkMuted,
                        fontFamily = FontFamily.Monospace,
                        fontSize = 10.sp,
                        fontWeight = FontWeight.Bold,
                    )
                    if (session != null) {
                        Box(
                            modifier = Modifier
                                .clip(RoundedCornerShape(CeramicRadius.Pill))
                                .background(CeramicColors.VermilionSoft)
                                .clickable(onClick = onDisconnect)
                                .padding(horizontal = 10.dp, vertical = 4.dp),
                        ) {
                            Text("Desconectar", color = CeramicColors.Vermilion, fontSize = 11.sp, fontWeight = FontWeight.Bold)
                        }
                    }
                }

                if (discoveredHosts.isNotEmpty()) {
                    Text("Equipos detectados en tu Wi-Fi:", color = CeramicColors.Jade, fontSize = 11.5.sp, fontWeight = FontWeight.SemiBold)
                    discoveredHosts.forEach { d ->
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(CeramicRadius.Inner))
                                .background(CeramicColors.CardSubtle)
                                .border(1.dp, CeramicColors.Cobalt.copy(alpha = 0.4f), RoundedCornerShape(CeramicRadius.Inner))
                                .clickable {
                                    hostInput = d.host
                                    portInput = d.port.toString()
                                }
                                .padding(horizontal = 12.dp, vertical = 10.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Column {
                                Text(d.name, color = CeramicColors.Ink, fontSize = 13.sp, fontWeight = FontWeight.Bold)
                                Text("${d.host}:${d.port}", color = CeramicColors.Cobalt, fontFamily = FontFamily.Monospace, fontSize = 10.5.sp)
                            }
                            Text("USAR", color = CeramicColors.Cobalt, fontFamily = FontFamily.Monospace, fontSize = 11.sp, fontWeight = FontWeight.Bold)
                        }
                    }
                }

                Button(
                    onClick = { camPermLauncher.launch(Manifest.permission.CAMERA) },
                    shape = RoundedCornerShape(CeramicRadius.Inner),
                    modifier = Modifier.fillMaxWidth().height(46.dp),
                    colors = ButtonDefaults.buttonColors(containerColor = CeramicColors.Cobalt, contentColor = CeramicColors.CobaltInk),
                ) {
                    Icon(MacaIcons.Qr, contentDescription = null, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(8.dp))
                    Text("Escanear código QR con cámara", fontWeight = FontWeight.Bold, fontSize = 13.sp)
                }

                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedTextField(
                        value = hostInput,
                        onValueChange = { hostInput = it },
                        label = { Text("IP de tu PC", fontSize = 11.sp) },
                        singleLine = true,
                        modifier = Modifier.weight(1.7f),
                        shape = RoundedCornerShape(CeramicRadius.Inner),
                        colors = ceramicInputColors(),
                    )
                    OutlinedTextField(
                        value = portInput,
                        onValueChange = { portInput = it },
                        label = { Text("Puerto", fontSize = 11.sp) },
                        singleLine = true,
                        modifier = Modifier.weight(0.9f),
                        shape = RoundedCornerShape(CeramicRadius.Inner),
                        colors = ceramicInputColors(),
                    )
                }

                OutlinedTextField(
                    value = pinInput,
                    onValueChange = { pinInput = it },
                    label = { Text("PIN de 6 dígitos (o enlace QR)", fontSize = 11.sp) },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth(),
                    shape = RoundedCornerShape(CeramicRadius.Inner),
                    colors = ceramicInputColors(),
                )

                if (errorMsg != null) {
                    Text(errorMsg!!, color = CeramicColors.Vermilion, fontSize = 11.5.sp, fontWeight = FontWeight.Medium)
                }

                Button(
                    onClick = {
                        val (h, p, code) = MacaApiClient.parsePairingInput(hostInput, portInput, pinInput)
                        if (h.isBlank() || code.isBlank()) {
                            errorMsg = "Escribe la IP de tu PC y el PIN de 6 dígitos que muestra Maca Connect."
                            return@Button
                        }
                        pairing = true
                        errorMsg = null
                        onPair(h, p, code) { err ->
                            pairing = false
                            errorMsg = err
                        }
                    },
                    enabled = !pairing,
                    shape = RoundedCornerShape(CeramicRadius.Inner),
                    modifier = Modifier.fillMaxWidth().height(44.dp),
                    colors = ButtonDefaults.buttonColors(containerColor = CeramicColors.Ink, contentColor = CeramicColors.Canvas),
                ) {
                    Text(if (pairing) "Enlazando…" else "Conectar con Maca OS", fontWeight = FontWeight.Bold, fontSize = 13.sp)
                }
            }
        }

        item {
            Text(
                "WIDGETS PARA TU PANTALLA DE INICIO",
                color = CeramicColors.InkMuted,
                fontFamily = FontFamily.Monospace,
                fontSize = 10.sp,
                fontWeight = FontWeight.Bold,
            )
        }

        item {
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                CeramicSecondaryChip(
                    title = "Control 4×2",
                    subtitle = "Música y bloqueo",
                    icon = MacaIcons.Deck,
                    modifier = Modifier.weight(1f),
                    onClick = onPinDeckWidget,
                )
                CeramicActionTile(
                    title = "Telemetría 2×2",
                    subtitle = "CPU y RAM en vivo",
                    icon = MacaIcons.Screen,
                    activeDot = CeramicColors.Jade,
                    modifier = Modifier.weight(1f),
                    onClick = onPinStatusWidget,
                )
            }
        }

        item {
            Text(
                text = "Motor $rustVersion · ${if (online) "Enlace activo (${session?.host})" else "Sin conexión activa"}",
                color = CeramicColors.InkMuted,
                fontFamily = FontFamily.Monospace,
                fontSize = 10.sp,
            )
        }
    }

    if (showQrScanner) {
        QrScannerDialog(
            onScanned = { scanned ->
                showQrScanner = false
                val (h, pPort, code) = MacaApiClient.parsePairingInput(hostInput, portInput, scanned)
                if (h.isNotBlank()) hostInput = h
                portInput = pPort.toString()
                if (code.isNotBlank()) {
                    pinInput = code
                    pairing = true
                    errorMsg = null
                    onPair(h, pPort, code) { err ->
                        pairing = false
                        errorMsg = err
                    }
                } else {
                    errorMsg = "El QR escaneado no contiene un código de Maca Connect."
                }
            },
            onDismiss = { showQrScanner = false },
        )
    }
}

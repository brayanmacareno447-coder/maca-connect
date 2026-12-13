package org.macaos.connect

import android.appwidget.AppWidgetManager
import android.content.ClipData
import android.content.ClipboardManager
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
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
import org.macaos.connect.data.AudioSinkItem
import org.macaos.connect.data.ClipboardHistoryItem
import org.macaos.connect.data.ConnectPrefs
import org.macaos.connect.data.DiscoveredHost
import org.macaos.connect.data.MacaApiClient
import org.macaos.connect.data.PairedSession
import org.macaos.connect.data.PcFileItem
import org.macaos.connect.data.PcMacro
import org.macaos.connect.data.PcMediaStatus
import org.macaos.connect.data.PcSystemStats
import org.macaos.connect.data.TrackpadBatcher
import org.macaos.connect.ui.components.AudioSinksDialog
import org.macaos.connect.ui.components.CeramicBottomBar
import org.macaos.connect.ui.components.CeramicNavItem
import org.macaos.connect.ui.components.MacaIcons
import org.macaos.connect.ui.components.PowerControlDialog
import org.macaos.connect.ui.components.ScreenshotPreviewDialog
import org.macaos.connect.ui.screens.AppsScreen
import org.macaos.connect.ui.screens.DeckScreen
import org.macaos.connect.ui.screens.FilesClipboardScreen
import org.macaos.connect.ui.screens.LinkAndWidgetsScreen
import org.macaos.connect.ui.screens.TrackpadAndScreenView
import org.macaos.connect.ui.theme.CeramicColors
import org.macaos.connect.ui.theme.CeramicRadius
import org.macaos.connect.ui.theme.CeramicTactileTheme
import org.macaos.connect.widget.MacaDeckWidgetProvider
import org.macaos.connect.widget.MacaStatusWidgetProvider
import java.net.URL

data class InstalledAppInfo(
    val label: String,
    val packageName: String,
)

class MainActivity : ComponentActivity() {
    private val deepLinkState = mutableStateOf<String?>(null)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        extractDeepLink(intent)

        val sharedUri: Uri? = if (intent?.action == Intent.ACTION_SEND) {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                intent.getParcelableExtra(Intent.EXTRA_STREAM, Uri::class.java)
            } else {
                @Suppress("DEPRECATION")
                intent.getParcelableExtra(Intent.EXTRA_STREAM)
            }
        } else null

        val rustCoreVersion = runCatching { NativeCore.coreVersion() }
            .getOrElse { "JNI no disponible" }
        val installedApps = loadLaunchableApps(this)

        setContent {
            CeramicTactileTheme {
                MacaConnectMobileApp(
                    rustVersion = rustCoreVersion,
                    installedApps = installedApps,
                    incomingShareUri = sharedUri,
                    incomingPairUri = deepLinkState.value,
                    onConsumePairUri = { deepLinkState.value = null },
                )
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        extractDeepLink(intent)
    }

    private fun extractDeepLink(i: Intent?) {
        val data = i?.dataString ?: return
        if (data.startsWith("macaconnect://") || data.contains("pair=") || data.contains("code=")) {
            deepLinkState.value = data
        }
    }
}

private fun loadLaunchableApps(context: Context): List<InstalledAppInfo> {
    val pm = context.packageManager
    val intent = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER)
    return runCatching {
        pm.queryIntentActivities(intent, 0)
            .mapNotNull { ri ->
                val pkg = ri.activityInfo?.packageName ?: return@mapNotNull null
                if (pkg == context.packageName) return@mapNotNull null
                val label = ri.loadLabel(pm)?.toString()?.trim().orEmpty().ifBlank { pkg }
                InstalledAppInfo(label = label, packageName = pkg)
            }
            .distinctBy { it.packageName }
            .sortedBy { it.label.lowercase() }
    }.getOrDefault(emptyList())
}

private fun pinHomeWidget(context: Context, providerClass: Class<*>) {
    val mgr = AppWidgetManager.getInstance(context)
    if (mgr.isRequestPinAppWidgetSupported) {
        val ok = mgr.requestPinAppWidget(ComponentName(context, providerClass), null, null)
        if (!ok) Toast.makeText(context, "Añádelo desde la pantalla de inicio → Widgets", Toast.LENGTH_SHORT).show()
    } else {
        Toast.makeText(context, "Mantén pulsado tu fondo de pantalla → Widgets → Maca Connect", Toast.LENGTH_LONG).show()
    }
}

private fun notifyWidgets(context: Context) {
    val mgr = AppWidgetManager.getInstance(context)
    listOf(MacaDeckWidgetProvider::class.java, MacaStatusWidgetProvider::class.java).forEach { cls ->
        val ids = mgr.getAppWidgetIds(ComponentName(context, cls))
        if (ids.isNotEmpty()) {
            val intent = Intent(context, cls).apply {
                action = AppWidgetManager.ACTION_APPWIDGET_UPDATE
                putExtra(AppWidgetManager.EXTRA_APPWIDGET_IDS, ids)
            }
            context.sendBroadcast(intent)
        }
    }
}

@Composable
private fun MacaConnectMobileApp(
    rustVersion: String,
    installedApps: List<InstalledAppInfo>,
    incomingShareUri: Uri?,
    incomingPairUri: String?,
    onConsumePairUri: () -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val trackpadBatcher = remember { TrackpadBatcher() }

    var session by remember { mutableStateOf(ConnectPrefs.load(context)) }
    var online by remember { mutableStateOf(false) }
    var wsConnected by remember { mutableStateOf(false) }
    var wsReconnectTick by remember { mutableIntStateOf(0) }
    var selectedTab by remember { mutableIntStateOf(if (session == null) 4 else 0) }
    var padSubTab by remember { mutableIntStateOf(0) }
    var useUdpMode by remember { mutableStateOf(false) }
    var faderMode by remember { mutableStateOf("vol") } // "vol" | "bright"
    var faderOverride by remember { mutableStateOf<Int?>(null) }

    var stats by remember { mutableStateOf(PcSystemStats()) }
    val cpuHistory = remember { mutableStateListOf<Float>() }
    val ramHistory = remember { mutableStateListOf<Float>() }

    var media by remember { mutableStateOf(PcMediaStatus()) }
    var coverBitmap by remember { mutableStateOf<Bitmap?>(null) }
    var lastArtKey by remember { mutableStateOf("") }
    var macros by remember { mutableStateOf<List<PcMacro>>(emptyList()) }
    var pcFiles by remember { mutableStateOf<List<PcFileItem>>(emptyList()) }
    var clipHistory by remember { mutableStateOf<List<ClipboardHistoryItem>>(emptyList()) }
    var syncedApps by remember { mutableStateOf(ConnectPrefs.loadSyncedApps(context)) }
    val discoveredHosts = remember { mutableStateListOf<DiscoveredHost>() }

    var screenshotBmp by remember { mutableStateOf<Bitmap?>(null) }
    var showAudioDialog by remember { mutableStateOf(false) }
    var audioSinks by remember { mutableStateOf<List<AudioSinkItem>>(emptyList()) }
    var showPowerDialog by remember { mutableStateOf(false) }

    fun toast(msg: String) = Toast.makeText(context, msg, Toast.LENGTH_SHORT).show()

    LaunchedEffect(useUdpMode) {
        trackpadBatcher.useUdp = useUdpMode
    }

    // Vaciado del Trackpad a 60 Hz en IO
    LaunchedEffect(Unit) {
        withContext(Dispatchers.IO) {
            while (true) {
                trackpadBatcher.flushOnce()
                delay(16L)
            }
        }
    }

    // Descubrimiento mDNS en Wi-Fi local
    DisposableEffect(Unit) {
        val stop = MacaApiClient.startMdnsDiscovery(context) { found ->
            scope.launch(Dispatchers.Main) {
                if (discoveredHosts.none { it.host == found.host && it.port == found.port }) {
                    discoveredHosts.add(found)
                }
            }
        }
        onDispose { stop() }
    }

    // Reconexión automática de WebSocket
    LaunchedEffect(session, wsConnected) {
        if (session != null && !wsConnected) {
            delay(2800L)
            if (!wsConnected) wsReconnectTick++
        }
    }

    // Deep-link desde QR (macaconnect://pair)
    LaunchedEffect(incomingPairUri) {
        val raw = incomingPairUri ?: return@LaunchedEffect
        onConsumePairUri()
        val (h, pPort, code) = MacaApiClient.parsePairingInput("", "47291", raw)
        if (h.isNotBlank() && code.isNotBlank()) {
            toast("Enlazando con $h…")
            val res = withContext(Dispatchers.IO) { MacaApiClient.pairExchange(h, pPort, code) }
            res.onSuccess { paired ->
                ConnectPrefs.save(context, paired)
                session = paired
                online = true
                notifyWidgets(context)
                toast("Enlazado con ${paired.hostName}")
                selectedTab = 0
            }.onFailure { err ->
                toast("No se pudo enlazar: ${err.message}")
                selectedTab = 4
            }
        }
    }

    // WebSocket persistente (/api/ws) + UDP Rust opcional
    DisposableEffect(session, wsReconnectTick) {
        val s = session
        var ctrlWs: WebSocket? = null
        if (s != null && s.isValid) {
            if (s.tagHex.length == 16) {
                runCatching { NativeCore.udpConfigure(s.host, s.udpPort, s.tagHex) }
            }
            ctrlWs = MacaApiClient.openControlSocket(
                session = s,
                onStateChange = { up ->
                    scope.launch(Dispatchers.Main) {
                        wsConnected = up
                        if (up) online = true
                    }
                },
                onEventJson = { ev ->
                    val type = ev.optString("type")
                    scope.launch(Dispatchers.Main) {
                        when (type) {
                            "media_updated" -> {
                                media = PcMediaStatus(
                                    status = ev.optString("status", ""),
                                    title = ev.optString("title", "").ifBlank { "Sin reproducción" },
                                    artist = ev.optString("artist", "").ifBlank { "Audio de Maca OS" },
                                    artUrl = ev.optString("art_url", ""),
                                    hasLocalArt = ev.optBoolean("has_local_art", false),
                                    volumePercent = ev.optInt("volume_percent", media.volumePercent),
                                    muted = ev.optBoolean("muted", media.muted),
                                    positionSecs = ev.optDouble("position_secs", media.positionSecs),
                                    lengthSecs = ev.optDouble("length_secs", media.lengthSecs),
                                )
                                stats = stats.copy(volumePercent = media.volumePercent, muted = media.muted)
                            }
                            "clipboard_updated" -> {
                                withContext(Dispatchers.IO) {
                                    MacaApiClient.fetchClipboardHistory(s).onSuccess { clipHistory = it }
                                }
                            }
                            "files_updated" -> {
                                withContext(Dispatchers.IO) {
                                    MacaApiClient.fetchFiles(s).onSuccess { pcFiles = it }
                                }
                            }
                        }
                    }
                },
            )
            trackpadBatcher.attachWebSocket(ctrlWs)
        } else {
            trackpadBatcher.attachWebSocket(null)
            runCatching { NativeCore.udpClose() }
            wsConnected = false
            online = false
        }
        onDispose {
            trackpadBatcher.attachWebSocket(null)
            ctrlWs?.close(1000, "dispose")
        }
    }

    // Carátula real: local (/api/media/art) + respaldo HTTPS (Spotify / YouTube / navegador)
    LaunchedEffect(session, media.title, media.hasLocalArt, media.artUrl) {
        val s = session ?: return@LaunchedEffect
        val key = "${media.title}|${media.hasLocalArt}|${media.artUrl}"
        if (key == lastArtKey) return@LaunchedEffect
        lastArtKey = key
        coverBitmap = withContext(Dispatchers.IO) {
            val localBmp = if (media.hasLocalArt) MacaApiClient.fetchMediaArt(s) else null
            if (localBmp != null) {
                localBmp
            } else if (media.artUrl.startsWith("http://", true) || media.artUrl.startsWith("https://", true)) {
                runCatching {
                    val conn = URL(media.artUrl).openConnection().apply {
                        connectTimeout = 3500
                        readTimeout = 3500
                    }
                    conn.getInputStream().use { BitmapFactory.decodeStream(it) }
                }.getOrNull()
            } else {
                null
            }
        }
    }

    // Sondeo tolerante a fallos + curva de telemetría + reporte de batería del móvil
    LaunchedEffect(session) {
        val s = session ?: run {
            online = false
            return@LaunchedEffect
        }
        var failStreak = 0
        var tick = 0
        while (true) {
            val st = withContext(Dispatchers.IO) { MacaApiClient.fetchStats(s) }
            if (st.isSuccess) {
                failStreak = 0
                val fresh = st.getOrThrow()
                stats = fresh
                online = true

                cpuHistory.add(fresh.cpuPercent.coerceIn(0f, 100f))
                val ramPct = if (fresh.ramTotalGb > 0f) {
                    ((fresh.ramUsedGb / fresh.ramTotalGb) * 100f).coerceIn(0f, 100f)
                } else 0f
                ramHistory.add(ramPct)
                if (cpuHistory.size > 24) cpuHistory.removeAt(0)
                if (ramHistory.size > 24) ramHistory.removeAt(0)

                withContext(Dispatchers.IO) {
                    if (tick == 0 || tick % 2 == 0) {
                        MacaApiClient.fetchMedia(s).onSuccess { media = it }
                    }
                    if (tick == 0 || tick % 4 == 0) {
                        MacaApiClient.pushPhoneTelemetry(context, s)
                    }
                    if (tick == 0 || macros.isEmpty()) {
                        MacaApiClient.fetchMacros(s).onSuccess { macros = it }
                    }
                    if (tick == 0 || tick % 3 == 0) {
                        MacaApiClient.fetchFiles(s).onSuccess { pcFiles = it }
                        MacaApiClient.fetchClipboardHistory(s).onSuccess { clipHistory = it }
                    }
                    if (s.tagHex.length != 16) {
                        MacaApiClient.fetchUdpInfo(s).onSuccess { (uPort, hex) ->
                            val updated = s.copy(udpPort = uPort, tagHex = hex)
                            ConnectPrefs.save(context, updated)
                            runCatching { NativeCore.udpConfigure(updated.host, uPort, hex) }
                        }
                    }
                }
            } else {
                failStreak++
                if (failStreak >= 3 && !wsConnected) {
                    online = false
                }
            }
            tick++
            delay(3000L)
        }
    }

    // Reloj de progreso local mientras suena música
    LaunchedEffect(media.status, media.lengthSecs) {
        while (media.status.equals("playing", ignoreCase = true) && media.lengthSecs > 0.0) {
            delay(1000L)
            media = media.copy(positionSecs = (media.positionSecs + 1.0).coerceAtMost(media.lengthSecs))
        }
    }

    // Compartir → Maca Connect
    LaunchedEffect(incomingShareUri, session) {
        val uri = incomingShareUri ?: return@LaunchedEffect
        val s = session ?: return@LaunchedEffect
        toast("Enviando archivo a ${s.hostName}…")
        val res = withContext(Dispatchers.IO) { MacaApiClient.uploadUri(context, s, uri) }
        res.onSuccess { toast("Enviado a Maca OS: $it") }
            .onFailure { toast("No se pudo enviar: ${it.message}") }
    }

    val filePicker = rememberLauncherForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) { uris ->
        val s = session
        if (uris.isEmpty()) return@rememberLauncherForActivityResult
        if (s == null) {
            toast("Primero enlaza tu PC en la pestaña Enlace")
            selectedTab = 4
            return@rememberLauncherForActivityResult
        }
        scope.launch {
            var ok = 0
            for (u in uris) {
                val r = withContext(Dispatchers.IO) { MacaApiClient.uploadUri(context, s, u) }
                if (r.isSuccess) ok++
            }
            toast(if (ok > 0) "$ok archivo(s) enviados a Maca OS" else "Error al enviar archivo(s)")
        }
    }

    val navItems = remember {
        listOf(
            CeramicNavItem("Deck", MacaIcons.Deck),
            CeramicNavItem("Pad", MacaIcons.Pad),
            CeramicNavItem("Apps", MacaIcons.Apps),
            CeramicNavItem("Archivos", MacaIcons.Files),
            CeramicNavItem("Enlace", MacaIcons.Link),
        )
    }

    Scaffold(
        containerColor = CeramicColors.Canvas,
        topBar = {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .background(CeramicColors.Canvas)
                    .statusBarsPadding()
                    .padding(horizontal = 16.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        Box(
                            modifier = Modifier
                                .size(7.dp)
                                .clip(CircleShape)
                                .background(
                                    when {
                                        online -> CeramicColors.Jade
                                        session != null -> CeramicColors.Amber
                                        else -> CeramicColors.Vermilion
                                    },
                                ),
                        )
                        Text(
                            text = when {
                                online -> "${session?.hostName ?: "maca-os"} · ENLAZADO"
                                session != null -> "${session?.hostName ?: "maca-os"} · RECONECTANDO"
                                else -> "SIN PC ENLAZADA"
                            },
                            color = CeramicColors.InkSecondary,
                            fontFamily = FontFamily.Monospace,
                            fontSize = 10.sp,
                            fontWeight = FontWeight.Bold,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    Text(
                        text = "Maca Connect",
                        color = CeramicColors.Ink,
                        fontSize = 20.sp,
                        fontWeight = FontWeight.ExtraBold,
                        letterSpacing = (-0.5).sp,
                    )
                }

                Row(
                    modifier = Modifier
                        .clip(RoundedCornerShape(CeramicRadius.Pill))
                        .background(CeramicColors.Card)
                        .border(1.dp, CeramicColors.BorderStrong, RoundedCornerShape(CeramicRadius.Pill))
                        .clickable { selectedTab = 4 }
                        .padding(horizontal = 11.dp, vertical = 7.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    Text(
                        text = if (online) "WI-FI" else "Enlazar",
                        color = if (online) CeramicColors.Jade else CeramicColors.Cobalt,
                        fontFamily = FontFamily.Monospace,
                        fontSize = 10.5.sp,
                        fontWeight = FontWeight.Bold,
                    )
                }
            }
        },
        bottomBar = {
            CeramicBottomBar(
                items = navItems,
                selectedIndex = selectedTab,
                onSelect = { selectedTab = it },
                modifier = Modifier.navigationBarsPadding(),
            )
        },
    ) { innerPadding ->
        Box(
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPadding),
        ) {
            AnimatedContent(
                targetState = selectedTab,
                transitionSpec = {
                    (fadeIn(tween(160)) + slideInVertically(tween(200)) { it / 32 })
                        .togetherWith(fadeOut(tween(110)))
                },
                label = "ceramicTab",
            ) { tab ->
                when (tab) {
                    0 -> DeckScreen(
                        session = session,
                        online = online,
                        stats = stats,
                        cpuHistory = cpuHistory,
                        ramHistory = ramHistory,
                        media = media,
                        coverBitmap = coverBitmap,
                        faderMode = faderMode,
                        faderOverride = faderOverride,
                        onFaderModeChange = {
                            faderMode = it
                            faderOverride = null
                        },
                        onFaderDrag = { faderOverride = it },
                        onFaderCommit = { value ->
                            faderOverride = null
                            val s = session ?: run { toast("Enlaza tu PC primero"); return@DeckScreen }
                            scope.launch(Dispatchers.IO) {
                                if (faderMode == "vol") {
                                    MacaApiClient.setVolume(s, value)
                                    stats = stats.copy(volumePercent = value, muted = false)
                                } else {
                                    MacaApiClient.setBrightness(s, value)
                                    stats = stats.copy(brightnessPercent = value)
                                }
                            }
                        },
                        onSeekCommit = { targetSecs ->
                            val s = session ?: run { toast("Enlaza tu PC primero"); return@DeckScreen }
                            media = media.copy(positionSecs = targetSecs)
                            scope.launch(Dispatchers.IO) { MacaApiClient.mediaSeek(s, targetSecs) }
                        },
                        onMediaAction = { act ->
                            val s = session ?: run { toast("Enlaza tu PC primero"); return@DeckScreen }
                            scope.launch(Dispatchers.IO) {
                                MacaApiClient.mediaAction(s, act)
                                delay(180)
                                MacaApiClient.fetchMedia(s).onSuccess { media = it }
                            }
                        },
                        onToggleMute = {
                            val s = session ?: run { toast("Enlaza tu PC primero"); return@DeckScreen }
                            val target = if (stats.muted) (if (stats.volumePercent == 0) 50 else stats.volumePercent) else 0
                            scope.launch(Dispatchers.IO) {
                                MacaApiClient.setVolume(s, target)
                                stats = stats.copy(volumePercent = target, muted = target == 0)
                            }
                        },
                        onOpenLiveScreen = {
                            padSubTab = 1
                            selectedTab = 1
                        },
                        onTakeScreenshot = {
                            val s = session ?: run { toast("Enlaza tu PC primero"); return@DeckScreen }
                            toast("Capturando pantalla de ${s.hostName}…")
                            scope.launch {
                                val r = withContext(Dispatchers.IO) { MacaApiClient.takeAndFetchScreenshot(s) }
                                r.onSuccess { screenshotBmp = it }
                                    .onFailure { toast("Error al capturar: ${it.message}") }
                            }
                        },
                        onToggleNightLight = {
                            val s = session ?: run { toast("Enlaza tu PC primero"); return@DeckScreen }
                            val next = !stats.nightLight
                            stats = stats.copy(nightLight = next)
                            scope.launch(Dispatchers.IO) { MacaApiClient.setNightLight(s, next) }
                        },
                        onOpenAudioSinks = {
                            val s = session ?: run { toast("Enlaza tu PC primero"); return@DeckScreen }
                            scope.launch {
                                val r = withContext(Dispatchers.IO) { MacaApiClient.fetchAudioSinks(s) }
                                r.onSuccess {
                                    audioSinks = it
                                    showAudioDialog = true
                                }.onFailure { toast("No se pudieron cargar salidas de audio") }
                            }
                        },
                        onRingPc = {
                            val s = session ?: run { toast("Enlaza tu PC primero"); return@DeckScreen }
                            scope.launch(Dispatchers.IO) {
                                val r = MacaApiClient.ringPc(s)
                                withContext(Dispatchers.Main) {
                                    toast(if (r.isSuccess) "Timbrando en ${s.hostName}" else "Sin respuesta del PC")
                                }
                            }
                        },
                        onOpenPower = {
                            if (session == null) toast("Enlaza tu PC primero") else showPowerDialog = true
                        },
                    )

                    1 -> TrackpadAndScreenView(
                        connected = online || wsConnected,
                        session = session,
                        batcher = trackpadBatcher,
                        subTab = padSubTab,
                        onSubTabChange = { padSubTab = it },
                        useUdpMode = useUdpMode,
                        onToggleTransport = { useUdpMode = !useUdpMode },
                        onToast = ::toast,
                    )

                    2 -> AppsScreen(
                        session = session,
                        online = online,
                        macros = macros,
                        installedApps = installedApps,
                        syncedApps = syncedApps,
                        onToggleSyncedApp = { pkg, enabled ->
                            syncedApps = ConnectPrefs.toggleSyncedApp(context, pkg, enabled)
                        },
                        onRunMacro = { m ->
                            val s = session ?: run { toast("Enlaza tu PC primero"); return@AppsScreen }
                            scope.launch(Dispatchers.IO) {
                                val r = MacaApiClient.runMacro(s, m.id)
                                withContext(Dispatchers.Main) {
                                    toast(if (r.isSuccess) "Ejecutado en PC: ${m.label}" else "Sin conexión con PC")
                                }
                            }
                        },
                    )

                    3 -> FilesClipboardScreen(
                        session = session,
                        pcFiles = pcFiles,
                        clipHistory = clipHistory,
                        onPickFiles = { filePicker.launch(arrayOf("*/*")) },
                        onDownloadPcFile = { item ->
                            val s = session ?: return@FilesClipboardScreen
                            toast("Descargando ${item.name}…")
                            scope.launch {
                                val r = withContext(Dispatchers.IO) { MacaApiClient.downloadPcFile(context, s, item.name) }
                                r.onSuccess { toast("Guardado en $it") }
                                    .onFailure { toast("Error descargando: ${it.message}") }
                            }
                        },
                        onSendText = { txt ->
                            val s = session ?: run { toast("Enlaza tu PC primero"); return@FilesClipboardScreen }
                            scope.launch(Dispatchers.IO) {
                                val r = MacaApiClient.sendClipboard(s, txt)
                                MacaApiClient.fetchClipboardHistory(s).onSuccess { clipHistory = it }
                                withContext(Dispatchers.Main) {
                                    toast(if (r.isSuccess) "Enviado al portapapeles del PC" else "Error enviando texto")
                                }
                            }
                        },
                        onOpenUrlOnPc = { url ->
                            val s = session ?: run { toast("Enlaza tu PC primero"); return@FilesClipboardScreen }
                            scope.launch(Dispatchers.IO) {
                                val r = MacaApiClient.openUrlOnPc(s, url)
                                withContext(Dispatchers.Main) {
                                    toast(if (r.isSuccess) "Abriendo enlace en ${s.hostName}" else "URL inválida o sin enlace")
                                }
                            }
                        },
                        onCopyLocal = { txt ->
                            val cm = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                            cm.setPrimaryClip(ClipData.newPlainText("Maca Connect", txt))
                            toast("Copiado en este teléfono")
                        },
                    )

                    else -> LinkAndWidgetsScreen(
                        session = session,
                        online = online,
                        rustVersion = rustVersion,
                        discoveredHosts = discoveredHosts,
                        onPair = { host, port, codeOrPin, onDone ->
                            scope.launch {
                                val res = withContext(Dispatchers.IO) {
                                    MacaApiClient.pairExchange(host, port, codeOrPin)
                                }
                                res.onSuccess { paired ->
                                    ConnectPrefs.save(context, paired)
                                    session = paired
                                    online = true
                                    notifyWidgets(context)
                                    toast("Enlazado con ${paired.hostName}")
                                    selectedTab = 0
                                    onDone(null)
                                }.onFailure { err ->
                                    onDone(err.message ?: "No se pudo enlazar")
                                }
                            }
                        },
                        onDisconnect = {
                            ConnectPrefs.clear(context)
                            session = null
                            online = false
                            notifyWidgets(context)
                            toast("Sesión desconectada")
                        },
                        onPinDeckWidget = { pinHomeWidget(context, MacaDeckWidgetProvider::class.java) },
                        onPinStatusWidget = { pinHomeWidget(context, MacaStatusWidgetProvider::class.java) },
                    )
                }
            }
        }
    }

    screenshotBmp?.let { bmp ->
        ScreenshotPreviewDialog(
            bitmap = bmp,
            onSave = {
                scope.launch {
                    val r = withContext(Dispatchers.IO) { MacaApiClient.saveBitmapToDownloads(context, bmp) }
                    r.onSuccess { toast("Guardada en $it") }
                        .onFailure { toast("No se pudo guardar") }
                }
            },
            onRetake = {
                val s = session ?: return@ScreenshotPreviewDialog
                scope.launch {
                    val r = withContext(Dispatchers.IO) { MacaApiClient.takeAndFetchScreenshot(s) }
                    r.onSuccess { screenshotBmp = it }
                }
            },
            onDismiss = { screenshotBmp = null },
        )
    }

    if (showAudioDialog) {
        AudioSinksDialog(
            sinks = audioSinks,
            onSelect = { sink ->
                val s = session ?: return@AudioSinksDialog
                showAudioDialog = false
                scope.launch(Dispatchers.IO) {
                    val r = MacaApiClient.setAudioSink(s, sink.name)
                    withContext(Dispatchers.Main) {
                        toast(if (r.isSuccess) "Salida: ${sink.description}" else "No se pudo cambiar salida")
                    }
                }
            },
            onDismiss = { showAudioDialog = false },
        )
    }

    if (showPowerDialog) {
        PowerControlDialog(
            hostName = session?.hostName ?: "Maca OS",
            onAction = { act ->
                val s = session ?: return@PowerControlDialog
                showPowerDialog = false
                scope.launch(Dispatchers.IO) {
                    val r = MacaApiClient.powerAction(s, act)
                    withContext(Dispatchers.Main) {
                        toast(if (r.isSuccess) "Acción '$act' enviada a ${s.hostName}" else "No se pudo ejecutar '$act'")
                    }
                }
            },
            onDismiss = { showPowerDialog = false },
        )
    }
}

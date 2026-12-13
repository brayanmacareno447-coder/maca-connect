package org.macaos.connect.ui.components

import android.app.Activity
import android.content.pm.ActivityInfo
import android.graphics.Bitmap
import android.view.ViewGroup
import androidx.annotation.OptIn
import androidx.camera.core.CameraSelector
import androidx.camera.core.ExperimentalGetImage
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.Preview
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.view.PreviewView
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.calculateCentroid
import androidx.compose.foundation.gestures.calculatePan
import androidx.compose.foundation.gestures.calculateZoom
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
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
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Bedtime
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Download
import androidx.compose.material.icons.rounded.Fullscreen
import androidx.compose.material.icons.rounded.HighQuality
import androidx.compose.material.icons.rounded.Lock
import androidx.compose.material.icons.rounded.Mouse
import androidx.compose.material.icons.rounded.PowerSettingsNew
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.ScreenRotation
import androidx.compose.material.icons.rounded.Speaker
import androidx.compose.material.icons.rounded.TouchApp
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.core.content.ContextCompat
import androidx.lifecycle.LifecycleOwner
import com.google.mlkit.vision.barcode.BarcodeScanning
import com.google.mlkit.vision.common.InputImage
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.math.hypot
import kotlin.math.roundToInt
import org.macaos.connect.data.AudioSinkItem
import org.macaos.connect.ui.theme.DeckColors

/**
 * Visor de pantalla PC en vivo con zoom (2 dedos), modo Cursor preciso / Toque directo
 * y botón para expandir a pantalla completa horizontal.
 */
@Composable
fun LivePcScreenViewer(
    frame: Bitmap?,
    statusMsg: String,
    quality: String,
    cursorMode: Boolean,
    isFullscreen: Boolean,
    onToggleCursorMode: () -> Unit,
    onCycleQuality: () -> Unit,
    onToggleFullscreen: () -> Unit,
    onQueueMove: (Int, Int) -> Unit,
    onLeftClick: () -> Unit,
    onRightClick: () -> Unit,
    onAbsClick: (Int, Int, Int) -> Unit,
    modifier: Modifier = Modifier,
) {
    var scale by remember { mutableFloatStateOf(1f) }
    var pan by remember { mutableStateOf(Offset.Zero) }
    var showHud by remember { mutableStateOf(true) }
    val haptic = LocalHapticFeedback.current

    Box(
        modifier = modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(if (isFullscreen) 0.dp else 18.dp))
            .background(DeckColors.OledBlack)
            .border(
                width = if (isFullscreen) 0.dp else 1.dp,
                color = DeckColors.RimHi,
                shape = RoundedCornerShape(if (isFullscreen) 0.dp else 18.dp),
            ),
        contentAlignment = Alignment.Center,
    ) {
        if (frame != null) {
            Image(
                bitmap = frame.asImageBitmap(),
                contentDescription = "Pantalla de Maca OS",
                contentScale = ContentScale.Fit,
                modifier = Modifier
                    .fillMaxSize()
                    .graphicsLayer(
                        scaleX = scale,
                        scaleY = scale,
                        translationX = pan.x,
                        translationY = pan.y,
                    )
                    .pointerInput(cursorMode, scale, pan, frame.width, frame.height) {
                        awaitEachGesture {
                            val down = awaitFirstDown(requireUnconsumed = false)
                            val t0 = System.currentTimeMillis()
                            var maxPointers = 1
                            var traveled = 0f
                            var last = down.position
                            var remX = 0f
                            var remY = 0f

                            fun computeImgNorm(pt: Offset): Pair<Int, Int> {
                                val vw = size.width.toFloat().coerceAtLeast(1f)
                                val vh = size.height.toFloat().coerceAtLeast(1f)
                                // Deshacer zoom/pan alrededor del centro
                                val ux = ((pt.x - vw / 2f - pan.x) / scale) + vw / 2f
                                val uy = ((pt.y - vh / 2f - pan.y) / scale) + vh / 2f

                                // Calcular caja real del bitmap en ContentScale.Fit
                                val imgRatio = frame.width.toFloat() / frame.height.toFloat().coerceAtLeast(1f)
                                val viewRatio = vw / vh
                                val (imgW, imgH) = if (imgRatio > viewRatio) {
                                    vw to (vw / imgRatio)
                                } else {
                                    (vh * imgRatio) to vh
                                }
                                val left = (vw - imgW) / 2f
                                val top = (vh - imgH) / 2f
                                val nx = (((ux - left) / imgW) * 65535f).roundToInt().coerceIn(0, 65535)
                                val ny = (((uy - top) / imgH) * 65535f).roundToInt().coerceIn(0, 65535)
                                return nx to ny
                            }

                            while (true) {
                                val ev = awaitPointerEvent()
                                val pressed = ev.changes.filter { it.pressed }
                                if (pressed.isEmpty()) {
                                    val dt = System.currentTimeMillis() - t0
                                    if (traveled < 18f && maxPointers == 1) {
                                        haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                        val btn = if (dt > 420L) 3 else 1
                                        if (cursorMode) {
                                            if (btn == 3) onRightClick() else onLeftClick()
                                        } else {
                                            val (nx, ny) = computeImgNorm(last)
                                            onAbsClick(btn, nx, ny)
                                        }
                                    }
                                    break
                                }

                                if (pressed.size >= 2) {
                                    maxPointers = 2
                                    val z = ev.calculateZoom()
                                    val pDelta = ev.calculatePan()
                                    val newScale = (scale * z).coerceIn(1f, 3.8f)
                                    scale = newScale
                                    if (newScale <= 1.02f) {
                                        pan = Offset.Zero
                                    } else {
                                        val maxPanX = (size.width * (newScale - 1f)) / 2f
                                        val maxPanY = (size.height * (newScale - 1f)) / 2f
                                        pan = Offset(
                                            (pan.x + pDelta.x).coerceIn(-maxPanX, maxPanX),
                                            (pan.y + pDelta.y).coerceIn(-maxPanY, maxPanY),
                                        )
                                    }
                                    traveled += hypot(pDelta.x, pDelta.y) + kotlin.math.abs(z - 1f) * 40f
                                    pressed.forEach { it.consume() }
                                } else {
                                    val cur = pressed[0].position
                                    val dx = cur.x - last.x
                                    val dy = cur.y - last.y
                                    last = cur
                                    traveled += hypot(dx, dy)
                                    if (cursorMode) {
                                        remX += dx * 1.55f
                                        remY += dy * 1.55f
                                        val ix = remX.toInt()
                                        val iy = remY.toInt()
                                        if (ix != 0 || iy != 0) {
                                            remX -= ix
                                            remY -= iy
                                            onQueueMove(ix, iy)
                                        }
                                    } else if (scale > 1.05f) {
                                        val maxPanX = (size.width * (scale - 1f)) / 2f
                                        val maxPanY = (size.height * (scale - 1f)) / 2f
                                        pan = Offset(
                                            (pan.x + dx).coerceIn(-maxPanX, maxPanX),
                                            (pan.y + dy).coerceIn(-maxPanY, maxPanY),
                                        )
                                    }
                                    pressed[0].consume()
                                }
                            }
                        }
                    },
            )
        } else {
            Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(7.dp)) {
                GlowLed(DeckColors.Accent, size = 8.dp)
                Text(statusMsg, color = DeckColors.TextSecondary, fontSize = 12.sp)
                Text("2 dedos para zoom · modo cursor o toque directo", color = DeckColors.TextMuted, fontFamily = FontFamily.Monospace, fontSize = 9.5.sp)
            }
        }

        // Cápsula flotante superior derecha (ocultable en pantalla completa)
        Row(
            modifier = Modifier
                .align(Alignment.TopEnd)
                .padding(10.dp)
                .clip(RoundedCornerShape(999.dp))
                .background(Color(0xCC0D1017))
                .border(1.dp, DeckColors.RimHi, RoundedCornerShape(999.dp))
                .padding(horizontal = 6.dp, vertical = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            AnimatedVisibility(visible = showHud || !isFullscreen) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    HudChip(
                        label = if (cursorMode) "Cursor" else "Toque",
                        icon = if (cursorMode) Icons.Rounded.Mouse else Icons.Rounded.TouchApp,
                        accent = true,
                        onClick = onToggleCursorMode,
                    )
                    HudChip(
                        label = when (quality) {
                            "fast" -> "Fluido"
                            "hd" -> "HD"
                            else -> "Normal"
                        },
                        icon = Icons.Rounded.HighQuality,
                        accent = false,
                        onClick = onCycleQuality,
                    )
                    if (scale > 1.05f) {
                        HudChip("1x", Icons.Rounded.Refresh, false) {
                            scale = 1f
                            pan = Offset.Zero
                        }
                    }
                    HudChip(
                        label = if (isFullscreen) "Salir" else "Horizontal",
                        icon = if (isFullscreen) Icons.Rounded.Close else Icons.Rounded.ScreenRotation,
                        accent = isFullscreen,
                        onClick = onToggleFullscreen,
                    )
                }
            }
            if (isFullscreen) {
                Box(
                    modifier = Modifier
                        .size(28.dp)
                        .clip(RoundedCornerShape(999.dp))
                        .background(Color(0x22FFFFFF))
                        .clickable { showHud = !showHud },
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(Icons.Rounded.Tune, contentDescription = "Controles", tint = DeckColors.Accent, modifier = Modifier.size(15.dp))
                }
            }
        }
    }
}

@Composable
private fun HudChip(
    label: String,
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    accent: Boolean,
    onClick: () -> Unit,
) {
    Row(
        modifier = Modifier
            .clip(RoundedCornerShape(999.dp))
            .background(if (accent) DeckColors.Accent.copy(alpha = 0.22f) else Color(0x18FFFFFF))
            .clickable(onClick = onClick)
            .padding(horizontal = 8.dp, vertical = 5.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(icon, contentDescription = label, tint = if (accent) DeckColors.Accent else DeckColors.TextPrimary, modifier = Modifier.size(14.dp))
        Spacer(Modifier.width(4.dp))
        Text(label, color = Color.White, fontSize = 10.sp, fontWeight = FontWeight.SemiBold)
    }
}

/** Diálogo a pantalla completa en orientación horizontal (landscape) para usar el En Vivo con total comodidad */
@Composable
fun FullscreenLiveScreenDialog(
    frame: Bitmap?,
    statusMsg: String,
    quality: String,
    cursorMode: Boolean,
    onToggleCursorMode: () -> Unit,
    onCycleQuality: () -> Unit,
    onQueueMove: (Int, Int) -> Unit,
    onLeftClick: () -> Unit,
    onRightClick: () -> Unit,
    onAbsClick: (Int, Int, Int) -> Unit,
    onDismiss: () -> Unit,
) {
    val context = LocalContext.current
    DisposableEffect(Unit) {
        val act = context as? Activity
        act?.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
        onDispose {
            act?.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED
        }
    }

    Dialog(
        onDismissRequest = onDismiss,
        properties = DialogProperties(usePlatformDefaultWidth = false, decorFitsSystemWindows = false),
    ) {
        Box(modifier = Modifier.fillMaxSize().background(DeckColors.OledBlack)) {
            LivePcScreenViewer(
                frame = frame,
                statusMsg = statusMsg,
                quality = quality,
                cursorMode = cursorMode,
                isFullscreen = true,
                onToggleCursorMode = onToggleCursorMode,
                onCycleQuality = onCycleQuality,
                onToggleFullscreen = onDismiss,
                onQueueMove = onQueueMove,
                onLeftClick = onLeftClick,
                onRightClick = onRightClick,
                onAbsClick = onAbsClick,
                modifier = Modifier.fillMaxSize(),
            )
        }
    }
}

/** Escáner QR nativo con CameraX + ML Kit para enlazar directo desde Optical Deck PC */
@OptIn(ExperimentalGetImage::class)
@Composable
fun QrScannerDialog(
    onScanned: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    val context = LocalContext.current
    val lifecycleOwner = context as? LifecycleOwner
    val detected = remember { AtomicBoolean(false) }

    Dialog(
        onDismissRequest = onDismiss,
        properties = DialogProperties(usePlatformDefaultWidth = false),
    ) {
        Box(
            modifier = Modifier
                .fillMaxSize()
                .background(Color(0xEE06070B))
                .padding(18.dp),
            contentAlignment = Alignment.Center,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(24.dp))
                    .background(Brush.verticalGradient(listOf(DeckColors.UnitTop, DeckColors.ChassisBot)))
                    .border(1.dp, DeckColors.RimHi, RoundedCornerShape(24.dp))
                    .padding(15.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text("ESCANEAR QR DE MACA OS", color = DeckColors.TextPrimary, fontFamily = FontFamily.Monospace, fontSize = 11.5.sp, fontWeight = FontWeight.Bold)
                    Icon(Icons.Rounded.Close, contentDescription = "Cerrar", tint = DeckColors.TextSecondary, modifier = Modifier.size(22.dp).clickable(onClick = onDismiss))
                }

                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(320.dp)
                        .clip(RoundedCornerShape(18.dp))
                        .background(DeckColors.OledBlack)
                        .border(1.5.dp, DeckColors.Accent.copy(alpha = 0.7f), RoundedCornerShape(18.dp)),
                    contentAlignment = Alignment.Center,
                ) {
                    if (lifecycleOwner != null) {
                        val analysisExecutor = remember { Executors.newSingleThreadExecutor() }
                        val scanner = remember { BarcodeScanning.getClient() }
                        DisposableEffect(Unit) {
                            onDispose {
                                runCatching { scanner.close() }
                                runCatching { analysisExecutor.shutdown() }
                            }
                        }

                        AndroidView(
                            modifier = Modifier.fillMaxSize(),
                            factory = { ctx ->
                                val previewView = PreviewView(ctx).apply {
                                    layoutParams = ViewGroup.LayoutParams(
                                        ViewGroup.LayoutParams.MATCH_PARENT,
                                        ViewGroup.LayoutParams.MATCH_PARENT,
                                    )
                                }
                                val providerFuture = ProcessCameraProvider.getInstance(ctx)
                                providerFuture.addListener({
                                    val provider = runCatching { providerFuture.get() }.getOrNull() ?: return@addListener
                                    val preview = Preview.Builder().build().also {
                                        it.setSurfaceProvider(previewView.surfaceProvider)
                                    }
                                    val analysis = ImageAnalysis.Builder()
                                        .setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST)
                                        .build()
                                    analysis.setAnalyzer(analysisExecutor) { proxy ->
                                        val mediaImage = proxy.image
                                        if (mediaImage != null && !detected.get()) {
                                            val input = InputImage.fromMediaImage(mediaImage, proxy.imageInfo.rotationDegrees)
                                            scanner.process(input)
                                                .addOnSuccessListener { barcodes ->
                                                    val value = barcodes.firstOrNull { !it.rawValue.isNullOrBlank() }?.rawValue
                                                    if (value != null && detected.compareAndSet(false, true)) {
                                                        ContextCompat.getMainExecutor(ctx).execute {
                                                            onScanned(value)
                                                        }
                                                    }
                                                }
                                                .addOnCompleteListener { proxy.close() }
                                        } else {
                                            proxy.close()
                                        }
                                    }
                                    runCatching {
                                        provider.unbindAll()
                                        provider.bindToLifecycle(lifecycleOwner, CameraSelector.DEFAULT_BACK_CAMERA, preview, analysis)
                                    }
                                }, ContextCompat.getMainExecutor(ctx))
                                previewView
                            },
                        )
                    }
                    // Marco guía centrado
                    Box(
                        modifier = Modifier
                            .size(190.dp)
                            .border(2.dp, DeckColors.Accent, RoundedCornerShape(18.dp)),
                    )
                }

                Text(
                    "Apunta al código QR en la pestaña Enlace de Maca Optical Deck (PC).",
                    color = DeckColors.TextMuted,
                    fontSize = 12.sp,
                )
            }
        }
    }
}

@Composable
fun ScreenshotPreviewDialog(
    bitmap: Bitmap,
    onSave: () -> Unit,
    onRetake: () -> Unit,
    onDismiss: () -> Unit,
) {
    Dialog(
        onDismissRequest = onDismiss,
        properties = DialogProperties(usePlatformDefaultWidth = false),
    ) {
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .padding(16.dp)
                .clip(RoundedCornerShape(22.dp))
                .background(Brush.verticalGradient(listOf(DeckColors.UnitTop, DeckColors.ChassisBot)))
                .border(1.dp, DeckColors.RimHi, RoundedCornerShape(22.dp))
                .padding(14.dp),
        ) {
            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text("CAPTURA DE MACA OS", color = DeckColors.TextPrimary, fontFamily = FontFamily.Monospace, fontSize = 11.5.sp, fontWeight = FontWeight.Bold)
                    Icon(Icons.Rounded.Close, contentDescription = "Cerrar", tint = DeckColors.TextSecondary, modifier = Modifier.size(20.dp).clickable(onClick = onDismiss))
                }

                Image(
                    bitmap = bitmap.asImageBitmap(),
                    contentDescription = "Captura del PC",
                    contentScale = ContentScale.Fit,
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(260.dp)
                        .clip(RoundedCornerShape(14.dp))
                        .background(DeckColors.OledBlack),
                )

                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Button(
                        onClick = onRetake,
                        modifier = Modifier.weight(1f),
                        shape = RoundedCornerShape(999.dp),
                        colors = ButtonDefaults.buttonColors(containerColor = DeckColors.KeyMid, contentColor = DeckColors.TextPrimary),
                    ) {
                        Icon(Icons.Rounded.Refresh, contentDescription = null, modifier = Modifier.size(16.dp))
                        Spacer(Modifier.width(6.dp))
                        Text("Nueva", fontSize = 12.sp)
                    }
                    Button(
                        onClick = onSave,
                        modifier = Modifier.weight(1.3f),
                        shape = RoundedCornerShape(999.dp),
                        colors = ButtonDefaults.buttonColors(containerColor = DeckColors.TextPrimary, contentColor = DeckColors.OledBlack),
                    ) {
                        Icon(Icons.Rounded.Download, contentDescription = null, modifier = Modifier.size(16.dp))
                        Spacer(Modifier.width(6.dp))
                        Text("Guardar", fontWeight = FontWeight.Bold, fontSize = 12.sp)
                    }
                }
            }
        }
    }
}

@Composable
fun AudioSinksDialog(
    sinks: List<AudioSinkItem>,
    onSelect: (AudioSinkItem) -> Unit,
    onDismiss: () -> Unit,
) {
    Dialog(onDismissRequest = onDismiss) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(22.dp))
                .background(Brush.verticalGradient(listOf(DeckColors.UnitTop, DeckColors.ChassisBot)))
                .border(1.dp, DeckColors.RimHi, RoundedCornerShape(22.dp))
                .padding(15.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text("SALIDA DE AUDIO PC", color = DeckColors.TextPrimary, fontFamily = FontFamily.Monospace, fontSize = 11.5.sp, fontWeight = FontWeight.Bold)
                Icon(Icons.Rounded.Close, contentDescription = "Cerrar", tint = DeckColors.TextSecondary, modifier = Modifier.size(20.dp).clickable(onClick = onDismiss))
            }

            if (sinks.isEmpty()) {
                Text("No se encontraron dispositivos de salida en tu PC.", color = DeckColors.TextMuted, fontSize = 12.sp)
            } else {
                LazyColumn(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    items(sinks) { sink ->
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(13.dp))
                                .background(if (sink.isDefault) DeckColors.Accent.copy(alpha = 0.16f) else DeckColors.Socket)
                                .border(1.dp, if (sink.isDefault) DeckColors.Accent else DeckColors.Rim, RoundedCornerShape(13.dp))
                                .clickable { onSelect(sink) }
                                .padding(horizontal = 12.dp, vertical = 11.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.SpaceBetween,
                        ) {
                            Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.weight(1f)) {
                                Icon(Icons.Rounded.Speaker, contentDescription = null, tint = if (sink.isDefault) DeckColors.Accent else DeckColors.TextMuted, modifier = Modifier.size(18.dp))
                                Spacer(Modifier.width(9.dp))
                                Text(sink.description, color = DeckColors.TextPrimary, fontSize = 12.5.sp, maxLines = 2, overflow = TextOverflow.Ellipsis)
                            }
                            if (sink.isDefault) GlowLed(DeckColors.LedOk, size = 6.dp)
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun PowerControlDialog(
    hostName: String,
    onAction: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    Dialog(onDismissRequest = onDismiss) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(22.dp))
                .background(Brush.verticalGradient(listOf(DeckColors.UnitTop, DeckColors.ChassisBot)))
                .border(1.dp, DeckColors.RimHi, RoundedCornerShape(22.dp))
                .padding(15.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text("ENERGÍA · ${hostName.uppercase()}", color = DeckColors.TextPrimary, fontFamily = FontFamily.Monospace, fontSize = 11.5.sp, fontWeight = FontWeight.Bold)
                Icon(Icons.Rounded.Close, contentDescription = "Cerrar", tint = DeckColors.TextSecondary, modifier = Modifier.size(20.dp).clickable(onClick = onDismiss))
            }

            Row(horizontalArrangement = Arrangement.spacedBy(9.dp)) {
                SocketedGlassKeycap("Bloquear", "maca-lock", Icons.Rounded.Lock, DeckColors.Accent, Modifier.weight(1f)) { onAction("lock") }
                SocketedGlassKeycap("Suspender", "Ahorro energía", Icons.Rounded.Bedtime, DeckColors.LedWarn, Modifier.weight(1f)) { onAction("suspend") }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(9.dp)) {
                SocketedGlassKeycap("Reiniciar", "Reboot PC", Icons.Rounded.Refresh, DeckColors.LedHot, Modifier.weight(1f)) { onAction("reboot") }
                SocketedGlassKeycap("Apagar", "Poweroff PC", Icons.Rounded.PowerSettingsNew, DeckColors.LedDanger, Modifier.weight(1f)) { onAction("shutdown") }
            }
        }
    }
}

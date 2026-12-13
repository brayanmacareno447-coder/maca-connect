package org.macaos.connect.ui.components

import android.graphics.Bitmap
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.launch
import org.macaos.connect.data.PcMediaStatus
import org.macaos.connect.data.PcSystemStats
import org.macaos.connect.ui.theme.CeramicColors
import org.macaos.connect.ui.theme.CeramicRadius
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.hypot
import kotlin.math.roundToInt
import kotlin.math.sin

data class CeramicNavItem(
    val label: String,
    val icon: ImageVector,
)

@Composable
fun CeramicBottomBar(
    items: List<CeramicNavItem>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
) {
    val haptic = LocalHapticFeedback.current
    Column(
        modifier = modifier
            .fillMaxWidth()
            .background(CeramicColors.Card),
    ) {
        Box(modifier = Modifier.fillMaxWidth().height(1.dp).background(CeramicColors.Border))
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 8.dp, vertical = 8.dp),
            horizontalArrangement = Arrangement.SpaceEvenly,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            items.forEachIndexed { idx, item ->
                val selected = idx == selectedIndex
                val tint by animateColorAsState(
                    targetValue = if (selected) CeramicColors.Vermilion else CeramicColors.InkSecondary,
                    animationSpec = tween(160),
                    label = "navTint",
                )
                Column(
                    modifier = Modifier
                        .weight(1f)
                        .clip(RoundedCornerShape(CeramicRadius.Inner))
                        .clickable(
                            interactionSource = remember { MutableInteractionSource() },
                            indication = null,
                        ) {
                            haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                            onSelect(idx)
                        }
                        .padding(vertical = 4.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(3.dp),
                ) {
                    Box(
                        modifier = Modifier
                            .height(28.dp)
                            .width(44.dp)
                            .clip(RoundedCornerShape(CeramicRadius.Pill))
                            .background(if (selected) CeramicColors.VermilionSoft else Color.Transparent),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(
                            imageVector = item.icon,
                            contentDescription = item.label,
                            tint = tint,
                            modifier = Modifier.size(19.dp),
                        )
                    }
                    Text(
                        text = item.label,
                        color = if (selected) CeramicColors.Ink else CeramicColors.InkSecondary,
                        fontSize = 10.5.sp,
                        fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
        }
    }
}

@Composable
fun BauhausCoverArt(modifier: Modifier = Modifier) {
    Canvas(modifier = modifier.background(CeramicColors.CardSubtle)) {
        val hw = size.width / 2f
        val hh = size.height / 2f
        drawRect(CeramicColors.CardSubtle, size = size)
        drawArc(
            color = CeramicColors.Vermilion,
            startAngle = 0f,
            sweepAngle = 90f,
            useCenter = true,
            topLeft = Offset(-hw, -hh),
            size = Size(size.width, size.height),
        )
        drawRect(CeramicColors.Cobalt, topLeft = Offset(hw, 0f), size = Size(hw, hh))
        drawCircle(CeramicColors.Canvas, radius = hw * 0.56f, center = Offset(hw * 1.5f, hh * 0.5f))
        drawRect(CeramicColors.Ink, topLeft = Offset(0f, hh), size = Size(hw, hh))
        drawArc(
            color = CeramicColors.Canvas,
            startAngle = 180f,
            sweepAngle = 90f,
            useCenter = true,
            topLeft = Offset(0f, hh),
            size = Size(size.width, size.height),
        )
        drawRect(CeramicColors.Vermilion, topLeft = Offset(hw, hh), size = Size(hw, hh))
        drawCircle(CeramicColors.Ink, radius = hw * 0.6f, center = Offset(hw * 1.5f, hh * 1.5f))
    }
}

@Composable
fun CeramicMusicCard(
    media: PcMediaStatus,
    stats: PcSystemStats,
    coverBitmap: Bitmap?,
    spectrumBands: ByteArray,
    faderMode: String, // "vol" | "bright"
    faderOverride: Int?,
    onFaderModeChange: (String) -> Unit,
    onFaderDrag: (Int) -> Unit,
    onFaderCommit: (Int) -> Unit,
    onSeekCommit: (Double) -> Unit,
    onMediaAction: (String) -> Unit,
    onToggleMute: () -> Unit,
    onOpenAudioSinks: () -> Unit,
    formatTime: (Double) -> String,
    modifier: Modifier = Modifier,
) {
    val playing = media.status.equals("playing", ignoreCase = true)
    val haptic = LocalHapticFeedback.current
    var scrubRatio by remember { mutableStateOf<Float?>(null) }

    val trackRatio = scrubRatio ?: if (media.lengthSecs > 0.0) {
        (media.positionSecs / media.lengthSecs).toFloat().coerceIn(0f, 1f)
    } else 0f

    val activeFaderPct = (faderOverride ?: if (faderMode == "vol") stats.volumePercent else stats.brightnessPercent)
        .coerceIn(0, 100)

    Column(
        modifier = modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(CeramicRadius.Card))
            .background(CeramicColors.Card)
            .border(1.dp, CeramicColors.Border, RoundedCornerShape(CeramicRadius.Card))
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        // Fila superior: Carátula + Título + Artista + Píldora salida de audio
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Box(
                modifier = Modifier
                    .size(58.dp)
                    .clip(RoundedCornerShape(CeramicRadius.Inner))
                    .border(1.dp, CeramicColors.BorderStrong, RoundedCornerShape(CeramicRadius.Inner)),
            ) {
                if (coverBitmap != null) {
                    Image(
                        bitmap = coverBitmap.asImageBitmap(),
                        contentDescription = "Carátula",
                        contentScale = ContentScale.Crop,
                        modifier = Modifier.fillMaxSize(),
                    )
                } else {
                    BauhausCoverArt(modifier = Modifier.fillMaxSize())
                }
            }

            Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    Box(
                        modifier = Modifier
                            .size(6.dp)
                            .clip(CircleShape)
                            .background(if (playing) CeramicColors.Vermilion else CeramicColors.InkMuted),
                    )
                    Text(
                        text = if (playing) "EN REPRODUCCIÓN" else "AUDIO PC",
                        color = CeramicColors.InkMuted,
                        fontFamily = FontFamily.Monospace,
                        fontSize = 9.5.sp,
                        fontWeight = FontWeight.Bold,
                    )
                }
                Text(
                    text = media.title.ifBlank { "Sin reproducción" },
                    color = CeramicColors.Ink,
                    fontSize = 16.sp,
                    fontWeight = FontWeight.Bold,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                Text(
                    text = media.artist.ifBlank { "Controla música y volumen desde aquí" },
                    color = CeramicColors.InkSecondary,
                    fontSize = 12.sp,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }

            Box(
                modifier = Modifier
                    .size(36.dp)
                    .clip(RoundedCornerShape(CeramicRadius.Control))
                    .background(CeramicColors.Ink)
                    .clickable(onClick = onOpenAudioSinks),
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    imageVector = MacaIcons.Headphones,
                    contentDescription = "Salida de audio",
                    tint = CeramicColors.Canvas,
                    modifier = Modifier.size(17.dp),
                )
            }
        }

        // Onda interactiva real (espectro WebSocket + salto en pista)
        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
            InteractiveWaveformBar(
                ratio = trackRatio,
                playing = playing,
                spectrumBands = spectrumBands,
                canSeek = media.lengthSecs > 0.0,
                onScrub = { scrubRatio = it },
                onCommit = { finalRatio ->
                    scrubRatio = null
                    if (media.lengthSecs > 0.0) {
                        onSeekCommit(finalRatio.toDouble() * media.lengthSecs)
                    }
                },
            )
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                val shownPos = if (scrubRatio != null && media.lengthSecs > 0.0) {
                    scrubRatio!!.toDouble() * media.lengthSecs
                } else media.positionSecs
                Text(
                    text = formatTime(shownPos),
                    color = CeramicColors.InkMuted,
                    fontFamily = FontFamily.Monospace,
                    fontSize = 10.sp,
                )
                Text(
                    text = formatTime(media.lengthSecs),
                    color = CeramicColors.InkMuted,
                    fontFamily = FontFamily.Monospace,
                    fontSize = 10.sp,
                )
            }
        }

        // Botones táctiles de transporte
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.Center,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            CeramicTransportIcon(MacaIcons.Prev, "Anterior") {
                haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                onMediaAction("previous")
            }
            Spacer(Modifier.width(18.dp))
            Box(
                modifier = Modifier
                    .size(52.dp)
                    .clip(CircleShape)
                    .background(CeramicColors.Vermilion)
                    .clickable {
                        haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                        onMediaAction("play-pause")
                    },
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    imageVector = if (playing) MacaIcons.Pause else MacaIcons.Play,
                    contentDescription = if (playing) "Pausar" else "Reproducir",
                    tint = CeramicColors.VermilionInk,
                    modifier = Modifier.size(22.dp),
                )
            }
            Spacer(Modifier.width(18.dp))
            CeramicTransportIcon(MacaIcons.Next, "Siguiente") {
                haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                onMediaAction("next")
            }
        }

        // Divisor + Fader calibrado (Volumen / Brillo)
        Box(modifier = Modifier.fillMaxWidth().height(1.dp).background(CeramicColors.Border))

        Column(verticalArrangement = Arrangement.spacedBy(7.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Row(
                    modifier = Modifier
                        .clip(RoundedCornerShape(CeramicRadius.Control))
                        .background(CeramicColors.CardSubtle)
                        .border(1.dp, CeramicColors.Border, RoundedCornerShape(CeramicRadius.Control))
                        .padding(2.dp),
                    horizontalArrangement = Arrangement.spacedBy(2.dp),
                ) {
                    FaderModePill("Volumen", faderMode == "vol") { onFaderModeChange("vol") }
                    FaderModePill("Brillo", faderMode == "bright") { onFaderModeChange("bright") }
                }

                Text(
                    text = if (faderMode == "vol" && stats.muted) "SILENCIO" else "$activeFaderPct%",
                    color = CeramicColors.Ink,
                    fontFamily = FontFamily.Monospace,
                    fontSize = 13.sp,
                    fontWeight = FontWeight.Bold,
                )
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Box(
                    modifier = Modifier
                        .size(34.dp)
                        .clip(RoundedCornerShape(CeramicRadius.Control))
                        .background(
                            if (faderMode == "vol" && stats.muted) CeramicColors.Vermilion else CeramicColors.CardSubtle,
                        )
                        .border(
                            1.dp,
                            if (faderMode == "vol" && stats.muted) CeramicColors.Vermilion else CeramicColors.Border,
                            RoundedCornerShape(CeramicRadius.Control),
                        )
                        .clickable {
                            haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                            if (faderMode == "vol") onToggleMute() else onFaderModeChange("vol")
                        },
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(
                        imageVector = when {
                            faderMode == "bright" -> MacaIcons.Sun
                            stats.muted -> MacaIcons.Mute
                            else -> MacaIcons.Volume
                        },
                        contentDescription = "Silenciar o brillo",
                        tint = if (faderMode == "vol" && stats.muted) CeramicColors.VermilionInk else CeramicColors.Ink,
                        modifier = Modifier.size(17.dp),
                    )
                }

                CalibratedFaderBar(
                    percent = if (faderMode == "vol" && stats.muted && faderOverride == null) 0 else activeFaderPct,
                    onDrag = onFaderDrag,
                    onCommit = onFaderCommit,
                    modifier = Modifier.weight(1f),
                )
            }
        }
    }
}

@Composable
private fun CeramicTransportIcon(icon: ImageVector, desc: String, onClick: () -> Unit) {
    Box(
        modifier = Modifier
            .size(42.dp)
            .clip(RoundedCornerShape(CeramicRadius.Inner))
            .background(CeramicColors.CardSubtle)
            .clickable(onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Icon(icon, contentDescription = desc, tint = CeramicColors.Ink, modifier = Modifier.size(20.dp))
    }
}

@Composable
private fun FaderModePill(label: String, active: Boolean, onClick: () -> Unit) {
    Box(
        modifier = Modifier
            .clip(RoundedCornerShape(8.dp))
            .background(if (active) CeramicColors.Ink else Color.Transparent)
            .clickable(onClick = onClick)
            .padding(horizontal = 10.dp, vertical = 4.dp),
    ) {
        Text(
            text = label,
            color = if (active) CeramicColors.Canvas else CeramicColors.InkSecondary,
            fontSize = 11.sp,
            fontWeight = FontWeight.SemiBold,
        )
    }
}

@Composable
private fun InteractiveWaveformBar(
    ratio: Float,
    playing: Boolean,
    spectrumBands: ByteArray,
    canSeek: Boolean,
    onScrub: (Float) -> Unit,
    onCommit: (Float) -> Unit,
) {
    val seed = remember {
        FloatArray(36) { i ->
            (0.26f + 0.56f * abs(sin(i * 0.45f + 0.7f) * cos(i * 0.21f)))
        }
    }
    var widthPx by remember { mutableFloatStateOf(1f) }
    var lastDragRatio by remember { mutableFloatStateOf(ratio) }

    Canvas(
        modifier = Modifier
            .fillMaxWidth()
            .height(38.dp)
            .onSizeChanged { widthPx = it.width.toFloat().coerceAtLeast(1f) }
            .pointerInput(canSeek) {
                if (!canSeek) return@pointerInput
                detectTapGestures { offset ->
                    val r = (offset.x / widthPx).coerceIn(0f, 1f)
                    onCommit(r)
                }
            }
            .pointerInput(canSeek) {
                if (!canSeek) return@pointerInput
                detectHorizontalDragGestures(
                    onDragStart = { offset ->
                        val r = (offset.x / widthPx).coerceIn(0f, 1f)
                        lastDragRatio = r
                        onScrub(r)
                    },
                    onHorizontalDrag = { change, _ ->
                        change.consume()
                        val r = (change.position.x / widthPx).coerceIn(0f, 1f)
                        lastDragRatio = r
                        onScrub(r)
                    },
                    onDragEnd = { onCommit(lastDragRatio) },
                    onDragCancel = { onCommit(lastDragRatio) },
                )
            },
    ) {
        val count = seed.size
        val gap = 3.dp.toPx()
        val barW = ((size.width - gap * (count - 1)) / count).coerceAtLeast(2f)
        val played = (ratio * count).roundToInt()

        for (i in 0 until count) {
            val bandIdx = ((i * 24) / count).coerceIn(0, 23)
            val live = if (playing && bandIdx < spectrumBands.size) {
                ((spectrumBands[bandIdx].toInt() and 0xFF) / 255f) * 0.58f
            } else 0f
            val amp = (seed[i] * (if (playing) 0.58f else 0.44f) + live).coerceIn(0.14f, 1f)
            val bh = (amp * (size.height - 6.dp.toPx())).coerceAtLeast(5.dp.toPx())
            val x = i * (barW + gap)
            val y = (size.height - bh) / 2f

            drawRoundRect(
                color = if (i < played) CeramicColors.Vermilion else CeramicColors.Track,
                topLeft = Offset(x, y),
                size = Size(barW, bh),
                cornerRadius = CornerRadius(barW / 2f, barW / 2f),
            )
        }

        if (canSeek) {
            val cx = (ratio * size.width).coerceIn(2f, size.width - 2f)
            drawRoundRect(
                color = CeramicColors.Ink,
                topLeft = Offset(cx - 1.dp.toPx(), 2.dp.toPx()),
                size = Size(2.dp.toPx(), size.height - 4.dp.toPx()),
                cornerRadius = CornerRadius(2f, 2f),
            )
        }
    }
}

@Composable
fun CalibratedFaderBar(
    percent: Int,
    onDrag: (Int) -> Unit,
    onCommit: (Int) -> Unit,
    modifier: Modifier = Modifier,
) {
    var widthPx by remember { mutableFloatStateOf(1f) }
    var lastPct by remember { mutableStateOf(percent) }

    Canvas(
        modifier = modifier
            .height(34.dp)
            .onSizeChanged { widthPx = it.width.toFloat().coerceAtLeast(1f) }
            .pointerInput(Unit) {
                detectTapGestures { offset ->
                    val pct = ((offset.x / widthPx) * 100f).roundToInt().coerceIn(0, 100)
                    lastPct = pct
                    onCommit(pct)
                }
            }
            .pointerInput(Unit) {
                detectHorizontalDragGestures(
                    onDragStart = { offset ->
                        val pct = ((offset.x / widthPx) * 100f).roundToInt().coerceIn(0, 100)
                        lastPct = pct
                        onDrag(pct)
                    },
                    onHorizontalDrag = { change, _ ->
                        change.consume()
                        val pct = ((change.position.x / widthPx) * 100f).roundToInt().coerceIn(0, 100)
                        lastPct = pct
                        onDrag(pct)
                    },
                    onDragEnd = { onCommit(lastPct) },
                    onDragCancel = { onCommit(lastPct) },
                )
            },
    ) {
        val pad = 9.dp.toPx()
        val trackW = (size.width - pad * 2f).coerceAtLeast(1f)
        val tickCount = 20

        // Marcas milimétricas calibradas arriba de la ranura
        for (i in 0..tickCount) {
            val tx = pad + (trackW * i / tickCount)
            val major = i % 5 == 0
            val th = if (major) 7.dp.toPx() else 4.dp.toPx()
            drawLine(
                color = if (major) CeramicColors.InkMuted else CeramicColors.BorderStrong,
                start = Offset(tx, 9.dp.toPx() - th),
                end = Offset(tx, 9.dp.toPx()),
                strokeWidth = 1.dp.toPx(),
            )
        }

        val trackY = 22.dp.toPx()
        val trackH = 6.dp.toPx()
        val filledW = (trackW * (percent / 100f)).coerceIn(0f, trackW)

        // Ranura física
        drawRoundRect(
            color = CeramicColors.Track,
            topLeft = Offset(pad, trackY - trackH / 2f),
            size = Size(trackW, trackH),
            cornerRadius = CornerRadius(trackH / 2f, trackH / 2f),
        )
        // Recorrido activo
        if (filledW > 0f) {
            drawRoundRect(
                color = CeramicColors.Ink,
                topLeft = Offset(pad, trackY - trackH / 2f),
                size = Size(filledW, trackH),
                cornerRadius = CornerRadius(trackH / 2f, trackH / 2f),
            )
        }
        // Perilla física
        val thumbX = pad + filledW
        drawCircle(CeramicColors.Card, radius = 9.dp.toPx(), center = Offset(thumbX, trackY))
        drawCircle(CeramicColors.Ink, radius = 6.5.dp.toPx(), center = Offset(thumbX, trackY))
    }
}

@Composable
fun CeramicCobaltLiveCard(
    hostName: String,
    online: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    Row(
        modifier = modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(CeramicRadius.Card))
            .background(CeramicColors.Cobalt)
            .clickable(onClick = onClick)
            .padding(horizontal = 18.dp, vertical = 16.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(5.dp)) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Text(
                    text = "En Vivo PC",
                    color = CeramicColors.CobaltInk,
                    fontSize = 17.sp,
                    fontWeight = FontWeight.Bold,
                )
                Box(
                    modifier = Modifier
                        .clip(RoundedCornerShape(CeramicRadius.Pill))
                        .background(if (online) CeramicColors.Vermilion else CeramicColors.CobaltDeep)
                        .padding(horizontal = 8.dp, vertical = 2.dp),
                ) {
                    Text(
                        text = if (online) "EN VIVO · 15 FPS" else "SIN ENLACE",
                        color = CeramicColors.VermilionInk,
                        fontFamily = FontFamily.Monospace,
                        fontSize = 9.sp,
                        fontWeight = FontWeight.Bold,
                    )
                }
            }
            Text(
                text = "Ver y tocar escritorio de $hostName",
                color = CeramicColors.CobaltInk.copy(alpha = 0.85f),
                fontSize = 12.sp,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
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
            Icon(
                imageVector = MacaIcons.Screen,
                contentDescription = "Abrir pantalla en vivo",
                tint = CeramicColors.Ink,
                modifier = Modifier.size(22.dp),
            )
        }
    }
}

@Composable
fun CeramicTelemetryCard(
    stats: PcSystemStats,
    online: Boolean,
    cpuHistory: List<Float>,
    ramHistory: List<Float>,
    modifier: Modifier = Modifier,
) {
    val tempStr = stats.tempC?.let { "${it.toInt()}°C" } ?: "--°C"
    val ramStr = if (stats.ramTotalGb > 0f) {
        String.format("%.1f / %.0f GB", stats.ramUsedGb, stats.ramTotalGb)
    } else "-- / -- GB"
    val highLoad = (stats.tempC != null && stats.tempC >= 78f) || stats.cpuPercent >= 85f

    Row(
        modifier = modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(CeramicRadius.Card))
            .background(CeramicColors.Graphite)
            .border(1.dp, CeramicColors.GraphiteBorder, RoundedCornerShape(CeramicRadius.Card))
            .padding(16.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(7.dp),
            ) {
                Text(
                    text = "TELEMETRÍA PC",
                    color = CeramicColors.GraphiteMuted,
                    fontFamily = FontFamily.Monospace,
                    fontSize = 9.5.sp,
                    fontWeight = FontWeight.Bold,
                )
                Box(
                    modifier = Modifier
                        .clip(RoundedCornerShape(CeramicRadius.Pill))
                        .background(
                            when {
                                !online -> Color(0x22FFFFFF)
                                highLoad -> CeramicColors.AmberSoft
                                else -> CeramicColors.JadeSoft
                            },
                        )
                        .padding(horizontal = 7.dp, vertical = 2.dp),
                ) {
                    Text(
                        text = when {
                            !online -> "OFFLINE"
                            highLoad -> "ALTA"
                            else -> "ESTABLE"
                        },
                        color = when {
                            !online -> CeramicColors.GraphiteMuted
                            highLoad -> CeramicColors.Amber
                            else -> CeramicColors.JadeInk
                        },
                        fontFamily = FontFamily.Monospace,
                        fontSize = 8.5.sp,
                        fontWeight = FontWeight.Bold,
                    )
                }
            }
            Text(
                text = "CPU ${stats.cpuPercent.toInt()}% · $tempStr",
                color = CeramicColors.GraphiteInk,
                fontFamily = FontFamily.Monospace,
                fontSize = 15.sp,
                fontWeight = FontWeight.Bold,
            )
            Text(
                text = "RAM $ramStr" + (stats.batteryPercent?.let { " · BAT $it%" } ?: ""),
                color = CeramicColors.GraphiteMuted,
                fontFamily = FontFamily.Monospace,
                fontSize = 11.sp,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }

        // Gráfica viva CPU (Esmeralda) + RAM (Gris azulado)
        Canvas(
            modifier = Modifier
                .width(104.dp)
                .height(54.dp)
                .clip(RoundedCornerShape(CeramicRadius.Control))
                .background(CeramicColors.GraphiteRecessed)
                .border(1.dp, CeramicColors.GraphiteBorder, RoundedCornerShape(CeramicRadius.Control)),
        ) {
            val h = size.height
            val w = size.width
            for (i in 1..2) {
                val gy = h * i / 3f
                drawLine(Color(0x14FFFFFF), Offset(0f, gy), Offset(w, gy), strokeWidth = 1f)
            }
            fun drawCurve(points: List<Float>, stroke: Color, fill: Color?) {
                if (points.size < 2) return
                val step = w / 23f
                val startX = w - (points.size - 1) * step
                val path = Path()
                points.forEachIndexed { idx, v ->
                    val x = startX + idx * step
                    val y = h - 4.dp.toPx() - (v.coerceIn(0f, 100f) / 100f) * (h - 8.dp.toPx())
                    if (idx == 0) path.moveTo(x, y) else path.lineTo(x, y)
                }
                if (fill != null) {
                    val fillPath = Path().apply {
                        addPath(path)
                        lineTo(startX + (points.size - 1) * step, h)
                        lineTo(startX, h)
                        close()
                    }
                    drawPath(fillPath, color = fill)
                }
                drawPath(
                    path = path,
                    color = stroke,
                    style = Stroke(width = 2.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round),
                )
            }
            drawCurve(ramHistory, Color(0x998AA0C4), null)
            drawCurve(cpuHistory, CeramicColors.Jade, CeramicColors.JadeSoft)
        }
    }
}

@Composable
fun CeramicActionTile(
    title: String,
    subtitle: String,
    icon: ImageVector,
    modifier: Modifier = Modifier,
    vermilion: Boolean = false,
    activeDot: Color? = null,
    onClick: () -> Unit,
) {
    val bg = if (vermilion) CeramicColors.Vermilion else CeramicColors.Graphite
    val fg = if (vermilion) CeramicColors.VermilionInk else CeramicColors.GraphiteInk
    val sub = if (vermilion) CeramicColors.VermilionInk.copy(alpha = 0.84f) else CeramicColors.GraphiteMuted
    val haptic = LocalHapticFeedback.current

    Column(
        modifier = modifier
            .height(92.dp)
            .clip(RoundedCornerShape(16.dp))
            .background(bg)
            .border(1.dp, if (vermilion) Color(0x28FFFFFF) else CeramicColors.GraphiteBorder, RoundedCornerShape(16.dp))
            .clickable {
                haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                onClick()
            }
            .padding(12.dp),
        verticalArrangement = Arrangement.SpaceBetween,
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(icon, contentDescription = title, tint = fg, modifier = Modifier.size(20.dp))
            if (activeDot != null) {
                Box(modifier = Modifier.size(7.dp).clip(CircleShape).background(activeDot))
            }
        }
        Column {
            Text(
                text = title,
                color = fg,
                fontSize = 12.5.sp,
                fontWeight = FontWeight.Bold,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Text(
                text = subtitle,
                color = sub,
                fontSize = 10.sp,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

@Composable
fun CeramicTrackpadSurface(
    connected: Boolean,
    transportLabel: String,
    sensitivity: Float = 1.0f,
    onQueueMove: (Int, Int) -> Unit,
    onQueueScroll: (Int, Int) -> Unit,
    onLeftClick: () -> Unit,
    onRightClick: () -> Unit,
    onDragStart: () -> Unit = {},
    onDragEnd: () -> Unit = {},
    modifier: Modifier = Modifier,
) {
    var touchPoint by remember { mutableStateOf<Offset?>(null) }
    var rippleCenter by remember { mutableStateOf<Offset?>(null) }
    var isHoldingDrag by remember { mutableStateOf(false) }
    var scrollThumbFrac by remember { mutableFloatStateOf(0.5f) }
    val rippleProgress = remember { Animatable(1f) }
    val scope = rememberCoroutineScope()
    val haptic = LocalHapticFeedback.current

    Box(
        modifier = modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(CeramicRadius.Card))
            .background(CeramicColors.Graphite)
            .border(
                width = if (isHoldingDrag) 1.5.dp else 1.dp,
                color = if (isHoldingDrag) CeramicColors.Vermilion else CeramicColors.GraphiteBorder,
                shape = RoundedCornerShape(CeramicRadius.Card),
            ),
    ) {
        // Superficie principal táctil (100% compatible con todos los gestos actuales)
        Box(
            modifier = Modifier
                .fillMaxSize()
                .padding(end = 36.dp)
                .pointerInput(sensitivity) {
                    var lastTapUpMs = 0L
                    awaitEachGesture {
                        val firstDown = awaitFirstDown(requireUnconsumed = false)
                        val downTime = System.currentTimeMillis()
                        var maxPointers = 1
                        var totalTravel = 0f
                        var lastSingle = firstDown.position
                        var lastSingleTime = downTime
                        var lastTwoY = firstDown.position.y
                        var remX = 0f
                        var remY = 0f
                        var scrollRem = 0f
                        var dragActive = (downTime - lastTapUpMs) in 1L..230L
                        if (dragActive) {
                            isHoldingDrag = true
                            haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                            onDragStart()
                        }
                        touchPoint = firstDown.position

                        while (true) {
                            val ev = awaitPointerEvent()
                            val pressed = ev.changes.filter { it.pressed }
                            if (pressed.isEmpty()) {
                                val tapPos = touchPoint
                                touchPoint = null
                                if (dragActive) {
                                    isHoldingDrag = false
                                    onDragEnd()
                                } else {
                                    val dt = System.currentTimeMillis() - downTime
                                    if (dt < 230L && totalTravel < 20f) {
                                        haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                        if (maxPointers >= 2) {
                                            onRightClick()
                                        } else {
                                            onLeftClick()
                                            lastTapUpMs = System.currentTimeMillis()
                                        }
                                        if (tapPos != null) {
                                            rippleCenter = tapPos
                                            scope.launch {
                                                rippleProgress.snapTo(0f)
                                                rippleProgress.animateTo(1f, tween(280, easing = FastOutSlowInEasing))
                                            }
                                        }
                                    }
                                }
                                break
                            }

                            if (pressed.size >= 2) {
                                maxPointers = 2
                                if (dragActive) {
                                    dragActive = false
                                    isHoldingDrag = false
                                    onDragEnd()
                                }
                                val avgY = (pressed[0].position.y + pressed[1].position.y) / 2f
                                val avgX = (pressed[0].position.x + pressed[1].position.x) / 2f
                                touchPoint = Offset(avgX, avgY)
                                val deltaY = avgY - lastTwoY
                                lastTwoY = avgY
                                totalTravel += abs(deltaY)
                                scrollRem += deltaY * 0.24f
                                val step = scrollRem.toInt()
                                if (step != 0) {
                                    scrollRem -= step
                                    onQueueScroll(0, step)
                                }
                                pressed.forEach { it.consume() }
                            } else {
                                val cur = pressed[0].position
                                val now = System.currentTimeMillis()
                                val dtMs = (now - lastSingleTime).coerceIn(4L, 50L).toFloat()
                                lastSingleTime = now
                                touchPoint = cur
                                val dxF = cur.x - lastSingle.x
                                val dyF = cur.y - lastSingle.y
                                lastSingle = cur
                                lastTwoY = cur.y
                                val dist = hypot(dxF, dyF)
                                totalTravel += dist

                                val speed = dist / dtMs
                                val accel = (1.05f + (speed * 0.95f).coerceAtMost(2.55f)) * sensitivity
                                remX += dxF * accel
                                remY += dyF * accel
                                val sendX = remX.toInt()
                                val sendY = remY.toInt()
                                if (sendX != 0 || sendY != 0) {
                                    remX -= sendX
                                    remY -= sendY
                                    onQueueMove(sendX, sendY)
                                }
                                pressed[0].consume()
                            }
                        }
                    }
                },
        ) {
            Canvas(modifier = Modifier.fillMaxSize()) {
                val step = 18.dp.toPx()
                val dot = Color(0x16FFFFFF)
                var y = step
                while (y < size.height) {
                    var x = step
                    while (x < size.width) {
                        drawCircle(dot, 1.dp.toPx(), Offset(x, y))
                        x += step
                    }
                    y += step
                }
                touchPoint?.let { pt ->
                    drawCircle(
                        color = (if (isHoldingDrag) CeramicColors.Vermilion else CeramicColors.Cobalt).copy(alpha = 0.28f),
                        radius = 28.dp.toPx(),
                        center = pt,
                    )
                    drawCircle(
                        color = if (isHoldingDrag) CeramicColors.Vermilion else CeramicColors.Canvas,
                        radius = 4.dp.toPx(),
                        center = pt,
                    )
                }
                val rp = rippleProgress.value
                val rc = rippleCenter
                if (rc != null && rp < 1f) {
                    drawCircle(
                        color = CeramicColors.Vermilion.copy(alpha = (1f - rp) * 0.65f),
                        radius = 12.dp.toPx() + rp * 48.dp.toPx(),
                        center = rc,
                        style = Stroke(width = 2.dp.toPx()),
                    )
                }
            }
        }

        // Riel físico vertical de scroll a la derecha (estética Cerámica Táctil)
        Box(
            modifier = Modifier
                .align(Alignment.CenterEnd)
                .fillMaxHeight()
                .width(34.dp)
                .padding(vertical = 18.dp, horizontal = 10.dp)
                .clip(RoundedCornerShape(CeramicRadius.Pill))
                .background(CeramicColors.GraphiteRecessed)
                .border(1.dp, CeramicColors.GraphiteBorder, RoundedCornerShape(CeramicRadius.Pill))
                .pointerInput(Unit) {
                    var rem = 0f
                    detectVerticalDragGestures(
                        onVerticalDrag = { change, dragAmount ->
                            change.consume()
                            val h = size.height.toFloat().coerceAtLeast(1f)
                            scrollThumbFrac = (change.position.y / h).coerceIn(0.12f, 0.88f)
                            rem += dragAmount * 0.28f
                            val step = rem.toInt()
                            if (step != 0) {
                                rem -= step
                                onQueueScroll(0, step)
                            }
                        },
                        onDragEnd = { scrollThumbFrac = 0.5f },
                        onDragCancel = { scrollThumbFrac = 0.5f },
                    )
                },
        ) {
            Canvas(modifier = Modifier.fillMaxSize()) {
                val thumbH = 38.dp.toPx()
                val cy = (size.height * scrollThumbFrac).coerceIn(thumbH / 2f + 2f, size.height - thumbH / 2f - 2f)
                drawRoundRect(
                    color = CeramicColors.Vermilion,
                    topLeft = Offset(2.dp.toPx(), cy - thumbH / 2f),
                    size = Size(size.width - 4.dp.toPx(), thumbH),
                    cornerRadius = CornerRadius(8.dp.toPx(), 8.dp.toPx()),
                )
            }
        }

        Text(
            text = when {
                !connected -> "SIN ENLACE ACTIVO"
                isHoldingDrag -> "ARRASTRANDO · SUELTA PARA SOLTAR CLICK"
                else -> "$transportLabel · 2x TAP ARRASTRAR · 2 DEDOS SCROLL"
            },
            color = if (isHoldingDrag) CeramicColors.Vermilion else CeramicColors.GraphiteMuted.copy(alpha = 0.8f),
            fontFamily = FontFamily.Monospace,
            fontSize = 9.sp,
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .padding(bottom = 10.dp, end = 24.dp),
        )
    }
}

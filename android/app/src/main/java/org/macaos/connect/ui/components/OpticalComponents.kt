package org.macaos.connect.ui.components

import android.graphics.Bitmap
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.scale
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlin.math.PI
import kotlin.math.atan2
import kotlin.math.cos
import kotlin.math.hypot
import kotlin.math.roundToInt
import kotlin.math.sin
import kotlinx.coroutines.launch
import org.macaos.connect.ui.theme.DeckColors

/** Fondo de chasis de vidrio óptico con micro-retícula técnica de puntos */
@Composable
fun OpticalChassis(
    modifier: Modifier = Modifier,
    content: @Composable BoxScope.() -> Unit,
) {
    Box(
        modifier = modifier
            .fillMaxSize()
            .background(
                Brush.linearGradient(
                    colors = listOf(DeckColors.ChassisTop, DeckColors.ChassisMid, DeckColors.ChassisBot),
                ),
            )
            .drawBehind {
                drawCircle(
                    brush = Brush.radialGradient(
                        colors = listOf(Color(0x18FFFFFF), Color.Transparent),
                        center = Offset(size.width * 0.2f, size.height * 0.08f),
                        radius = size.width * 0.85f,
                    ),
                )
                drawCircle(
                    brush = Brush.radialGradient(
                        colors = listOf(Color(0x157DCFFF), Color.Transparent),
                        center = Offset(size.width * 0.85f, size.height * 0.86f),
                        radius = size.width * 0.75f,
                    ),
                )
                val step = 12.dp.toPx()
                val r = 0.85.dp.toPx()
                val dotColor = Color(0x18FFFFFF)
                var y = step / 2f
                while (y < size.height) {
                    var x = step / 2f
                    while (x < size.width) {
                        drawCircle(dotColor, r, Offset(x, y))
                        x += step
                    }
                    y += step
                }
            },
        content = content,
    )
}

@Composable
fun GlowLed(
    color: Color,
    size: Dp = 7.dp,
) {
    val animColor by animateColorAsState(color, tween(280), label = "ledColor")
    Canvas(modifier = Modifier.size(size * 2.2f)) {
        val c = Offset(this.size.width / 2f, this.size.height / 2f)
        drawCircle(
            brush = Brush.radialGradient(
                colors = listOf(animColor.copy(alpha = 0.72f), Color.Transparent),
                center = c,
                radius = this.size.minDimension / 2f,
            ),
        )
        drawCircle(color = animColor, radius = size.toPx() / 2f, center = c)
    }
}

/** Barra inferior flotante Liquid Glass con píldora deslizante de resorte real */
@Composable
fun SpringOpticalDock(
    items: List<Pair<String, ImageVector>>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
) {
    val haptic = LocalHapticFeedback.current
    BoxWithConstraints(
        modifier = modifier
            .fillMaxWidth()
            .height(54.dp)
            .clip(RoundedCornerShape(999.dp))
            .background(Brush.verticalGradient(listOf(DeckColors.PillTop, DeckColors.PillBot)))
            .border(
                1.dp,
                Brush.verticalGradient(listOf(DeckColors.Specular, DeckColors.Rim)),
                RoundedCornerShape(999.dp),
            )
            .padding(4.dp),
    ) {
        val tabW = maxWidth / items.size
        val pillOffset by animateDpAsState(
            targetValue = tabW * selectedIndex,
            animationSpec = spring(
                dampingRatio = 0.68f,
                stiffness = Spring.StiffnessMediumLow,
            ),
            label = "dockSpring",
        )

        // Píldora líquida deslizante
        Box(
            modifier = Modifier
                .offset(x = pillOffset)
                .width(tabW)
                .fillMaxHeight()
                .clip(RoundedCornerShape(999.dp))
                .background(Brush.verticalGradient(listOf(Color(0x42FFFFFF), Color(0x18FFFFFF))))
                .border(
                    width = 1.dp,
                    brush = Brush.verticalGradient(listOf(Color(0x66FFFFFF), DeckColors.Accent.copy(alpha = 0.45f))),
                    shape = RoundedCornerShape(999.dp),
                ),
        )

        Row(modifier = Modifier.fillMaxSize()) {
            items.forEachIndexed { idx, (label, icon) ->
                val active = idx == selectedIndex
                val tint by animateColorAsState(
                    if (active) DeckColors.Accent else DeckColors.TextMuted,
                    tween(180),
                    label = "tabTint",
                )
                val iconScale by animateFloatAsState(
                    if (active) 1.08f else 0.96f,
                    spring(dampingRatio = 0.6f, stiffness = 500f),
                    label = "tabScale",
                )
                Column(
                    modifier = Modifier
                        .weight(1f)
                        .fillMaxHeight()
                        .clip(RoundedCornerShape(999.dp))
                        .clickable(
                            interactionSource = remember { MutableInteractionSource() },
                            indication = null,
                        ) {
                            if (!active) {
                                haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                onSelect(idx)
                            }
                        },
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.Center,
                ) {
                    Icon(
                        icon,
                        contentDescription = label,
                        tint = tint,
                        modifier = Modifier.size(18.dp).scale(iconScale),
                    )
                    Spacer(Modifier.height(1.dp))
                    Text(
                        text = label,
                        color = if (active) Color.White else DeckColors.TextMuted,
                        fontSize = 9.5.sp,
                        fontWeight = if (active) FontWeight.Bold else FontWeight.Medium,
                        maxLines = 1,
                    )
                }
            }
        }
    }
}

/** Módulo físico unificado con borde especular superior y aura opcional de carátula */
@Composable
fun OpticalUnitCard(
    modifier: Modifier = Modifier,
    auraBitmap: Bitmap? = null,
    content: @Composable () -> Unit,
) {
    Box(
        modifier = modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(20.dp))
            .background(Brush.verticalGradient(listOf(DeckColors.UnitTop, DeckColors.UnitBot)))
            .border(
                width = 1.dp,
                brush = Brush.verticalGradient(listOf(DeckColors.Specular, DeckColors.Rim)),
                shape = RoundedCornerShape(20.dp),
            ),
    ) {
        if (auraBitmap != null) {
            Image(
                bitmap = auraBitmap.asImageBitmap(),
                contentDescription = null,
                contentScale = ContentScale.Crop,
                modifier = Modifier.matchParentSize().alpha(0.16f),
            )
            Box(
                modifier = Modifier
                    .matchParentSize()
                    .background(Brush.verticalGradient(listOf(Color(0x99161922), Color(0xDD12151C)))),
            )
        }
        Box(modifier = Modifier.padding(12.dp)) {
            content()
        }
    }
}

/** Micro-pantalla OLED empotrada con reflejo diagonal y 10 segmentos LED animados */
@Composable
fun OledMicroDisplay(
    deviceTitle: String,
    rightText: String,
    ledColor: Color,
    barPercent: Int,
    barValueText: String,
    statusTag: String,
    tickerText: String,
) {
    Box(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(13.dp))
            .background(DeckColors.OledBlack)
            .border(1.dp, Color(0x24FFFFFF), RoundedCornerShape(13.dp))
            .drawBehind {
                val path = Path().apply {
                    moveTo(0f, 0f)
                    lineTo(size.width * 0.56f, 0f)
                    lineTo(size.width * 0.24f, size.height)
                    lineTo(0f, size.height)
                    close()
                }
                drawPath(
                    path = path,
                    brush = Brush.linearGradient(
                        colors = listOf(Color(0x16FFFFFF), Color(0x03FFFFFF)),
                        start = Offset.Zero,
                        end = Offset(size.width * 0.45f, size.height),
                    ),
                )
            }
            .padding(horizontal = 13.dp, vertical = 11.dp),
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(9.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    modifier = Modifier.weight(1f),
                ) {
                    GlowLed(color = ledColor, size = 6.5.dp)
                    Spacer(Modifier.width(5.dp))
                    Text(
                        text = deviceTitle,
                        color = DeckColors.TextPrimary,
                        fontSize = 13.5.sp,
                        fontWeight = FontWeight.SemiBold,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                Text(
                    text = rightText,
                    color = DeckColors.TextSecondary,
                    fontFamily = FontFamily.Monospace,
                    fontSize = 11.5.sp,
                    fontWeight = FontWeight.SemiBold,
                )
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    val lit = ((barPercent.coerceIn(0, 100) / 100f) * 10f).roundToInt()
                    val segBaseColor = if (barPercent <= 20) DeckColors.LedHot else DeckColors.LedOk
                    repeat(10) { idx ->
                        val on = idx < lit
                        val c by animateColorAsState(
                            if (on) segBaseColor else Color(0x1AFFFFFF),
                            tween(220),
                            label = "seg$idx",
                        )
                        Box(
                            modifier = Modifier
                                .width(6.dp)
                                .height(15.dp)
                                .clip(RoundedCornerShape(2.dp))
                                .background(c),
                        )
                    }
                    Spacer(Modifier.width(6.dp))
                    Text(
                        text = barValueText,
                        color = if (barPercent <= 20) DeckColors.LedHot else DeckColors.LedOk,
                        fontFamily = FontFamily.Monospace,
                        fontSize = 11.5.sp,
                        fontWeight = FontWeight.Bold,
                    )
                }
                Text(
                    text = statusTag,
                    color = DeckColors.TextMuted,
                    fontFamily = FontFamily.Monospace,
                    fontSize = 10.sp,
                    fontWeight = FontWeight.Bold,
                )
            }

            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(1.dp)
                    .background(Color(0x16FFFFFF)),
            )

            Text(
                text = tickerText,
                color = DeckColors.TextMuted,
                fontFamily = FontFamily.Monospace,
                fontSize = 10.sp,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

/** Dial Óptico rotatorio físico con inercia visual suave, carátula central y espectro radial 24 segmentos */
@Composable
fun RotaryOpticalDial(
    percent: Int,
    centerDisplay: String,
    unitLabel: String,
    muted: Boolean,
    coverBitmap: Bitmap?,
    spectrumBands: ByteArray,
    onPercentDrag: (Int) -> Unit,
    onPercentCommit: (Int) -> Unit,
    modifier: Modifier = Modifier,
) {
    val haptic = LocalHapticFeedback.current
    var isDragging by remember { mutableStateOf(false) }
    var lastHapticVal by remember { mutableStateOf(percent) }

    val smoothRatio by animateFloatAsState(
        targetValue = percent.coerceIn(0, 100) / 100f,
        animationSpec = if (isDragging) tween(16) else spring(dampingRatio = 0.78f, stiffness = 360f),
        label = "dialRatio",
    )
    val knobScale by animateFloatAsState(
        targetValue = if (isDragging) 1.035f else 1f,
        animationSpec = spring(dampingRatio = 0.65f, stiffness = 450f),
        label = "dialScale",
    )

    Box(
        modifier = modifier
            .size(230.dp)
            .scale(knobScale)
            .pointerInput(unitLabel) {
                awaitEachGesture {
                    val down = awaitFirstDown(requireUnconsumed = false)
                    val cx = size.width / 2f
                    val cy = size.height / 2f
                    isDragging = true

                    fun angleToPct(pt: Offset): Int {
                        var deg = (atan2((pt.y - cy).toDouble(), (pt.x - cx).toDouble()) * 180.0 / PI + 90.0).toFloat()
                        if (deg > 180f) deg -= 360f
                        val clamped = deg.coerceIn(-135f, 135f)
                        return (((clamped + 135f) / 270f) * 100f).roundToInt().coerceIn(0, 100)
                    }

                    var current = angleToPct(down.position)
                    onPercentDrag(current)
                    lastHapticVal = current

                    while (true) {
                        val ev = awaitPointerEvent()
                        val change = ev.changes.firstOrNull() ?: break
                        if (!change.pressed) {
                            isDragging = false
                            onPercentCommit(current)
                            break
                        }
                        change.consume()
                        val next = angleToPct(change.position)
                        if (next != current) {
                            current = next
                            onPercentDrag(current)
                            if (kotlin.math.abs(current - lastHapticVal) >= 4) {
                                lastHapticVal = current
                                haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                            }
                        }
                    }
                }
            },
        contentAlignment = Alignment.Center,
    ) {
        Canvas(modifier = Modifier.fillMaxSize()) {
            val cx = size.width / 2f
            val cy = size.height / 2f
            val center = Offset(cx, cy)
            val minDim = size.minDimension

            val count = 24
            val startDeg = -225f
            val sweepDeg = 270f
            val rInner = minDim * 0.37f

            for (i in 0 until count) {
                val frac = i.toFloat() / (count - 1).toFloat()
                val rad = Math.toRadians((startDeg + frac * sweepDeg).toDouble())
                val rawByte = if (i < spectrumBands.size) (spectrumBands[i].toInt() and 0xFF) else 0
                val norm = rawByte / 255f
                val rOuter = rInner + (minDim * 0.045f) + norm * (minDim * 0.075f)
                val p0 = Offset(cx + cos(rad).toFloat() * rInner, cy + sin(rad).toFloat() * rInner)
                val p1 = Offset(cx + cos(rad).toFloat() * rOuter, cy + sin(rad).toFloat() * rOuter)
                val filled = frac <= smoothRatio + 0.015f

                if (norm > 0.08f || filled) {
                    drawLine(
                        color = DeckColors.Accent.copy(alpha = if (norm > 0.08f) 0.22f else 0.14f),
                        start = p0,
                        end = p1,
                        strokeWidth = 10f,
                        cap = StrokeCap.Round,
                    )
                    drawLine(
                        color = DeckColors.Accent.copy(alpha = if (norm > 0.08f) (0.58f + norm * 0.42f) else 0.90f),
                        start = p0,
                        end = p1,
                        strokeWidth = 4.6f,
                        cap = StrokeCap.Round,
                    )
                } else {
                    drawLine(
                        color = Color(0x34FFFFFF),
                        start = p0,
                        end = p1,
                        strokeWidth = 3.6f,
                        cap = StrokeCap.Round,
                    )
                }
            }

            val wellR = minDim * 0.335f
            drawCircle(
                brush = Brush.radialGradient(
                    colors = listOf(Color(0xFF040507), Color(0xFF10131A)),
                    center = center,
                    radius = wellR,
                ),
                radius = wellR,
                center = center,
            )

            val knobR = minDim * 0.305f
            drawCircle(
                brush = Brush.sweepGradient(
                    colors = listOf(
                        Color(0xFF2B303C),
                        Color(0xFF616A7E),
                        Color(0xFF20242F),
                        Color(0xFF4B5366),
                        Color(0xFF232732),
                        Color(0xFF2B303C),
                    ),
                    center = center,
                ),
                radius = knobR,
                center = center,
            )
            drawCircle(
                brush = Brush.verticalGradient(
                    colors = listOf(Color(0x66FFFFFF), Color.Transparent, Color(0x88000000)),
                    startY = cy - knobR,
                    endY = cy + knobR,
                ),
                radius = knobR,
                center = center,
                style = Stroke(width = 2.2f),
            )
            drawCircle(
                color = Color(0x90000000),
                radius = knobR - 9f,
                center = center,
                style = Stroke(width = 1.6f),
            )

            val coreR = minDim * 0.21f
            drawCircle(
                brush = Brush.radialGradient(
                    colors = listOf(Color(0xFF1E222D), Color(0xFF06070A)),
                    center = Offset(cx, cy - coreR * 0.35f),
                    radius = coreR * 1.4f,
                ),
                radius = coreR,
                center = center,
            )
            drawCircle(
                color = Color(0x30FFFFFF),
                radius = coreR,
                center = center,
                style = Stroke(width = 1.8f),
            )

            val notchDeg = -135f + smoothRatio * 270f - 90f
            val notchRad = Math.toRadians(notchDeg.toDouble())
            val n0 = Offset(cx + cos(notchRad).toFloat() * (coreR + 5f), cy + sin(notchRad).toFloat() * (coreR + 5f))
            val n1 = Offset(cx + cos(notchRad).toFloat() * (knobR - 6f), cy + sin(notchRad).toFloat() * (knobR - 6f))
            drawLine(
                color = DeckColors.LedHot.copy(alpha = 0.42f),
                start = n0,
                end = n1,
                strokeWidth = 14f,
                cap = StrokeCap.Round,
            )
            drawLine(
                color = DeckColors.LedHot,
                start = n0,
                end = n1,
                strokeWidth = 6f,
                cap = StrokeCap.Round,
            )
        }

        // Carátula circular sutil en el centro del dial
        if (coverBitmap != null) {
            Image(
                bitmap = coverBitmap.asImageBitmap(),
                contentDescription = null,
                contentScale = ContentScale.Crop,
                modifier = Modifier
                    .size(92.dp)
                    .clip(CircleShape)
                    .alpha(0.30f),
            )
        }

        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Text(
                text = if (muted) "MUTE" else centerDisplay,
                color = if (muted) DeckColors.LedHot else Color.White,
                fontSize = if (muted) 18.sp else 23.sp,
                fontWeight = FontWeight.Bold,
                letterSpacing = (-0.5).sp,
            )
            Text(
                text = unitLabel,
                color = DeckColors.TextMuted,
                fontFamily = FontFamily.Monospace,
                fontSize = 9.sp,
                fontWeight = FontWeight.Bold,
                letterSpacing = 0.9.sp,
            )
        }
    }
}

/** Tecla mecánica de cristal empotrada en zócalo 3D (con hundimiento y rebote elástico) */
@Composable
fun SocketedGlassKeycap(
    title: String,
    subtitle: String,
    icon: ImageVector,
    ledColor: Color,
    modifier: Modifier = Modifier,
    onClick: () -> Unit,
) {
    val interaction = remember { MutableInteractionSource() }
    val pressed by interaction.collectIsPressedAsState()
    val haptic = LocalHapticFeedback.current
    val pressOffset by animateDpAsState(
        if (pressed) 2.5.dp else 0.dp,
        spring(dampingRatio = 0.65f, stiffness = 700f),
        label = "keyPress",
    )
    val pressScale by animateFloatAsState(
        if (pressed) 0.975f else 1f,
        spring(dampingRatio = 0.65f, stiffness = 700f),
        label = "keyScale",
    )

    Box(
        modifier = modifier
            .clip(RoundedCornerShape(17.dp))
            .background(DeckColors.Socket)
            .border(1.dp, Color(0x16FFFFFF), RoundedCornerShape(17.dp))
            .padding(5.dp),
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .offset(y = pressOffset)
                .scale(pressScale)
                .clip(RoundedCornerShape(12.dp))
                .background(Brush.verticalGradient(listOf(DeckColors.KeyTop, DeckColors.KeyMid, DeckColors.KeyBot)))
                .border(
                    width = 1.dp,
                    brush = Brush.verticalGradient(listOf(DeckColors.Specular, Color(0x20FFFFFF))),
                    shape = RoundedCornerShape(12.dp),
                )
                .clickable(interactionSource = interaction, indication = null) {
                    haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                    onClick()
                }
                .padding(horizontal = 12.dp, vertical = 11.dp),
            verticalArrangement = Arrangement.spacedBy(9.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Icon(icon, contentDescription = title, tint = DeckColors.TextPrimary, modifier = Modifier.size(18.dp))
                GlowLed(color = ledColor, size = 6.5.dp)
            }
            Column {
                Text(title, color = Color.White, fontSize = 13.sp, fontWeight = FontWeight.SemiBold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                Text(subtitle, color = DeckColors.TextSecondary.copy(alpha = 0.78f), fontSize = 10.5.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
        }
    }
}

@Composable
fun TransportKey(
    icon: ImageVector,
    contentDescription: String,
    highlighted: Boolean = false,
    tint: Color = DeckColors.TextPrimary,
    modifier: Modifier = Modifier,
    onClick: () -> Unit,
) {
    val interaction = remember { MutableInteractionSource() }
    val pressed by interaction.collectIsPressedAsState()
    val haptic = LocalHapticFeedback.current
    val yOff by animateDpAsState(if (pressed) 1.5.dp else 0.dp, label = "tKey")

    Box(
        modifier = modifier
            .height(38.dp)
            .offset(y = yOff)
            .clip(RoundedCornerShape(9.dp))
            .background(
                Brush.verticalGradient(
                    if (highlighted) listOf(Color(0xEE50586B), Color(0xEE2B303E))
                    else listOf(Color(0xDD414757), Color(0xEE242833)),
                ),
            )
            .border(
                1.dp,
                if (highlighted) DeckColors.Accent.copy(alpha = 0.55f) else DeckColors.RimHi,
                RoundedCornerShape(9.dp),
            )
            .clickable(interactionSource = interaction, indication = null) {
                haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                onClick()
            },
        contentAlignment = Alignment.Center,
    ) {
        Icon(icon, contentDescription = contentDescription, tint = tint, modifier = Modifier.size(19.dp))
    }
}

@Composable
fun OpticalToggle(
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
) {
    val haptic = LocalHapticFeedback.current
    val thumbX by animateDpAsState(
        if (checked) 20.dp else 0.dp,
        spring(dampingRatio = 0.65f, stiffness = 520f),
        label = "toggleX",
    )
    Box(
        modifier = Modifier
            .width(46.dp)
            .height(26.dp)
            .clip(RoundedCornerShape(999.dp))
            .background(if (checked) DeckColors.Accent.copy(alpha = 0.25f) else DeckColors.Socket)
            .border(
                1.dp,
                if (checked) DeckColors.Accent.copy(alpha = 0.65f) else DeckColors.Rim,
                RoundedCornerShape(999.dp),
            )
            .clickable {
                haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                onCheckedChange(!checked)
            }
            .padding(3.dp),
        contentAlignment = Alignment.CenterStart,
    ) {
        Box(
            modifier = Modifier
                .offset(x = thumbX)
                .size(18.dp)
                .clip(CircleShape)
                .background(if (checked) DeckColors.Accent else Color(0xFF5A6275)),
        )
    }
}

/**
 * Trackpad Óptico de baja latencia:
 * - No bloquea el hilo UI (encola deltas atómicos hacia TrackpadBatcher a 60 Hz)
 * - Onda expansiva animada en taps y estela luminosa bajo el dedo
 */
@Composable
fun OpticalTrackpadSurface(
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
    var glowPoint by remember { mutableStateOf<Offset?>(null) }
    var rippleCenter by remember { mutableStateOf<Offset?>(null) }
    var isHoldingDrag by remember { mutableStateOf(false) }
    val rippleProgress = remember { Animatable(1f) }
    val scope = rememberCoroutineScope()
    val haptic = LocalHapticFeedback.current

    Box(
        modifier = modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(20.dp))
            .background(Brush.verticalGradient(listOf(Color(0xEE11141C), Color(0xF607080C))))
            .border(
                1.dp,
                Brush.verticalGradient(
                    if (isHoldingDrag) listOf(DeckColors.Accent, DeckColors.Accent.copy(alpha = 0.35f))
                    else listOf(DeckColors.RimHi, DeckColors.Rim),
                ),
                RoundedCornerShape(20.dp),
            )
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
                    glowPoint = firstDown.position

                    while (true) {
                        val ev = awaitPointerEvent()
                        val pressed = ev.changes.filter { it.pressed }
                        if (pressed.isEmpty()) {
                            val tapPos = glowPoint
                            glowPoint = null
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
                                            rippleProgress.animateTo(1f, tween(320, easing = FastOutSlowInEasing))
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
                            glowPoint = Offset(avgX, avgY)
                            val deltaY = avgY - lastTwoY
                            lastTwoY = avgY
                            totalTravel += kotlin.math.abs(deltaY)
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
                            glowPoint = cur
                            val dxF = cur.x - lastSingle.x
                            val dyF = cur.y - lastSingle.y
                            lastSingle = cur
                            lastTwoY = cur.y
                            val dist = hypot(dxF, dyF)
                            totalTravel += dist

                            // Curva natural de touchpad: lento = precisión 1:1, rápido = aceleración progresiva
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
            glowPoint?.let { pt ->
                drawCircle(
                    brush = Brush.radialGradient(
                        colors = listOf(DeckColors.Accent.copy(alpha = if (isHoldingDrag) 0.48f else 0.34f), Color.Transparent),
                        center = pt,
                        radius = 86.dp.toPx(),
                    ),
                    center = pt,
                    radius = 86.dp.toPx(),
                )
            }
            val rp = rippleProgress.value
            val rc = rippleCenter
            if (rc != null && rp < 1f) {
                drawCircle(
                    color = DeckColors.Accent.copy(alpha = (1f - rp) * 0.65f),
                    radius = (14.dp.toPx() + rp * 64.dp.toPx()),
                    center = rc,
                    style = Stroke(width = 2.2.dp.toPx()),
                )
            }
        }

        Text(
            text = when {
                !connected -> "SIN ENLACE ACTIVO"
                isHoldingDrag -> "ARRASTRANDO · SUELTA PARA SOLTAR CLICK"
                else -> "$transportLabel · 2x TAP ARRASTRAR · 2 DEDOS SCROLL"
            },
            color = if (isHoldingDrag) DeckColors.Accent else DeckColors.TextMuted.copy(alpha = 0.78f),
            fontFamily = FontFamily.Monospace,
            fontSize = 9.2.sp,
            modifier = Modifier.align(Alignment.BottomCenter).padding(bottom = 12.dp),
        )
    }
}

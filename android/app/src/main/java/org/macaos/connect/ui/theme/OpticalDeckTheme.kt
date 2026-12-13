package org.macaos.connect.ui.theme

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

object DeckColors {
    val ChassisTop = Color(0xFF232731)
    val ChassisMid = Color(0xFF151820)
    val ChassisBot = Color(0xFF0E1016)
    val PillTop = Color(0xCC3A404F)
    val PillBot = Color(0xE01C1F28)
    val UnitTop = Color(0xCC313745)
    val UnitBot = Color(0xE8181B22)
    val Socket = Color(0xCC090B10)
    val KeyTop = Color(0xD850586A)
    val KeyMid = Color(0xE82A2E3A)
    val KeyBot = Color(0xF51B1E27)
    val OledBlack = Color(0xFF050608)
    val Rim = Color(0x1EFFFFFF)
    val RimHi = Color(0x38FFFFFF)
    val Specular = Color(0x4DFFFFFF)
    val TextPrimary = Color(0xFFF5F7FA)
    val TextSecondary = Color(0xFFCDD3DF)
    val TextMuted = Color(0xFF8C94A6)
    val Accent = Color(0xFF7DCFFF)
    val LedOk = Color(0xFF34D399)
    val LedWarn = Color(0xFFFBBF24)
    val LedHot = Color(0xFFFF5A36)
    val LedDanger = Color(0xFFF87171)
}

private val OpticalDarkScheme = darkColorScheme(
    primary = DeckColors.Accent,
    background = DeckColors.ChassisBot,
    surface = DeckColors.UnitBot,
    onPrimary = Color(0xFF07090E),
    onBackground = DeckColors.TextPrimary,
    onSurface = DeckColors.TextPrimary,
)

@Composable
fun OpticalDeckTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = OpticalDarkScheme,
        content = content,
    )
}

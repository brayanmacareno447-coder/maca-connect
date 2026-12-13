package org.macaos.connect.ui.theme

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp

object CeramicColors {
    // Lienzo y superficies en Cerámica Alabastro
    val Canvas = Color(0xFFF1EDE6)
    val Card = Color(0xFFF8F5EF)
    val CardSubtle = Color(0xFFE7E1D7)
    val Border = Color(0xFFD8D1C5)
    val BorderStrong = Color(0xFFC7BFB1)

    // Tintas sobre cerámica clara
    val Ink = Color(0xFF16181D)
    val InkSecondary = Color(0xFF5D5A54)
    val InkMuted = Color(0xFF8A857C)
    val Track = Color(0xFFD4CEC2)

    // Bloques oscuros (Grafito anodizado: Telemetría, Trackpad, Acciones)
    val Graphite = Color(0xFF1A1D24)
    val GraphiteSurface = Color(0xFF222630)
    val GraphiteRecessed = Color(0xFF12141A)
    val GraphiteBorder = Color(0x22FFFFFF)
    val GraphiteInk = Color(0xFFF4F5F7)
    val GraphiteMuted = Color(0xFF9EA5B2)

    // Color-blocking funcional (máximo 3 acentos con propósito)
    val Cobalt = Color(0xFF234DE0)
    val CobaltDeep = Color(0xFF1836A3)
    val CobaltInk = Color(0xFFF7F9FF)

    val Jade = Color(0xFF2FA87C)
    val JadeSoft = Color(0x282FA87C)
    val JadeInk = Color(0xFF7CE0B9)

    val Vermilion = Color(0xFFDC4E2A)
    val VermilionSoft = Color(0x24DC4E2A)
    val VermilionInk = Color(0xFFFFF8F5)

    val Amber = Color(0xFFE5A032)
    val AmberSoft = Color(0x28E5A032)
}

object CeramicRadius {
    val Card = 20.dp
    val Inner = 12.dp
    val Control = 10.dp
    val Pill = 999.dp
}

private val CeramicLightScheme = lightColorScheme(
    primary = CeramicColors.Cobalt,
    onPrimary = CeramicColors.CobaltInk,
    secondary = CeramicColors.Vermilion,
    onSecondary = CeramicColors.VermilionInk,
    tertiary = CeramicColors.Jade,
    background = CeramicColors.Canvas,
    onBackground = CeramicColors.Ink,
    surface = CeramicColors.Card,
    onSurface = CeramicColors.Ink,
    surfaceVariant = CeramicColors.CardSubtle,
    onSurfaceVariant = CeramicColors.InkSecondary,
    outline = CeramicColors.Border,
)

@Composable
fun CeramicTactileTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = CeramicLightScheme,
        content = content,
    )
}

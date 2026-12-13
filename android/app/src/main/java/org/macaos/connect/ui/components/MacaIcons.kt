package org.macaos.connect.ui.components

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.PathBuilder
import androidx.compose.ui.graphics.vector.path
import androidx.compose.ui.unit.dp

object MacaIcons {
    private val Ink = SolidColor(Color.Black)

    private fun stroked(
        name: String,
        strokeWidth: Float = 1.9f,
        block: PathBuilder.() -> Unit,
    ): ImageVector = ImageVector.Builder(
        name = name,
        defaultWidth = 24.dp,
        defaultHeight = 24.dp,
        viewportWidth = 24f,
        viewportHeight = 24f,
    ).apply {
        path(
            fill = null,
            stroke = Ink,
            strokeLineWidth = strokeWidth,
            strokeLineCap = StrokeCap.Round,
            strokeLineJoin = StrokeJoin.Round,
            pathBuilder = block,
        )
    }.build()

    private fun filled(
        name: String,
        block: PathBuilder.() -> Unit,
    ): ImageVector = ImageVector.Builder(
        name = name,
        defaultWidth = 24.dp,
        defaultHeight = 24.dp,
        viewportWidth = 24f,
        viewportHeight = 24f,
    ).apply {
        path(fill = Ink, pathBuilder = block)
    }.build()

    private fun PathBuilder.roundedRect(x: Float, y: Float, w: Float, h: Float, r: Float) {
        val rad = r.coerceAtMost(minOf(w, h) / 2f)
        moveTo(x + rad, y)
        lineTo(x + w - rad, y)
        quadTo(x + w, y, x + w, y + rad)
        lineTo(x + w, y + h - rad)
        quadTo(x + w, y + h, x + w - rad, y + h)
        lineTo(x + rad, y + h)
        quadTo(x, y + h, x, y + h - rad)
        lineTo(x, y + rad)
        quadTo(x, y, x + rad, y)
        close()
    }

    val Deck: ImageVector by lazy {
        stroked("MacaDeck") {
            roundedRect(3f, 3f, 8f, 18f, 2.4f)
            roundedRect(13.5f, 3f, 7.5f, 8.5f, 2.1f)
            roundedRect(13.5f, 14f, 7.5f, 7f, 2.1f)
        }
    }

    val Pad: ImageVector by lazy {
        stroked("MacaPad") {
            roundedRect(3.5f, 4f, 17f, 16f, 2.8f)
            moveTo(3.5f, 15.2f); lineTo(20.5f, 15.2f)
            moveTo(12f, 15.2f); lineTo(12f, 20f)
        }
    }

    val Apps: ImageVector by lazy {
        stroked("MacaApps") {
            roundedRect(4f, 4f, 6.8f, 6.8f, 1.8f)
            roundedRect(13.2f, 4f, 6.8f, 6.8f, 1.8f)
            roundedRect(4f, 13.2f, 6.8f, 6.8f, 1.8f)
            roundedRect(13.2f, 13.2f, 6.8f, 6.8f, 1.8f)
        }
    }

    val Files: ImageVector by lazy {
        stroked("MacaFiles") {
            moveTo(3.5f, 7.5f)
            quadTo(3.5f, 5.2f, 5.8f, 5.2f)
            lineTo(9.2f, 5.2f)
            lineTo(11.2f, 7.6f)
            lineTo(18.2f, 7.6f)
            quadTo(20.5f, 7.6f, 20.5f, 9.9f)
            lineTo(20.5f, 17.2f)
            quadTo(20.5f, 19.5f, 18.2f, 19.5f)
            lineTo(5.8f, 19.5f)
            quadTo(3.5f, 19.5f, 3.5f, 17.2f)
            close()
            moveTo(8f, 13.8f); lineTo(16f, 13.8f)
        }
    }

    val Link: ImageVector by lazy {
        stroked("MacaLink") {
            moveTo(9.4f, 14.6f); lineTo(14.6f, 9.4f)
            moveTo(10.5f, 6.5f); lineTo(12.2f, 4.8f)
            quadTo(15.2f, 2.2f, 18.2f, 5.2f)
            quadTo(21.2f, 8.2f, 18.5f, 11.2f)
            lineTo(16.8f, 12.9f)
            moveTo(13.5f, 17.5f); lineTo(11.8f, 19.2f)
            quadTo(8.8f, 21.8f, 5.8f, 18.8f)
            quadTo(2.8f, 15.8f, 5.5f, 12.8f)
            lineTo(7.2f, 11.1f)
        }
    }

    val Play: ImageVector by lazy {
        filled("MacaPlay") {
            moveTo(7.6f, 5.2f)
            lineTo(19.2f, 12f)
            lineTo(7.6f, 18.8f)
            close()
        }
    }

    val Pause: ImageVector by lazy {
        filled("MacaPause") {
            roundedRect(6.2f, 4.8f, 4.2f, 14.4f, 1.5f)
            roundedRect(13.6f, 4.8f, 4.2f, 14.4f, 1.5f)
        }
    }

    val Prev: ImageVector by lazy {
        filled("MacaPrev") {
            roundedRect(5f, 5.5f, 2.4f, 13f, 1.1f)
            moveTo(18.4f, 5.8f)
            lineTo(9.4f, 12f)
            lineTo(18.4f, 18.2f)
            close()
        }
    }

    val Next: ImageVector by lazy {
        filled("MacaNext") {
            roundedRect(16.6f, 5.5f, 2.4f, 13f, 1.1f)
            moveTo(5.6f, 5.8f)
            lineTo(14.6f, 12f)
            lineTo(5.6f, 18.2f)
            close()
        }
    }

    val Volume: ImageVector by lazy {
        stroked("MacaVolume") {
            moveTo(4f, 9.5f); lineTo(8f, 9.5f); lineTo(12.8f, 5.5f); lineTo(12.8f, 18.5f); lineTo(8f, 14.5f); lineTo(4f, 14.5f); close()
            moveTo(16.2f, 9f); quadTo(18.5f, 12f, 16.2f, 15f)
            moveTo(18.8f, 6.5f); quadTo(22.2f, 12f, 18.8f, 17.5f)
        }
    }

    val Mute: ImageVector by lazy {
        stroked("MacaMute") {
            moveTo(4f, 9.5f); lineTo(8f, 9.5f); lineTo(12.8f, 5.5f); lineTo(12.8f, 18.5f); lineTo(8f, 14.5f); lineTo(4f, 14.5f); close()
            moveTo(16.2f, 9.2f); lineTo(20.8f, 14.8f)
            moveTo(20.8f, 9.2f); lineTo(16.2f, 14.8f)
        }
    }

    val Sun: ImageVector by lazy {
        stroked("MacaSun") {
            roundedRect(8.2f, 8.2f, 7.6f, 7.6f, 3.8f)
            moveTo(12f, 3.2f); lineTo(12f, 5.4f)
            moveTo(12f, 18.6f); lineTo(12f, 20.8f)
            moveTo(3.2f, 12f); lineTo(5.4f, 12f)
            moveTo(18.6f, 12f); lineTo(20.8f, 12f)
            moveTo(5.8f, 5.8f); lineTo(7.4f, 7.4f)
            moveTo(16.6f, 16.6f); lineTo(18.2f, 18.2f)
            moveTo(18.2f, 5.8f); lineTo(16.6f, 7.4f)
            moveTo(7.4f, 16.6f); lineTo(5.8f, 18.2f)
        }
    }

    val Screen: ImageVector by lazy {
        stroked("MacaScreen") {
            roundedRect(3f, 4.5f, 18f, 12.2f, 2.4f)
            moveTo(8.5f, 20f); lineTo(15.5f, 20f)
            moveTo(12f, 16.7f); lineTo(12f, 20f)
        }
    }

    val Shutter: ImageVector by lazy {
        stroked("MacaShutter") {
            roundedRect(3.5f, 6.5f, 17f, 12.5f, 2.6f)
            moveTo(8.5f, 6.5f); lineTo(10f, 4.4f); lineTo(14f, 4.4f); lineTo(15.5f, 6.5f)
            roundedRect(9.2f, 9.8f, 5.6f, 5.6f, 2.8f)
        }
    }

    val Headphones: ImageVector by lazy {
        stroked("MacaHeadphones") {
            moveTo(4.2f, 13.5f)
            quadTo(4.2f, 5f, 12f, 5f)
            quadTo(19.8f, 5f, 19.8f, 13.5f)
            roundedRect(3.5f, 13f, 3.8f, 6.5f, 1.8f)
            roundedRect(16.7f, 13f, 3.8f, 6.5f, 1.8f)
        }
    }

    val Moon: ImageVector by lazy {
        stroked("MacaMoon") {
            moveTo(19.2f, 14.4f)
            quadTo(12.2f, 15.2f, 9.6f, 8.8f)
            quadTo(8.8f, 6.6f, 9.8f, 4.6f)
            quadTo(4.2f, 6.2f, 4.5f, 12.6f)
            quadTo(4.8f, 19.4f, 12.2f, 19.5f)
            quadTo(17.4f, 19.5f, 19.2f, 14.4f)
            close()
        }
    }

    val Lock: ImageVector by lazy {
        stroked("MacaLock") {
            roundedRect(5f, 10.5f, 14f, 9.6f, 2.6f)
            moveTo(8.5f, 10.5f); lineTo(8.5f, 7.8f)
            quadTo(8.5f, 4.3f, 12f, 4.3f)
            quadTo(15.5f, 4.3f, 15.5f, 7.8f)
            lineTo(15.5f, 10.5f)
            moveTo(12f, 14.2f); lineTo(12f, 16.4f)
        }
    }

    val Bell: ImageVector by lazy {
        stroked("MacaBell") {
            moveTo(6.5f, 10.5f)
            quadTo(6.5f, 4.6f, 12f, 4.6f)
            quadTo(17.5f, 4.6f, 17.5f, 10.5f)
            lineTo(19f, 16.2f)
            lineTo(5f, 16.2f)
            close()
            moveTo(10f, 19.2f); quadTo(12f, 20.8f, 14f, 19.2f)
        }
    }

    val Upload: ImageVector by lazy {
        stroked("MacaUpload") {
            moveTo(12f, 15.5f); lineTo(12f, 5.2f)
            moveTo(7.8f, 9.4f); lineTo(12f, 5.2f); lineTo(16.2f, 9.4f)
            moveTo(4.5f, 16.5f); lineTo(4.5f, 18.2f)
            quadTo(4.5f, 20.2f, 6.5f, 20.2f)
            lineTo(17.5f, 20.2f)
            quadTo(19.5f, 20.2f, 19.5f, 18.2f)
            lineTo(19.5f, 16.5f)
        }
    }

    val Download: ImageVector by lazy {
        stroked("MacaDownload") {
            moveTo(12f, 5.2f); lineTo(12f, 15.5f)
            moveTo(7.8f, 11.3f); lineTo(12f, 15.5f); lineTo(16.2f, 11.3f)
            moveTo(4.5f, 16.5f); lineTo(4.5f, 18.2f)
            quadTo(4.5f, 20.2f, 6.5f, 20.2f)
            lineTo(17.5f, 20.2f)
            quadTo(19.5f, 20.2f, 19.5f, 18.2f)
            lineTo(19.5f, 16.5f)
        }
    }

    val Copy: ImageVector by lazy {
        stroked("MacaCopy") {
            roundedRect(9f, 9f, 11f, 11f, 2.2f)
            moveTo(6.2f, 15f); lineTo(5.6f, 15f)
            quadTo(3.8f, 15f, 3.8f, 13.2f)
            lineTo(3.8f, 5.8f)
            quadTo(3.8f, 4f, 5.6f, 4f)
            lineTo(13f, 4f)
            quadTo(14.8f, 4f, 14.8f, 5.8f)
            lineTo(14.8f, 6.4f)
        }
    }

    val Qr: ImageVector by lazy {
        stroked("MacaQr") {
            roundedRect(4f, 4f, 6f, 6f, 1.2f)
            roundedRect(14f, 4f, 6f, 6f, 1.2f)
            roundedRect(4f, 14f, 6f, 6f, 1.2f)
            moveTo(14f, 14f); lineTo(16.5f, 14f); lineTo(16.5f, 16.5f); lineTo(14f, 16.5f); close()
            moveTo(19.5f, 14f); lineTo(19.5f, 19.5f); lineTo(14f, 19.5f)
        }
    }

    val Send: ImageVector by lazy {
        stroked("MacaSend") {
            moveTo(4.2f, 11.4f); lineTo(19.8f, 4.6f); lineTo(14.8f, 19.8f); lineTo(11.4f, 13.4f); close()
            moveTo(11.4f, 13.4f); lineTo(19.8f, 4.6f)
        }
    }

    val Fullscreen: ImageVector by lazy {
        stroked("MacaFullscreen") {
            moveTo(4.5f, 9.2f); lineTo(4.5f, 4.5f); lineTo(9.2f, 4.5f)
            moveTo(14.8f, 4.5f); lineTo(19.5f, 4.5f); lineTo(19.5f, 9.2f)
            moveTo(19.5f, 14.8f); lineTo(19.5f, 19.5f); lineTo(14.8f, 19.5f)
            moveTo(9.2f, 19.5f); lineTo(4.5f, 19.5f); lineTo(4.5f, 14.8f)
        }
    }
}

package org.macaos.connect

object NativeCore {
    init {
        System.loadLibrary("maca_connect_mobile_core")
    }

    external fun coreVersion(): String
    external fun sanitizeFilename(raw: String): String
    external fun isValidHttpUrl(raw: String): Boolean
    external fun udpConfigure(host: String, port: Int, tagHex: String): Boolean
    external fun udpMove(dx: Int, dy: Int): Boolean
    external fun udpScroll(dx: Int, dy: Int): Boolean
    external fun udpClick(buttonCode: Int): Boolean
    external fun udpButtonDown(buttonCode: Int): Boolean
    external fun udpButtonUp(buttonCode: Int): Boolean
    external fun udpClose()
}

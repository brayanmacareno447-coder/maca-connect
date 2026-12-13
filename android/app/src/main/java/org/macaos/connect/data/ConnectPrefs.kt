package org.macaos.connect.data

import android.content.Context

data class PairedSession(
    val host: String,
    val port: Int,
    val token: String,
    val hostName: String,
    val udpPort: Int = 47292,
    val tagHex: String = "",
) {
    val isValid: Boolean get() = host.isNotBlank() && port > 0 && token.isNotBlank()
    val baseUrl: String get() = "http://$host:$port"
}

object ConnectPrefs {
    private const val FILE = "maca_optical_deck_prefs"

    fun load(context: Context): PairedSession? {
        val sp = context.getSharedPreferences(FILE, Context.MODE_PRIVATE)
        val host = sp.getString("host", "").orEmpty()
        val port = sp.getInt("port", 47291)
        val token = sp.getString("token", "").orEmpty()
        val hostName = sp.getString("host_name", "Maca OS").orEmpty()
        val udpPort = sp.getInt("udp_port", 47292)
        val tagHex = sp.getString("tag_hex", "").orEmpty()
        if (host.isBlank() || token.isBlank()) return null
        return PairedSession(host, port, token, hostName, udpPort, tagHex)
    }

    fun save(context: Context, session: PairedSession) {
        context.getSharedPreferences(FILE, Context.MODE_PRIVATE).edit()
            .putString("host", session.host)
            .putInt("port", session.port)
            .putString("token", session.token)
            .putString("host_name", session.hostName)
            .putInt("udp_port", session.udpPort)
            .putString("tag_hex", session.tagHex)
            .apply()
    }

    fun clear(context: Context) {
        context.getSharedPreferences(FILE, Context.MODE_PRIVATE).edit()
            .remove("token")
            .remove("tag_hex")
            .apply()
    }

    fun loadSyncedApps(context: Context): Set<String> {
        val sp = context.getSharedPreferences(FILE, Context.MODE_PRIVATE)
        return sp.getStringSet("synced_apps", emptySet()).orEmpty().toSet()
    }

    fun toggleSyncedApp(context: Context, pkg: String, enabled: Boolean): Set<String> {
        val current = loadSyncedApps(context).toMutableSet()
        if (enabled) current.add(pkg) else current.remove(pkg)
        context.getSharedPreferences(FILE, Context.MODE_PRIVATE).edit()
            .putStringSet("synced_apps", current)
            .apply()
        return current
    }
}

package org.macaos.connect.data

import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.net.Uri
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import android.os.BatteryManager
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import android.provider.OpenableColumns
import java.io.File
import java.io.IOException
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicReference
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.MultipartBody
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener
import okio.ByteString
import okio.ByteString.Companion.toByteString
import org.json.JSONArray
import org.json.JSONObject
import org.macaos.connect.NativeCore

data class PcSystemStats(
    val cpuPercent: Float = 0f,
    val ramUsedGb: Float = 0f,
    val ramTotalGb: Float = 0f,
    val tempC: Float? = null,
    val batteryPercent: Int? = null,
    val batteryCharging: Boolean = false,
    val volumePercent: Int = 50,
    val muted: Boolean = false,
    val brightnessPercent: Int = 80,
    val nightLight: Boolean = false,
)

data class PcMediaStatus(
    val status: String = "",
    val title: String = "Sin reproducción",
    val artist: String = "Audio de Maca OS",
    val artUrl: String = "",
    val hasLocalArt: Boolean = false,
    val volumePercent: Int = 50,
    val muted: Boolean = false,
    val positionSecs: Double = 0.0,
    val lengthSecs: Double = 0.0,
)

data class PcMacro(
    val id: String,
    val label: String,
    val icon: String,
)

data class AudioSinkItem(
    val name: String,
    val description: String,
    val isDefault: Boolean,
)

data class PcFileItem(
    val name: String,
    val sizeBytes: Long,
    val direction: String,
)

data class ClipboardHistoryItem(
    val text: String,
    val source: String,
    val timestamp: Long,
)

data class DiscoveredHost(
    val name: String,
    val host: String,
    val port: Int,
)

/**
 * Cola atómica sin bloqueo para el Trackpad:
 * acumula eventos táctiles de 120-240 Hz sin tocar la red en el hilo UI,
 * y vacía deltas combinados a 60 Hz constantes en segundo plano.
 */
class TrackpadBatcher {
    private val accMoveX = AtomicInteger(0)
    private val accMoveY = AtomicInteger(0)
    private val accScrollX = AtomicInteger(0)
    private val accScrollY = AtomicInteger(0)
    private val controlWs = AtomicReference<WebSocket?>(null)
    @Volatile var useUdp: Boolean = false

    fun attachWebSocket(ws: WebSocket?) {
        controlWs.set(ws)
    }

    fun queueMove(dx: Int, dy: Int) {
        if (dx != 0) accMoveX.addAndGet(dx)
        if (dy != 0) accMoveY.addAndGet(dy)
    }

    fun queueScroll(dx: Int, dy: Int) {
        if (dx != 0) accScrollX.addAndGet(dx)
        if (dy != 0) accScrollY.addAndGet(dy)
    }

    fun flushOnce() {
        val mx = accMoveX.getAndSet(0)
        val my = accMoveY.getAndSet(0)
        if (mx != 0 || my != 0) {
            sendXy(0x01, mx, my)
        }
        val sx = accScrollX.getAndSet(0)
        val sy = accScrollY.getAndSet(0)
        if (sx != 0 || sy != 0) {
            sendXy(0x02, sx, sy)
        }
    }

    fun sendButtonDown(btnCode: Int) {
        if (useUdp && runCatching { NativeCore.udpButtonDown(btnCode) }.getOrDefault(false)) return
        val ws = controlWs.get() ?: return
        ws.send(byteArrayOf(0x04, btnCode.coerceIn(1, 7).toByte()).toByteString())
    }

    fun sendButtonUp(btnCode: Int) {
        if (useUdp && runCatching { NativeCore.udpButtonUp(btnCode) }.getOrDefault(false)) return
        val ws = controlWs.get() ?: return
        ws.send(byteArrayOf(0x05, btnCode.coerceIn(1, 7).toByte()).toByteString())
    }

    fun sendClick(btnCode: Int) {
        if (useUdp && runCatching { NativeCore.udpClick(btnCode) }.getOrDefault(false)) return
        val ws = controlWs.get() ?: return
        val bytes = byteArrayOf(0x03, btnCode.coerceIn(1, 7).toByte())
        ws.send(bytes.toByteString())
    }

    fun sendAbsMove(nx: Int, ny: Int) {
        val ws = controlWs.get() ?: return
        val cx = nx.coerceIn(0, 65535)
        val cy = ny.coerceIn(0, 65535)
        val bytes = byteArrayOf(
            0x06,
            ((cx ushr 8) and 0xFF).toByte(),
            (cx and 0xFF).toByte(),
            ((cy ushr 8) and 0xFF).toByte(),
            (cy and 0xFF).toByte(),
        )
        ws.send(bytes.toByteString())
    }

    fun sendAbsClick(btnCode: Int, nx: Int, ny: Int) {
        val ws = controlWs.get() ?: return
        val cx = nx.coerceIn(0, 65535)
        val cy = ny.coerceIn(0, 65535)
        val bytes = byteArrayOf(
            0x07,
            btnCode.coerceIn(1, 7).toByte(),
            ((cx ushr 8) and 0xFF).toByte(),
            (cx and 0xFF).toByte(),
            ((cy ushr 8) and 0xFF).toByte(),
            (cy and 0xFF).toByte(),
        )
        ws.send(bytes.toByteString())
    }

    private fun sendXy(opcode: Int, dx: Int, dy: Int) {
        if (useUdp) {
            val ok = if (opcode == 0x01) {
                runCatching { NativeCore.udpMove(dx, dy) }.getOrDefault(false)
            } else {
                runCatching { NativeCore.udpScroll(dx, dy) }.getOrDefault(false)
            }
            if (ok) return
        }
        val ws = controlWs.get() ?: return
        val cx = dx.coerceIn(Short.MIN_VALUE.toInt(), Short.MAX_VALUE.toInt())
        val cy = dy.coerceIn(Short.MIN_VALUE.toInt(), Short.MAX_VALUE.toInt())
        val bytes = byteArrayOf(
            opcode.toByte(),
            ((cx shr 8) and 0xFF).toByte(),
            (cx and 0xFF).toByte(),
            ((cy shr 8) and 0xFF).toByte(),
            (cy and 0xFF).toByte(),
        )
        ws.send(bytes.toByteString())
    }
}

object MacaApiClient {
    private val jsonType = "application/json; charset=utf-8".toMediaType()
    private val client = OkHttpClient.Builder()
        .connectTimeout(7, TimeUnit.SECONDS)
        .readTimeout(15, TimeUnit.SECONDS)
        .writeTimeout(45, TimeUnit.SECONDS)
        .retryOnConnectionFailure(true)
        .build()

    private val wsClient = OkHttpClient.Builder()
        .connectTimeout(7, TimeUnit.SECONDS)
        .readTimeout(0, TimeUnit.MILLISECONDS)
        .pingInterval(15, TimeUnit.SECONDS)
        .build()

    fun parsePairingInput(rawHost: String, rawPort: String, rawCodeOrUrl: String): Triple<String, Int, String> {
        val trimmed = rawCodeOrUrl.trim()
        if (trimmed.startsWith("http://") || trimmed.startsWith("https://") || trimmed.startsWith("macaconnect://")) {
            val uri = Uri.parse(trimmed)
            val h = uri.getQueryParameter("host") ?: uri.host ?: rawHost.trim()
            val p = uri.getQueryParameter("port")?.toIntOrNull()
                ?: if (uri.port > 0) uri.port else (rawPort.toIntOrNull() ?: 47291)
            val code = uri.getQueryParameter("code")
                ?: uri.getQueryParameter("pair")
                ?: uri.getQueryParameter("pin")
                ?: ""
            return Triple(h, p, code)
        }
        return Triple(rawHost.trim(), rawPort.toIntOrNull() ?: 47291, trimmed)
    }

    fun deviceDisplayName(): String {
        val brand = Build.MANUFACTURER.orEmpty().trim()
        val model = Build.MODEL.orEmpty().trim()
        return when {
            model.isBlank() -> "Android"
            model.startsWith(brand, ignoreCase = true) -> model
            brand.isBlank() -> model
            else -> "${brand.replaceFirstChar { it.uppercase() }} $model"
        }
    }

    fun pairExchange(host: String, port: Int, codeOrPin: String): Result<PairedSession> = runCatching {
        val bodyJson = JSONObject()
            .put("code_or_pin", codeOrPin.trim())
            .put("device_name", deviceDisplayName())
        val req = Request.Builder()
            .url("http://$host:$port/api/pair/exchange")
            .post(bodyJson.toString().toRequestBody(jsonType))
            .build()
        client.newCall(req).execute().use { resp ->
            val txt = resp.body?.string().orEmpty()
            if (!resp.isSuccessful) {
                throw IOException("Error ${resp.code}: ${txt.ifBlank { "PIN/código inválido o expirado" }}")
            }
            val obj = JSONObject(txt)
            val token = obj.getString("token")
            val hostName = obj.optString("host_name", "Maca OS")
            val base = PairedSession(host = host, port = port, token = token, hostName = hostName)
            val udp = fetchUdpInfo(base).getOrNull()
            if (udp != null) base.copy(udpPort = udp.first, tagHex = udp.second) else base
        }
    }

    fun fetchUdpInfo(session: PairedSession): Result<Pair<Int, String>> = runCatching {
        val req = authReq(session, "/api/udp/info").get().build()
        client.newCall(req).execute().use { resp ->
            if (!resp.isSuccessful) throw IOException("HTTP ${resp.code}")
            val obj = JSONObject(resp.body?.string().orEmpty())
            Pair(obj.optInt("udp_port", 47292), obj.optString("tag_hex", ""))
        }
    }

    fun fetchStats(session: PairedSession): Result<PcSystemStats> = runCatching {
        val req = authReq(session, "/api/system/stats").get().build()
        client.newCall(req).execute().use { resp ->
            if (!resp.isSuccessful) throw IOException("HTTP ${resp.code}")
            val o = JSONObject(resp.body?.string().orEmpty())
            PcSystemStats(
                cpuPercent = o.optDouble("cpu_percent", 0.0).toFloat(),
                ramUsedGb = o.optDouble("ram_used_gb", 0.0).toFloat(),
                ramTotalGb = o.optDouble("ram_total_gb", 0.0).toFloat(),
                tempC = if (o.isNull("temp_c")) null else o.optDouble("temp_c").toFloat(),
                batteryPercent = if (o.isNull("battery_percent")) null else o.optInt("battery_percent"),
                batteryCharging = o.optBoolean("battery_charging", false),
                volumePercent = o.optInt("volume_percent", 50),
                muted = o.optBoolean("muted", false),
                brightnessPercent = o.optInt("brightness_percent", 80),
                nightLight = o.optBoolean("night_light", false),
            )
        }
    }

    fun fetchMedia(session: PairedSession): Result<PcMediaStatus> = runCatching {
        val req = authReq(session, "/api/media").get().build()
        client.newCall(req).execute().use { resp ->
            if (!resp.isSuccessful) throw IOException("HTTP ${resp.code}")
            val o = JSONObject(resp.body?.string().orEmpty())
            PcMediaStatus(
                status = o.optString("status", ""),
                title = o.optString("title", "").ifBlank { "Sin reproducción" },
                artist = o.optString("artist", "").ifBlank { "Audio de Maca OS" },
                artUrl = o.optString("art_url", ""),
                hasLocalArt = o.optBoolean("has_local_art", false),
                volumePercent = o.optInt("volume_percent", 50),
                muted = o.optBoolean("muted", false),
                positionSecs = o.optDouble("position_secs", 0.0),
                lengthSecs = o.optDouble("length_secs", 0.0),
            )
        }
    }

    fun fetchMediaArt(session: PairedSession): Bitmap? = runCatching {
        val req = authReq(session, "/api/media/art").get().build()
        client.newCall(req).execute().use { resp ->
            if (!resp.isSuccessful) return@use null
            val bytes = resp.body?.bytes() ?: return@use null
            if (bytes.isEmpty()) null else BitmapFactory.decodeByteArray(bytes, 0, bytes.size)
        }
    }.getOrNull()

    fun fetchMacros(session: PairedSession): Result<List<PcMacro>> = runCatching {
        val req = authReq(session, "/api/macros").get().build()
        client.newCall(req).execute().use { resp ->
            if (!resp.isSuccessful) throw IOException("HTTP ${resp.code}")
            val arr = JSONArray(resp.body?.string().orEmpty())
            buildList {
                for (i in 0 until arr.length()) {
                    val o = arr.getJSONObject(i)
                    add(PcMacro(o.optString("id"), o.optString("label"), o.optString("icon")))
                }
            }
        }
    }

    fun fetchAudioSinks(session: PairedSession): Result<List<AudioSinkItem>> = runCatching {
        val req = authReq(session, "/api/audio/sinks").get().build()
        client.newCall(req).execute().use { resp ->
            if (!resp.isSuccessful) throw IOException("HTTP ${resp.code}")
            val arr = JSONArray(resp.body?.string().orEmpty())
            buildList {
                for (i in 0 until arr.length()) {
                    val o = arr.getJSONObject(i)
                    val name = o.optString("name")
                    val desc = o.optString("description").ifBlank { o.optString("label").ifBlank { name } }
                    val isDef = o.optBoolean("is_default", o.optBoolean("default", o.optBoolean("active", false)))
                    if (name.isNotBlank()) add(AudioSinkItem(name, desc, isDef))
                }
            }
        }
    }

    fun setAudioSink(session: PairedSession, name: String): Result<Unit> =
        postJson(session, "/api/audio/sinks", JSONObject().put("name", name))

    fun fetchFiles(session: PairedSession): Result<List<PcFileItem>> = runCatching {
        val req = authReq(session, "/api/files").get().build()
        client.newCall(req).execute().use { resp ->
            if (!resp.isSuccessful) throw IOException("HTTP ${resp.code}")
            val raw = resp.body?.string().orEmpty().trim()
            val out = mutableListOf<PcFileItem>()
            fun readArr(arr: JSONArray, defaultDir: String) {
                for (i in 0 until arr.length()) {
                    val o = arr.getJSONObject(i)
                    out.add(
                        PcFileItem(
                            name = o.optString("name"),
                            sizeBytes = o.optLong("size_bytes", 0L),
                            direction = o.optString("direction", defaultDir),
                        ),
                    )
                }
            }
            if (raw.startsWith("[")) {
                readArr(JSONArray(raw), "shared")
            } else if (raw.startsWith("{")) {
                val obj = JSONObject(raw)
                obj.optJSONArray("shared")?.let { readArr(it, "shared") }
                obj.optJSONArray("incoming")?.let { readArr(it, "incoming") }
            }
            out
        }
    }

    fun downloadPcFile(context: Context, session: PairedSession, fileName: String): Result<String> = runCatching {
        val req = authReq(session, "/api/files/download/${Uri.encode(fileName)}").get().build()
        client.newCall(req).execute().use { resp ->
            if (!resp.isSuccessful) throw IOException("HTTP ${resp.code}")
            val bytes = resp.body?.bytes() ?: throw IOException("Archivo vacío")
            val mime = resp.header("Content-Type") ?: "application/octet-stream"
            saveToDownloads(context, fileName, mime, bytes)
        }
    }

    fun takeAndFetchScreenshot(session: PairedSession): Result<Bitmap> = runCatching {
        val postReq = authReq(session, "/api/screenshot")
            .post("{}".toRequestBody(jsonType))
            .build()
        client.newCall(postReq).execute().use { resp ->
            if (!resp.isSuccessful) throw IOException("No se pudo capturar (HTTP ${resp.code})")
        }
        val getReq = authReq(session, "/api/screenshot/latest").get().build()
        client.newCall(getReq).execute().use { resp ->
            if (!resp.isSuccessful) throw IOException("No se pudo leer captura (HTTP ${resp.code})")
            val bytes = resp.body?.bytes() ?: throw IOException("Captura vacía")
            BitmapFactory.decodeByteArray(bytes, 0, bytes.size) ?: throw IOException("Imagen inválida")
        }
    }

    fun saveBitmapToDownloads(context: Context, bmp: Bitmap, prefix: String = "MacaPC"): Result<String> = runCatching {
        val baos = java.io.ByteArrayOutputStream()
        bmp.compress(Bitmap.CompressFormat.JPEG, 92, baos)
        val name = "${prefix}_${System.currentTimeMillis()}.jpg"
        saveToDownloads(context, name, "image/jpeg", baos.toByteArray())
    }

    private fun saveToDownloads(context: Context, fileName: String, mime: String, bytes: ByteArray): String {
        val cleanName = runCatching { NativeCore.sanitizeFilename(fileName) }.getOrDefault("").ifBlank { fileName }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            val values = ContentValues().apply {
                put(MediaStore.Downloads.DISPLAY_NAME, cleanName)
                put(MediaStore.Downloads.MIME_TYPE, mime)
                put(MediaStore.Downloads.RELATIVE_PATH, "${Environment.DIRECTORY_DOWNLOADS}/MacaConnect")
            }
            val uri = context.contentResolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, values)
                ?: throw IOException("No se pudo crear archivo en Descargas")
            context.contentResolver.openOutputStream(uri)?.use { it.write(bytes) }
                ?: throw IOException("No se pudo escribir archivo")
            return "Descargas/MacaConnect/$cleanName"
        } else {
            val dir = File(Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS), "MacaConnect")
            dir.mkdirs()
            val target = File(dir, cleanName)
            target.writeBytes(bytes)
            return target.name
        }
    }

    fun fetchClipboardHistory(session: PairedSession): Result<List<ClipboardHistoryItem>> = runCatching {
        val req = authReq(session, "/api/clipboard/history").get().build()
        client.newCall(req).execute().use { resp ->
            if (!resp.isSuccessful) throw IOException("HTTP ${resp.code}")
            val arr = JSONArray(resp.body?.string().orEmpty())
            buildList {
                for (i in 0 until arr.length()) {
                    val o = arr.getJSONObject(i)
                    add(ClipboardHistoryItem(o.optString("text"), o.optString("source", "pc"), o.optLong("timestamp", 0L)))
                }
            }
        }
    }

    fun setVolume(session: PairedSession, percent: Int): Result<Unit> =
        postJson(session, "/api/system/volume", JSONObject().put("percent", percent.coerceIn(0, 100)))

    fun setBrightness(session: PairedSession, percent: Int): Result<Unit> =
        postJson(session, "/api/system/brightness", JSONObject().put("percent", percent.coerceIn(5, 100)))

    fun setNightLight(session: PairedSession, enabled: Boolean): Result<Unit> =
        postJson(session, "/api/system/night-light", JSONObject().put("enabled", enabled))

    fun mediaAction(session: PairedSession, action: String): Result<Unit> =
        postJson(session, "/api/media", JSONObject().put("action", action))

    fun mediaSeek(session: PairedSession, positionSecs: Double): Result<Unit> =
        postJson(session, "/api/media/seek", JSONObject().put("position_secs", positionSecs.coerceAtLeast(0.0)))

    fun powerAction(session: PairedSession, action: String): Result<Unit> =
        postJson(session, "/api/system/power", JSONObject().put("action", action))

    fun ringPc(session: PairedSession): Result<Unit> =
        postJson(session, "/api/ring", JSONObject())

    fun openUrlOnPc(session: PairedSession, url: String): Result<Unit> =
        postJson(session, "/api/open-url", JSONObject().put("url", url.trim()))

    fun runMacro(session: PairedSession, id: String): Result<Unit> =
        postJson(session, "/api/macros/run", JSONObject().put("id", id))

    fun sendClipboard(session: PairedSession, text: String): Result<Unit> =
        postJson(session, "/api/clipboard", JSONObject().put("text", text))

    fun sendKeyboardText(session: PairedSession, text: String): Result<Unit> =
        postJson(session, "/api/keyboard/text", JSONObject().put("text", text))

    fun sendKeyboardKey(session: PairedSession, key: String): Result<Unit> =
        postJson(session, "/api/keyboard/key", JSONObject().put("key", key))

    fun pushPhoneTelemetry(context: Context, session: PairedSession): Result<Unit> {
        val intent = context.registerReceiver(null, IntentFilter(Intent.ACTION_BATTERY_CHANGED))
        val level = intent?.getIntExtra(BatteryManager.EXTRA_LEVEL, -1) ?: -1
        val scale = intent?.getIntExtra(BatteryManager.EXTRA_SCALE, 100) ?: 100
        val status = intent?.getIntExtra(BatteryManager.EXTRA_STATUS, -1) ?: -1
        val pct = if (level >= 0 && scale > 0) ((level * 100) / scale).coerceIn(0, 100) else null
        val charging = status == BatteryManager.BATTERY_STATUS_CHARGING || status == BatteryManager.BATTERY_STATUS_FULL

        val payload = JSONObject()
            .put("battery_percent", pct ?: JSONObject.NULL)
            .put("charging", charging)
            .put("wifi_ssid", "Wi-Fi")
        return postJson(session, "/api/phone/telemetry", payload)
    }

    fun uploadUri(context: Context, session: PairedSession, uri: Uri): Result<String> = runCatching {
        val cr = context.contentResolver
        var fileName = "archivo_${System.currentTimeMillis()}.bin"
        cr.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c ->
            if (c.moveToFirst()) {
                val raw = c.getString(0)
                if (!raw.isNullOrBlank()) fileName = raw
            }
        }
        val bytes = cr.openInputStream(uri)?.use { it.readBytes() }
            ?: throw IOException("No se pudo leer el archivo")
        val mime = cr.getType(uri) ?: "application/octet-stream"

        val multi = MultipartBody.Builder()
            .setType(MultipartBody.FORM)
            .addFormDataPart("file", fileName, bytes.toRequestBody(mime.toMediaType()))
            .build()

        val req = authReq(session, "/api/files/upload").post(multi).build()
        client.newCall(req).execute().use { resp ->
            val txt = resp.body?.string().orEmpty()
            if (!resp.isSuccessful) throw IOException("Error ${resp.code}: $txt")
            JSONObject(txt).optString("saved_as", fileName)
        }
    }

    /** WebSocket persistente de control (/api/ws): recibe eventos en vivo y envía trackpad binario sin saturar UDP */
    fun openControlSocket(
        session: PairedSession,
        onStateChange: (Boolean) -> Unit,
        onEventJson: (JSONObject) -> Unit,
    ): WebSocket {
        val url = "ws://${session.host}:${session.port}/api/ws?token=${Uri.encode(session.token)}"
        val req = Request.Builder().url(url).build()
        return wsClient.newWebSocket(
            req,
            object : WebSocketListener() {
                override fun onOpen(webSocket: WebSocket, response: Response) {
                    onStateChange(true)
                }

                override fun onMessage(webSocket: WebSocket, text: String) {
                    runCatching { JSONObject(text) }.onSuccess(onEventJson)
                }

                override fun onClosed(webSocket: WebSocket, code: Int, reason: String) {
                    onStateChange(false)
                }

                override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) {
                    onStateChange(false)
                }
            },
        )
    }

    private val screenWsClient = OkHttpClient.Builder()
        .connectTimeout(7, TimeUnit.SECONDS)
        .readTimeout(0, TimeUnit.MILLISECONDS)
        .build()

    /**
     * WebSocket de pantalla del PC en vivo (/api/screen/ws) sin bloqueo del hilo lector:
     * guarda solo el último JPEG y decodifica en un hilo aparte (descarta atrasados -> cero desconexiones).
     */
    fun openScreenSocket(
        session: PairedSession,
        quality: String = "fast",
        onFrame: (Bitmap) -> Unit,
        onError: (String) -> Unit,
    ): () -> Unit {
        val url = "ws://${session.host}:${session.port}/api/screen/ws?token=${Uri.encode(session.token)}&quality=${Uri.encode(quality)}"
        val req = Request.Builder().url(url).build()
        val latestBytes = AtomicReference<ByteArray?>(null)
        val running = java.util.concurrent.atomic.AtomicBoolean(true)
        val signal = Object()

        val decoderThread = Thread({
            val opts = BitmapFactory.Options().apply {
                inPreferredConfig = Bitmap.Config.RGB_565
            }
            while (running.get()) {
                val data = latestBytes.getAndSet(null)
                if (data == null) {
                    synchronized(signal) {
                        if (running.get() && latestBytes.get() == null) {
                            runCatching { signal.wait(250L) }
                        }
                    }
                    continue
                }
                val bmp = runCatching { BitmapFactory.decodeByteArray(data, 0, data.size, opts) }.getOrNull()
                if (bmp != null && running.get()) {
                    onFrame(bmp)
                }
            }
        }, "maca-screen-decoder").apply {
            isDaemon = true
            start()
        }

        val ws = screenWsClient.newWebSocket(
            req,
            object : WebSocketListener() {
                override fun onMessage(webSocket: WebSocket, bytes: ByteString) {
                    latestBytes.set(bytes.toByteArray())
                    synchronized(signal) { signal.notify() }
                }

                override fun onClosed(webSocket: WebSocket, code: Int, reason: String) {
                    if (running.get()) onError("Transmisión pausada")
                }

                override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) {
                    if (running.get()) onError(t.message ?: "Reconectando pantalla...")
                }
            },
        )

        return {
            running.set(false)
            latestBytes.set(null)
            synchronized(signal) { signal.notifyAll() }
            runCatching { ws.close(1000, "close") }
            runCatching { decoderThread.interrupt() }
        }
    }

    fun openSpectrumSocket(
        session: PairedSession,
        onBands: (ByteArray) -> Unit,
    ): WebSocket {
        val url = "ws://${session.host}:${session.port}/api/audio/spectrum/ws?token=${Uri.encode(session.token)}"
        val req = Request.Builder().url(url).build()
        var lastEmit = 0L
        return wsClient.newWebSocket(
            req,
            object : WebSocketListener() {
                override fun onMessage(webSocket: WebSocket, bytes: ByteString) {
                    val now = System.currentTimeMillis()
                    if (now - lastEmit < 42L) return // ~24 FPS suaves sin recargar Compose
                    lastEmit = now
                    if (bytes.size >= 16) onBands(bytes.toByteArray())
                }

                override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) {
                    onBands(ByteArray(24))
                }
            },
        )
    }

    fun startMdnsDiscovery(
        context: Context,
        onFound: (DiscoveredHost) -> Unit,
    ): (() -> Unit) {
        val nsd = context.getSystemService(Context.NSD_SERVICE) as? NsdManager ?: return {}
        val listener = object : NsdManager.DiscoveryListener {
            override fun onDiscoveryStarted(regType: String) {}
            override fun onServiceFound(serviceInfo: NsdServiceInfo) {
                if (!serviceInfo.serviceType.contains("maca-connect")) return
                @Suppress("DEPRECATION")
                nsd.resolveService(
                    serviceInfo,
                    object : NsdManager.ResolveListener {
                        override fun onResolveFailed(info: NsdServiceInfo, errorCode: Int) {}
                        override fun onServiceResolved(info: NsdServiceInfo) {
                            @Suppress("DEPRECATION")
                            val ip = info.host?.hostAddress ?: return
                            if (ip.contains(":")) return
                            onFound(DiscoveredHost(info.serviceName, ip, info.port))
                        }
                    },
                )
            }

            override fun onServiceLost(serviceInfo: NsdServiceInfo) {}
            override fun onDiscoveryStopped(serviceType: String) {}
            override fun onStartDiscoveryFailed(serviceType: String, errorCode: Int) {}
            override fun onStopDiscoveryFailed(serviceType: String, errorCode: Int) {}
        }
        runCatching {
            nsd.discoverServices("_maca-connect._tcp.", NsdManager.PROTOCOL_DNS_SD, listener)
        }
        return { runCatching { nsd.stopServiceDiscovery(listener) } }
    }

    private fun authReq(session: PairedSession, path: String): Request.Builder =
        Request.Builder()
            .url("${session.baseUrl}$path")
            .header("Authorization", "Bearer ${session.token}")

    private fun postJson(session: PairedSession, path: String, json: JSONObject): Result<Unit> = runCatching {
        val req = authReq(session, path)
            .post(json.toString().toRequestBody(jsonType))
            .build()
        client.newCall(req).execute().use { resp ->
            if (!resp.isSuccessful) throw IOException("HTTP ${resp.code}")
        }
    }
}

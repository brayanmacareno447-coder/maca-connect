package org.macaos.connect.widget

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.os.Handler
import android.os.Looper
import android.widget.RemoteViews
import android.widget.Toast
import org.macaos.connect.MainActivity
import org.macaos.connect.R
import org.macaos.connect.data.ConnectPrefs
import org.macaos.connect.data.MacaApiClient

class MacaDeckWidgetProvider : AppWidgetProvider() {

    override fun onUpdate(context: Context, appWidgetManager: AppWidgetManager, appWidgetIds: IntArray) {
        val session = ConnectPrefs.load(context)
        for (id in appWidgetIds) {
            appWidgetManager.updateAppWidget(
                id,
                buildViews(
                    context,
                    session?.hostName ?: "MACA OS",
                    if (session != null) "Conectado · ${session.host}" else "Toca para enlazar",
                    if (session != null) "WIFI" else "OFF",
                ),
            )
        }
        if (session == null) return
        val pending = goAsync()
        Thread {
            try {
                val media = MacaApiClient.fetchMedia(session).getOrNull()
                if (media != null) {
                    val sub = if (media.title == "Sin reproducción") "Sin música activa" else media.title
                    val badge = if (media.muted) "MUTE" else "${media.volumePercent}%"
                    for (id in appWidgetIds) {
                        appWidgetManager.updateAppWidget(id, buildViews(context, session.hostName, sub, badge))
                    }
                }
            } finally {
                pending.finish()
            }
        }.start()
    }

    override fun onReceive(context: Context, intent: Intent) {
        super.onReceive(context, intent)
        if (intent.action != ACTION_WIDGET_CMD) return
        val cmd = intent.getStringExtra(EXTRA_CMD) ?: return
        val session = ConnectPrefs.load(context)
        if (session == null) {
            Toast.makeText(context, "Abre Maca Connect y enlaza tu PC primero", Toast.LENGTH_SHORT).show()
            return
        }

        val pending = goAsync()
        Thread {
            try {
                val res = when (cmd) {
                    "previous" -> MacaApiClient.mediaAction(session, "previous")
                    "play-pause" -> MacaApiClient.mediaAction(session, "play-pause")
                    "next" -> MacaApiClient.mediaAction(session, "next")
                    "vol-down" -> MacaApiClient.mediaAction(session, "vol-down")
                    "vol-up" -> MacaApiClient.mediaAction(session, "vol-up")
                    "lock" -> MacaApiClient.powerAction(session, "lock")
                    else -> Result.failure(IllegalArgumentException(cmd))
                }
                val media = MacaApiClient.fetchMedia(session).getOrNull()
                val mgr = AppWidgetManager.getInstance(context)
                val ids = mgr.getAppWidgetIds(ComponentName(context, MacaDeckWidgetProvider::class.java))
                val sub = when {
                    cmd == "lock" && res.isSuccess -> "PC bloqueada"
                    media != null -> media.title
                    else -> "Enviado a ${session.hostName}"
                }
                val badge = media?.let { if (it.muted) "MUTE" else "${it.volumePercent}%" } ?: "WIFI"
                for (id in ids) {
                    mgr.updateAppWidget(id, buildViews(context, session.hostName, sub, badge))
                }
                if (res.isFailure) {
                    Handler(Looper.getMainLooper()).post {
                        Toast.makeText(context, "Sin respuesta de ${session.hostName}", Toast.LENGTH_SHORT).show()
                    }
                }
            } finally {
                pending.finish()
            }
        }.start()
    }

    private fun buildViews(context: Context, hostName: String, subtitle: String, badge: String): RemoteViews {
        val views = RemoteViews(context.packageName, R.layout.widget_optical_deck)
        views.setTextViewText(R.id.widget_title, "MACA CONNECT · ${hostName.uppercase()}")
        views.setTextViewText(R.id.widget_sub, subtitle)
        views.setTextViewText(R.id.widget_badge, badge)

        val openIntent = Intent(context, MainActivity::class.java)
        val openPi = PendingIntent.getActivity(
            context,
            0,
            openIntent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        views.setOnClickPendingIntent(R.id.widget_root, openPi)

        bindAction(context, views, R.id.btn_prev, "previous", 11)
        bindAction(context, views, R.id.btn_play, "play-pause", 12)
        bindAction(context, views, R.id.btn_next, "next", 13)
        bindAction(context, views, R.id.btn_vol_down, "vol-down", 14)
        bindAction(context, views, R.id.btn_vol_up, "vol-up", 15)
        bindAction(context, views, R.id.btn_lock, "lock", 16)
        return views
    }

    private fun bindAction(context: Context, views: RemoteViews, viewId: Int, cmd: String, reqCode: Int) {
        val intent = Intent(context, MacaDeckWidgetProvider::class.java).apply {
            action = ACTION_WIDGET_CMD
            putExtra(EXTRA_CMD, cmd)
        }
        val pi = PendingIntent.getBroadcast(
            context,
            reqCode,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        views.setOnClickPendingIntent(viewId, pi)
    }

    companion object {
        const val ACTION_WIDGET_CMD = "org.macaos.connect.WIDGET_ACTION"
        const val EXTRA_CMD = "extra_cmd"
    }
}

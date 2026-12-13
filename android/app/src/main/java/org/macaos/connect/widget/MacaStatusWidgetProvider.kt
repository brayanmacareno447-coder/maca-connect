package org.macaos.connect.widget

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.widget.RemoteViews
import org.macaos.connect.MainActivity
import org.macaos.connect.R
import org.macaos.connect.data.ConnectPrefs
import org.macaos.connect.data.MacaApiClient

class MacaStatusWidgetProvider : AppWidgetProvider() {

    override fun onUpdate(context: Context, appWidgetManager: AppWidgetManager, appWidgetIds: IntArray) {
        refreshAll(context, appWidgetManager, appWidgetIds)
    }

    override fun onReceive(context: Context, intent: Intent) {
        super.onReceive(context, intent)
        if (intent.action == ACTION_REFRESH) {
            val mgr = AppWidgetManager.getInstance(context)
            val ids = mgr.getAppWidgetIds(ComponentName(context, MacaStatusWidgetProvider::class.java))
            if (ids.isNotEmpty()) refreshAll(context, mgr, ids)
        }
    }

    private fun refreshAll(context: Context, mgr: AppWidgetManager, ids: IntArray) {
        val session = ConnectPrefs.load(context)
        if (session == null) {
            for (id in ids) {
                mgr.updateAppWidget(id, buildViews(context, "MACA OS", "--%", "Sin PC enlazada", "Toca para enlazar"))
            }
            return
        }
        val pending = goAsync()
        Thread {
            try {
                val stats = MacaApiClient.fetchStats(session).getOrNull()
                if (stats != null) {
                    val cpu = "${stats.cpuPercent.toInt()}%"
                    val ram = String.format("RAM %.1f / %.0f GB", stats.ramUsedGb, stats.ramTotalGb)
                    val temp = stats.tempC?.let { "${it.toInt()}°C · " } ?: ""
                    val hint = "${temp}VOL ${stats.volumePercent}%"
                    for (id in ids) {
                        mgr.updateAppWidget(id, buildViews(context, session.hostName.uppercase(), cpu, ram, hint))
                    }
                }
            } finally {
                pending.finish()
            }
        }.start()
    }

    private fun buildViews(context: Context, host: String, cpu: String, ram: String, hint: String): RemoteViews {
        val views = RemoteViews(context.packageName, R.layout.widget_optical_status)
        views.setTextViewText(R.id.status_host, host)
        views.setTextViewText(R.id.status_cpu, cpu)
        views.setTextViewText(R.id.status_ram, ram)
        views.setTextViewText(R.id.status_hint, hint)

        val openPi = PendingIntent.getActivity(
            context,
            21,
            Intent(context, MainActivity::class.java),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        views.setOnClickPendingIntent(R.id.status_widget_root, openPi)

        val refIntent = Intent(context, MacaStatusWidgetProvider::class.java).apply { action = ACTION_REFRESH }
        val refPi = PendingIntent.getBroadcast(
            context,
            22,
            refIntent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        views.setOnClickPendingIntent(R.id.btn_status_refresh, refPi)
        return views
    }

    companion object {
        const val ACTION_REFRESH = "org.macaos.connect.STATUS_REFRESH"
    }
}

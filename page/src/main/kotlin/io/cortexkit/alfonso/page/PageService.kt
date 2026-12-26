package io.cortexkit.alfonso.page

import android.app.Service
import android.content.Intent
import android.os.IBinder

/**
 * The process that shows a page holds on to this as long as the page is open. Android then treats the app's process as
 * needed by what the person sees. Otherwise it would put it to sleep, and files that are still coming would never arrive.
 */
class PageService : Service() {
    private val host by lazy { Pages.Host(this) }

    override fun onBind(intent: Intent): IBinder = host
}

package io.cortexkit.alfonso.page

import android.app.Application
import android.content.Context
import android.os.Build
import android.system.Os
import android.webkit.WebView
import java.io.File

/** The processes that show a page: one for pages with network, and one that Android keeps away from it. */
object PageProcess {
    private const val WITH_NETWORK = "page"
    private const val WITHOUT_NETWORK = "page_alone"
    private val NAMES = listOf(WITH_NETWORK, WITHOUT_NETWORK)
    private val own get() = NAMES.find { Application.getProcessName().endsWith(":$it") }
    private var prepared = false

    /**
     * True in the process of a page. The app's `Application` runs there, too, and must then start nothing of ours: a
     * page that breaks out finds only what is in this process.
     */
    fun isThisOne(): Boolean = own != null

    /**
     * Once in each process, before the first web view, and not on the main thread. The web view then writes below a
     * folder of its own, and what an earlier page has left there is gone.
     */
    @Synchronized
    internal fun prepare(context: Context) {
        if (prepared) return
        prepared = true
        val own = own!!
        deleteWhatIsLeft(context, listOf(own))
        // Android 10 can't deny a single process the network. There, this keeps the names that a page asks for from going out as DNS questions:
        // the system library then looks only into this process. PageBrowser refuses all else.
        if (own == WITHOUT_NETWORK && Build.VERSION.SDK_INT < Build.VERSION_CODES.R) Os.setenv("ANDROID_DNS_MODE", "local", true)
        WebView.setDataDirectorySuffix(own)
    }

    /** Never while a page is open, unless [names] leaves out its process. */
    internal fun deleteWhatIsLeft(context: Context, names: List<String> = NAMES) {
        folders(context, names).forEach(File::deleteRecursively)
        // Newer web views keep a file of this name beside the app's own settings. By its name it's about the addresses that were visited.
        context.deleteSharedPreferences("AwOriginVisitLoggerPrefs")
    }

    /**
     * Everything that the web view writes to in this process. The names are Android's: "app_webview_page", and
     * "WebView_page" or "webview_page" in the cache. Newer web views also keep "Crash Reports" there, outside of their
     * own folder. No other part of the app uses a web view, so all of it comes from pages.
     */
    private fun folders(context: Context, names: List<String>): List<File> = listOf(context.dataDir, context.cacheDir)
        .flatMap { it.listFiles().orEmpty().toList() }
        .filter { file -> names.any { file.name.endsWith("webview_$it", ignoreCase = true) } || file.name == "Crash Reports" }
}

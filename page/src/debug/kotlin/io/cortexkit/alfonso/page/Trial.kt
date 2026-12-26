package io.cortexkit.alfonso.page

import android.content.ContentProvider
import android.content.ContentValues
import android.content.Context
import android.net.Uri
import android.webkit.WebView
import java.io.File
import java.util.Properties
import org.json.JSONObject

/** Sets the watcher in the process of a page, and nothing else. It's only in the debug build. */
open class TrialStart : ContentProvider() {
    override fun onCreate(): Boolean {
        PageWatcher.current = TrialWatcher(context!!)
        return true
    }

    override fun getType(uri: Uri): String? = null
    override fun query(uri: Uri, projection: Array<out String>?, selection: String?, selectionArgs: Array<out String>?, sortOrder: String?) = null
    override fun insert(uri: Uri, values: ContentValues?) = null
    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?) = 0
    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<out String>?) = 0
}

/** The same for a page without network. */
class TrialStartWithoutNetwork : TrialStart()

/**
 * Writes down what a page does and what it says to its console. Whoever opens the page leaves the orders in a file,
 * because the two are different processes:
 *
 * - `log=yes` writes what happens to [log],
 * - `lift=yes` takes the web view for a new one that keeps pages apart, whatever it is. So an old one can be tried
 *   with scripts, too.
 */
internal class TrialWatcher(context: Context) : PageWatcher() {
    private val orders = Properties().apply { orders(context).takeIf(File::exists)?.reader()?.use(::load) }
    private val log = log(context).takeIf { orders.getProperty("log") == "yes" }
    private var view: WebView? = null

    override fun kind(real: WebViewKind): WebViewKind {
        saw("web view", real.toString())
        return if (orders.getProperty("lift") == "yes") WebViewKind(keptApart = true, version = Int.MAX_VALUE) else real
    }

    override fun rules(real: PageRules): PageRules {
        saw("rules", "scripts=${real.scripts} network=${real.network} fully=${real.runsFully} address=${real.address}")
        return real
    }

    override fun made(view: WebView) {
        this.view = view
        saw("renderer", view.webViewRenderProcess.toString())
    }

    @Synchronized
    override fun saw(what: String, detail: String) {
        log?.appendText(JSONObject().put("t", System.currentTimeMillis()).put("what", what).put("detail", detail).toString() + "\n")
        // No page can open this address itself. It breaks the page's half of the web view.
        if (what == "console" && detail == "TRIAL please crash") view?.run { post { loadUrl("chrome://crash") } }
    }

    companion object {
        fun orders(context: Context) = File(context.filesDir, "page-trial.orders")
        fun log(context: Context) = File(context.filesDir, "page-trial.log")
    }
}

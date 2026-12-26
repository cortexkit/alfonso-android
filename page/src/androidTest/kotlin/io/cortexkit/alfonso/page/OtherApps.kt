package io.cortexkit.alfonso.page

import android.annotation.SuppressLint
import android.app.Activity
import android.app.assist.AssistStructure
import android.content.Context
import android.net.Uri
import android.os.Bundle
import android.os.CancellationSignal
import android.os.Message
import android.os.SystemClock
import android.service.autofill.AutofillService
import android.service.autofill.Dataset
import android.service.autofill.FillCallback
import android.service.autofill.FillRequest
import android.service.autofill.FillResponse
import android.service.autofill.SaveCallback
import android.service.autofill.SaveRequest
import android.view.View
import android.view.autofill.AutofillId
import android.view.autofill.AutofillValue
import android.webkit.ConsoleMessage
import android.webkit.JsPromptResult
import android.webkit.JsResult
import android.webkit.WebChromeClient
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.RemoteViews
import org.json.JSONObject

/** The screen from which a person opens a page. */
class TestPage : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        page = this
    }

    override fun onStart() {
        super.onStart()
        Pages.appShows = true
    }

    override fun onStop() {
        Pages.appShows = false
        super.onStop()
    }

    override fun onDestroy() {
        super.onDestroy()
        if (page === this) page = null
    }

    companion object {
        @Volatile
        var page: TestPage? = null
    }
}

private fun Context.write(what: String, detail: String) =
    TrialWatcher.log(this).appendText(JSONObject().put("t", System.currentTimeMillis()).put("what", what).put("detail", detail).toString() + "\n")

/** Shows a page as careless apps do: everything allowed, nothing refused. */
@SuppressLint("SetJavaScriptEnabled")
class OpenPage : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val view = WebView(this)
        fun WebView.open() {
            settings.javaScriptEnabled = true
            settings.domStorageEnabled = true
            settings.javaScriptCanOpenWindowsAutomatically = true
            settings.setSupportMultipleWindows(true)
            settings.mediaPlaybackRequiresUserGesture = false
            settings.allowFileAccess = true
            settings.allowContentAccess = true
            webViewClient = object : WebViewClient() {
                override fun onPageStarted(view: WebView, url: String, favicon: android.graphics.Bitmap?) = write("started", url)
            }
            webChromeClient = object : WebChromeClient() {
                override fun onConsoleMessage(message: ConsoleMessage): Boolean {
                    write("console", message.message())
                    return true
                }

                // They show themselves otherwise and wait for a person.
                override fun onJsAlert(view: WebView, url: String, message: String, result: JsResult) = shown("alert", result)
                override fun onJsConfirm(view: WebView, url: String, message: String, result: JsResult) = shown("confirm", result)
                override fun onJsPrompt(view: WebView, url: String, message: String, default: String?, result: JsPromptResult) = shown("prompt", result)

                private fun shown(kind: String, result: JsResult): Boolean {
                    write("dialog", kind)
                    result.confirm()
                    return true
                }

                override fun onCreateWindow(view: WebView, isDialog: Boolean, isUserGesture: Boolean, resultMsg: Message): Boolean {
                    write("window", "opened")
                    (resultMsg.obj as WebView.WebViewTransport).webView = WebView(view.context).apply { open() }
                    resultMsg.sendToTarget()
                    return true
                }
            }
        }
        view.open()
        setContentView(view)
        write("web view", WebView.getCurrentWebViewPackage()?.versionName.toString())
        view.loadUrl(intent.dataString!!)
    }

    override fun onDestroy() {
        super.onDestroy()
        android.os.Process.killProcess(android.os.Process.myPid())
    }
}

/** Any other app. When it opens, the page has reached it. */
class CaughtPage : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        write("caught", intent.toUri(0))
        finish()
    }
}

/** An app for passwords. It writes down that it was asked, and has an answer for every field. */
class PasswordApp : AutofillService() {
    override fun onFillRequest(request: FillRequest, signal: CancellationSignal, callback: FillCallback) {
        val fields = mutableListOf<Pair<AutofillId, String>>()
        fun look(node: AssistStructure.ViewNode) {
            val id = node.autofillId
            if (id != null && node.autofillType == View.AUTOFILL_TYPE_TEXT) fields += id to (node.htmlInfo?.toString() ?: node.className.toString())
            repeat(node.childCount) { look(node.getChildAt(it)) }
        }
        val structure = request.fillContexts.last().structure
        repeat(structure.windowNodeCount) { look(structure.getWindowNodeAt(it).rootViewNode) }
        write("passwords asked", "${fields.size} fields in ${structure.activityComponent.shortClassName}")
        if (fields.isEmpty()) return callback.onSuccess(null)
        @Suppress("DEPRECATION")
        val set = Dataset.Builder(RemoteViews(packageName, android.R.layout.simple_list_item_1).apply { setTextViewText(android.R.id.text1, "Saved password") })
        fields.forEach { (id, _) -> set.setValue(id, AutofillValue.forText("saved-secret")) }
        callback.onSuccess(FillResponse.Builder().addDataset(set.build()).build())
    }

    override fun onSaveRequest(request: SaveRequest, callback: SaveCallback) = callback.onSuccess()
}

internal fun openTestPage() {
    shell("input keyevent KEYCODE_WAKEUP")
    shell("wm dismiss-keyguard")
    // After a test, the runner closes every screen a moment later, and that can hit the one that the next test has just opened.
    waitUntil("the test's own page is in front") {
        shell("am start -W -n ${context.packageName}/${TestPage::class.java.name}")
        val end = SystemClock.uptimeMillis() + 3_000
        while (!isInFront() && SystemClock.uptimeMillis() < end) SystemClock.sleep(50)
        isInFront()
    }
}

private fun isInFront() = TestPage.page?.let { it.hasWindowFocus() && !it.isFinishing } == true

internal fun openPageWithoutRules(address: String) {
    shell("am start -W -n ${context.packageName}/${OpenPage::class.java.name} -d ${Uri.parse(address)}")
}

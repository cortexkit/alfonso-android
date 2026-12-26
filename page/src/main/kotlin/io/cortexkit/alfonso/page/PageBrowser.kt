package io.cortexkit.alfonso.page

import android.annotation.SuppressLint
import android.content.Context
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.Color
import android.net.Uri
import android.net.http.SslError
import android.os.Build
import android.os.Message
import android.view.View
import android.view.textclassifier.TextClassifier
import android.webkit.ClientCertRequest
import android.webkit.ConsoleMessage
import android.webkit.CookieManager
import android.webkit.GeolocationPermissions
import android.webkit.HttpAuthHandler
import android.webkit.JsPromptResult
import android.webkit.JsResult
import android.webkit.PermissionRequest
import android.webkit.RenderProcessGoneDetail
import android.webkit.SafeBrowsingResponse
import android.webkit.SslErrorHandler
import android.webkit.ValueCallback
import android.webkit.WebChromeClient
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.webkit.WebViewRenderProcess
import android.webkit.WebViewRenderProcessClient
import androidx.annotation.OptIn
import androidx.webkit.ProxyConfig
import androidx.webkit.ProxyController
import androidx.webkit.ServiceWorkerClientCompat
import androidx.webkit.ServiceWorkerControllerCompat
import androidx.webkit.WebSettingsCompat
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature
import java.io.ByteArrayInputStream
import java.io.InputStream

/**
 * The web view of one page: every setting, and every refusal. It shows a page that may have been written by somebody
 * who means harm, so the page may draw itself, load from the web if its Fonso may, and reach nothing else.
 *
 * The page gets no way to call the app, and the app never runs a script in it. Where a rule also stands in the page's
 * headers (PageRules), both are meant: the engine enforces the headers, and this holds when an engine doesn't know one.
 *
 * Main thread, except where it says otherwise.
 */
internal class PageBrowser(
    private val context: Context,
    private val rules: PageRules,
    private val open: (Long) -> InputStream,
    private val events: Events,
) {
    interface Events {
        /** The person has tapped an address that leads out of the page. */
        fun wantsToLeave(target: PageTarget)
        fun answers(answers: Boolean)

        /** The page's half of the web view has ended. This web view shows nothing any more. */
        fun stopped()
    }

    val view = WebView(context)

    init {
        settings()
        view.webViewClient = Client()
        view.webChromeClient = Chrome()
        view.setWebViewRenderProcessClient(Answering())
        // With a listener that does nothing, a file to load down is thrown away.
        view.setDownloadListener { address, _, _, _, _ -> PageWatcher.saw("download refused") { address } }
        if (rules.scripts) takeAway()
        PageWatcher.current?.made(view)
    }

    /** Once. */
    fun load() = if (rules.network || Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) view.loadUrl(rules.address) else reachesNothing { view.loadUrl(rules.address) }

    /**
     * For a page without network on Android 10, which can't keep a process away from it. A line of a page can open connections ahead
     * (`<link rel="preconnect">`), and nothing asks the app about those. This way all of them end at a place on this phone where nobody listens. The web view knows this
     * since its version 72, and Android 10 came with a newer one. Without it only the page's headers and settings would hold it back.
     */
    private fun reachesNothing(then: () -> Unit) {
        if (!WebViewFeature.isFeatureSupported(WebViewFeature.PROXY_OVERRIDE)) return then()
        val nobody = ProxyConfig.Builder().addProxyRule("127.0.0.1:9").removeImplicitRules().build()
        ProxyController.getInstance().setProxyOverride(nobody, context.mainExecutor, then)
    }

    /** Ends the page's half when it doesn't answer. [Events.stopped] comes then. */
    fun stop() {
        view.webViewRenderProcess?.terminate()
    }

    /** The refusals stay in place until the very end, because a page can still ask for something while it closes. */
    fun destroy() {
        view.stopLoading()
        view.destroy()
    }

    @SuppressLint("SetJavaScriptEnabled")
    @Suppress("DEPRECATION") // Old web views still read what newer ones have dropped.
    private fun settings() = view.settings.run {
        javaScriptEnabled = rules.scripts
        // Without it "window.localStorage" is null, and a page that uses it stops at that line. What a page keeps there goes with its host.
        domStorageEnabled = rules.scripts
        databaseEnabled = false
        setGeolocationEnabled(false)
        saveFormData = false
        savePassword = false

        // Files of the phone, and of other apps.
        allowFileAccess = false
        allowContentAccess = false
        allowFileAccessFromFileURLs = false
        allowUniversalAccessFromFileURLs = false

        // The host of the page is answered by the app before this is asked, so it stops only the web.
        blockNetworkLoads = !rules.network
        mixedContentMode = WebSettings.MIXED_CONTENT_NEVER_ALLOW
        cacheMode = WebSettings.LOAD_NO_CACHE
        safeBrowsingEnabled = true

        javaScriptCanOpenWindowsAutomatically = false
        // A link that wants a new window then asks like any other link.
        setSupportMultipleWindows(false)
        mediaPlaybackRequiresUserGesture = true

        // A page for a desk is drawn at its own width and shrinks to that of the phone.
        useWideViewPort = true
        loadWithOverviewMode = true
        setSupportZoom(true)
        builtInZoomControls = true
        displayZoomControls = false
        // The phone's setting for larger text would move parts of the page over each other. Two fingers enlarge all of it.
        textZoom = 100
        // Marked text can be copied. The other entries would hand it to a search on the web or to another app, past the question about the address.
        disabledActionModeMenuItems =
            WebSettings.MENU_ITEM_SHARE or WebSettings.MENU_ITEM_WEB_SEARCH or WebSettings.MENU_ITEM_PROCESS_TEXT

        // The page keeps its own colors when the phone is dark.
        if (WebViewFeature.isFeatureSupported(WebViewFeature.ALGORITHMIC_DARKENING)) {
            WebSettingsCompat.setAlgorithmicDarkeningAllowed(this, false)
        } else if (WebViewFeature.isFeatureSupported(WebViewFeature.FORCE_DARK)) {
            WebSettingsCompat.setForceDark(this, WebSettingsCompat.FORCE_DARK_OFF)
        }
        sayNoName(this)
        // Would let an app of a company sign the page in by itself.
        if (WebViewFeature.isFeatureSupported(WebViewFeature.ENTERPRISE_AUTHENTICATION_APP_LINK_POLICY)) {
            WebSettingsCompat.setEnterpriseAuthenticationAppLinkPolicyEnabled(this, false)
        }
        // Would tell advertisers, through Android, which app has shown their pictures.
        if (WebViewFeature.isFeatureSupported(WebViewFeature.ATTRIBUTION_REGISTRATION_BEHAVIOR)) {
            WebSettingsCompat.setAttributionRegistrationBehavior(this, WebSettingsCompat.ATTRIBUTION_BEHAVIOR_DISABLED)
        }

        loadNothingAhead(this)

        view.run {
            // A page that sets no background expects white below its black text.
            setBackgroundColor(Color.WHITE)
            isForceDarkAllowed = false
            // Android offers saved passwords for a web view as for any other field.
            importantForAutofill = View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS
            isSaveEnabled = false
            // It would offer to open an address or to call a number in marked text, past the question about the address.
            setTextClassifier(TextClassifier.NO_OP)
            // While the page isn't on the screen, Android takes its memory before that of other apps.
            setRendererPriorityPolicy(WebView.RENDERER_PRIORITY_BOUND, true)
        }

        CookieManager.getInstance().run {
            setAcceptCookie(false)
            setAcceptThirdPartyCookies(view, false)
        }
        noServiceWorkers()
    }

    /**
     * Without this, each website reads the name of our app in a header (`X-Requested-With`). AndroidX keeps the name of
     * this feature for itself, so an update of the library can break this line. A web view that doesn't know it, sends the name.
     */
    @SuppressLint("RestrictedApi")
    private fun sayNoName(settings: WebSettings) {
        if (WebViewFeature.isFeatureSupported(WebViewFeature.REQUESTED_WITH_HEADER_ALLOW_LIST)) {
            WebSettingsCompat.setRequestedWithHeaderOriginAllowList(settings, emptySet())
        }
    }

    /** A page can ask the web view to load other pages ahead, and the web view does that without asking the app. */
    @OptIn(WebSettingsCompat.ExperimentalSpeculativeLoading::class)
    private fun loadNothingAhead(settings: WebSettings) {
        if (WebViewFeature.isFeatureSupported(WebViewFeature.SPECULATIVE_LOADING)) {
            WebSettingsCompat.setSpeculativeLoadingStatus(settings, WebSettingsCompat.SPECULATIVE_LOADING_DISABLED)
        }
    }

    /** The page's address isn't a secure one, so it can't have any. If an engine thinks otherwise, they get nothing. */
    private fun noServiceWorkers() {
        if (!WebViewFeature.isFeatureSupported(WebViewFeature.SERVICE_WORKER_BASIC_USAGE)) return
        val controller = ServiceWorkerControllerCompat.getInstance()
        if (WebViewFeature.isFeatureSupported(WebViewFeature.SERVICE_WORKER_BLOCK_NETWORK_LOADS)) {
            controller.serviceWorkerWebSettings.blockNetworkLoads = true
        }
        if (WebViewFeature.isFeatureSupported(WebViewFeature.SERVICE_WORKER_SHOULD_INTERCEPT_REQUEST)) {
            controller.setServiceWorkerClient(object : ServiceWorkerClientCompat() {
                override fun shouldInterceptRequest(request: WebResourceRequest) = nothing()
            })
        }
    }

    /**
     * Takes calls (WebRTC) away before the page's own scripts run, and 3D graphics, too, unless the page runs fully. A
     * call tells a page the phone's address at home and reaches every device there without encryption. The rule in the
     * headers that should stop calls doesn't: web view 149 still starts them.
     *
     * It's a fence and no wall: a page that means harm gets both back through a frame that it makes. Honest pages stay light.
     */
    private fun takeAway() {
        if (!WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)) return
        val script = if (rules.runsFully) WITHOUT_CALLS else WITHOUT_CALLS + WITHOUT_3D
        WebViewCompat.addDocumentStartJavaScript(view, script, setOf(rules.origin))
    }

    private inner class Client : WebViewClient() {
        /** On threads of the web view. */
        override fun shouldInterceptRequest(view: WebView, request: WebResourceRequest): WebResourceResponse? {
            val address = request.url.toString()
            val answer = rules.answer(request.method, address, wholePage = request.isForMainFrame)
            PageWatcher.saw("request") { "$answer main=${request.isForMainFrame} redirect=${request.isRedirect} ${request.method} $address" }
            return when (answer) {
                Answer.FromTheWeb -> null
                Answer.NotThere -> nothing()
                is Answer.OfThePage ->
                    WebResourceResponse(answer.mime, answer.encoding, 200, "OK", rules.headers, open(answer.number))
            }
        }

        /** Android asks this for everything but the first load. Links within the page (`#part`) never get here. */
        override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
            val leaving = rules.leave(request.url.toString(), tapped = request.hasGesture() && !request.isRedirect)
            PageWatcher.saw("leaving") { "$leaving main=${request.isForMainFrame} gesture=${request.hasGesture()} ${request.method} ${request.url}" }
            if (leaving is Leaving.Ask) events.wantsToLeave(leaving.target)
            return true
        }

        override fun onPageStarted(view: WebView, url: String, favicon: Bitmap?) = PageWatcher.saw("started") { url }
        override fun onPageFinished(view: WebView, url: String) = PageWatcher.saw("finished") { url }

        override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean {
            PageWatcher.saw("gone") { "crashed=${detail.didCrash()}" }
            events.stopped()
            // "False" would end this process, too, and with it the screen that says what happened.
            return true
        }

        @SuppressLint("WebViewClientOnReceivedSslError") // It never proceeds.
        override fun onReceivedSslError(view: WebView, handler: SslErrorHandler, error: SslError) {
            PageWatcher.saw("certificate refused") { error.url }
            handler.cancel()
        }

        override fun onReceivedHttpAuthRequest(view: WebView, handler: HttpAuthHandler, host: String, realm: String) {
            PageWatcher.saw("sign-in refused") { host }
            handler.cancel()
        }

        override fun onReceivedClientCertRequest(view: WebView, request: ClientCertRequest) {
            PageWatcher.saw("own certificate refused") { request.host }
            request.cancel()
        }

        /** Android's own page about a dangerous website has a way through. This one has none. */
        override fun onSafeBrowsingHit(view: WebView, request: WebResourceRequest, threatType: Int, callback: SafeBrowsingResponse) =
            callback.backToSafety(false)

        override fun onFormResubmission(view: WebView, dontResend: Message, resend: Message) = dontResend.sendToTarget()
    }

    /** What isn't here is refused by Android itself, for example a video over the whole screen, which could look like the phone's own lock. */
    private inner class Chrome : WebChromeClient() {
        override fun onPermissionRequest(request: PermissionRequest) {
            PageWatcher.saw("permission refused") { request.resources.joinToString() }
            request.deny()
        }

        override fun onGeolocationPermissionsShowPrompt(origin: String, callback: GeolocationPermissions.Callback) {
            PageWatcher.saw("place refused")
            callback.invoke(origin, false, false)
        }

        override fun onShowFileChooser(view: WebView, chosen: ValueCallback<Array<Uri>>, params: FileChooserParams): Boolean {
            PageWatcher.saw("files refused")
            chosen.onReceiveValue(null)
            return true
        }

        override fun onCreateWindow(view: WebView, isDialog: Boolean, isUserGesture: Boolean, resultMsg: Message): Boolean {
            PageWatcher.saw("window refused")
            return false
        }

        override fun onJsAlert(view: WebView, url: String, message: String, result: JsResult) = no("alert", result)
        override fun onJsConfirm(view: WebView, url: String, message: String, result: JsResult) = no("confirm", result)
        override fun onJsBeforeUnload(view: WebView, url: String, message: String, result: JsResult) = no("unload", result)
        override fun onJsPrompt(view: WebView, url: String, message: String, default: String?, result: JsPromptResult) = no("prompt", result)

        private fun no(kind: String, result: JsResult): Boolean {
            PageWatcher.saw("dialog refused") { kind }
            result.cancel()
            return true
        }

        /** Without this, what a page says to its console stands in the phone's log. */
        override fun onConsoleMessage(message: ConsoleMessage): Boolean {
            PageWatcher.saw("console") { message.message() }
            return true
        }
    }

    private inner class Answering : WebViewRenderProcessClient() {
        override fun onRenderProcessUnresponsive(view: WebView, renderer: WebViewRenderProcess?) {
            PageWatcher.saw("doesn't answer")
            events.answers(false)
        }

        override fun onRenderProcessResponsive(view: WebView, renderer: WebViewRenderProcess?) {
            PageWatcher.saw("answers again")
            events.answers(true)
        }
    }

    companion object {
        private val EMPTY_HEADERS = mapOf("Cache-Control" to "no-store")

        private fun nothing() =
            WebResourceResponse("text/plain", "utf-8", 404, "Not Found", EMPTY_HEADERS, ByteArrayInputStream(ByteArray(0)))

        /**
         * What the web view of this phone can do, or null when there is none. It loads the web view, which takes a
         * noticeable moment the first time.
         */
        fun kind(context: Context): WebViewKind? {
            val version = try {
                WebViewCompat.getCurrentWebViewPackage(context)?.versionName ?: return null
            } catch (_: PackageManager.NameNotFoundException) {
                return null
            }
            // The first question asks for the setting of the phone. When a web view is too old to know it, nobody can say, and that counts as a no.
            val keptApart = WebViewFeature.isFeatureSupported(WebViewFeature.MULTI_PROCESS) && WebViewCompat.isMultiProcessEnabled()
            val real = WebViewKind(keptApart, version.substringBefore('.').toIntOrNull() ?: 0)
            return PageWatcher.current?.kind(real) ?: real
        }

        private const val WITHOUT_CALLS =
            """["RTCPeerConnection", "webkitRTCPeerConnection", "RTCDataChannel", "RTCSessionDescription", "RTCIceCandidate"]
                .forEach(function (name) { try { delete window[name]; } catch (e) { } });
            """
        private const val WITHOUT_3D =
            """[window.HTMLCanvasElement, window.OffscreenCanvas].forEach(function (canvas) {
                if (!canvas) return;
                var real = canvas.prototype.getContext;
                canvas.prototype.getContext = function (kind) {
                    return /webgl|webgpu/i.test(kind) ? null : real.apply(this, arguments);
                };
            });
            """
    }
}

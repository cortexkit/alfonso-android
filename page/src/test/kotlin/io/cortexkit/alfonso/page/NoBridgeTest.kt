package io.cortexkit.alfonso.page

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** No way leads from a page into the app. The rules of a web view can't take such a way back, so none may ever be built. */
class NoBridgeTest {
    private val never = listOf(
        // A page calls these, or hears from them.
        "addJavascriptInterface", "WebMessage", "postVisualStateCallback", "JavaScriptReplyProxy",
        // The app would run its own words in a page, among scripts that could change what they mean.
        "evaluateJavascript", "\"javascript:",
        // Refusals that would turn into a yes.
        "handler.proceed", "request.grant", ".proceed()", "setWebContentsDebuggingEnabled", "CookieManager.getInstance().setCookie",
    )

    private fun sources(folder: String): List<File> = File("src/$folder").walk().filter { it.extension in listOf("kt", "java", "aidl") }.toList()

    private fun found(files: List<File>, words: List<String>) =
        files.flatMap { file -> file.readLines().flatMapIndexed { number, line -> words.filter { it in line }.map { "${file.name}:${number + 1} $it" } } }

    @Test
    fun theModuleHasNone() {
        val files = sources("main")
        assertTrue("found the sources", files.any { it.name == "PageBrowser.kt" })
        assertEquals(emptyList<String>(), found(files, never))
    }

    @Test
    fun onlyOnePlaceTouchesTheWebView() {
        val outside = sources("main").filter { it.name != "PageBrowser.kt" }
        assertEquals(emptyList<String>(), found(outside, listOf("WebSettings", "WebViewClient", "WebChromeClient", "WebView(")))
    }
}

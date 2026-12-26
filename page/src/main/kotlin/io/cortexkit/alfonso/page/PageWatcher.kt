package io.cortexkit.alfonso.page

import android.webkit.WebView

/**
 * For the trial of the page and for the tests: hears what a page does and may change what this phone is taken for.
 * Nothing in the finished app sets one. The class that does is only in the debug build.
 */
internal open class PageWatcher {
    open fun kind(real: WebViewKind): WebViewKind = real
    open fun rules(real: PageRules): PageRules = real
    open fun made(view: WebView) = Unit
    open fun saw(what: String, detail: String) = Unit

    companion object {
        @Volatile
        var current: PageWatcher? = null

        inline fun saw(what: String, detail: () -> String = { "" }) {
            current?.saw(what, detail())
        }
    }
}

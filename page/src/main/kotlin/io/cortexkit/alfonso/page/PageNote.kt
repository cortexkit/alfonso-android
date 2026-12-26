package io.cortexkit.alfonso.page

/** What stands below a page. */
internal sealed interface PageNote {
    /** The page doesn't answer, and the person can stop it. */
    data object NoAnswer : PageNote

    /** Scripts run, but without 3D graphics and WebAssembly. The person can turn them on. */
    data object Lighter : PageNote
    data object OldWebView : PageNote
    data object NotKeptApart : PageNote

    /** The app says it, about the page that is open: its file has gone from the computer. */
    data class Said(val sentence: String) : PageNote
    data class LeftOut(val sentence: String) : PageNote

    companion object {
        /** From the top to the bottom. */
        fun below(rules: PageRules, leftOut: String?, answers: Boolean, said: String? = null): List<PageNote> = listOfNotNull(
            NoAnswer.takeIf { !answers },
            said?.let(::Said),
            when {
                // Its Fonso has no network, so nobody expects scripts, and there's nothing that the person could turn on.
                !rules.network || rules.runsFully -> null
                rules.scripts -> Lighter
                // A web view that is too old often can't say whether it keeps pages apart. An update helps with both.
                rules.webView.tooOld -> OldWebView
                else -> NotKeptApart
            },
            leftOut?.let(::LeftOut),
        )
    }
}

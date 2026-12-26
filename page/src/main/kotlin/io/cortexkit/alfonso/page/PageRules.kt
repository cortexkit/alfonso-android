package io.cortexkit.alfonso.page

import java.security.SecureRandom

/** One file of a page. */
class PageFile(
    /** What the core calls it. No name of a file is ever sent back, only this. */
    val number: Long,
    /** Its name as the page's own links write it, without a slash at the start. */
    val path: String,
    val mime: String,
)

/** What this phone's web view can do for keeping a page apart. */
internal data class WebViewKind(
    /** The page's half runs in a process of the system that may do nothing. */
    val keptApart: Boolean,
    /** The first number of its version, or 0 when it can't be read. */
    val version: Int,
) {
    val tooOld get() = version < OLDEST_WITH_SCRIPTS

    companion object {
        /**
         * Two years old when Alfonso's first release came out. The mistakes that were found in older ones since then
         * are public, with the way to use them, and a page's script could do so.
         */
        const val OLDEST_WITH_SCRIPTS = 120
    }
}

/** What the page gets for one request. */
internal sealed interface Answer {
    data class OfThePage(val number: Long, val mime: String, val encoding: String?) : Answer

    /** The web view asks the web itself. */
    data object FromTheWeb : Answer

    /** Empty, and the same for everything that the page can't have, so that it learns nothing from the difference. */
    data object NotThere : Answer
}

/** What a request to leave the page leads to. The page itself never goes anywhere. */
internal sealed interface Leaving {
    data object Refused : Leaving
    data class Ask(val target: PageTarget) : Leaving
}

/** All that is decided about one page that is open. */
internal data class PageRules(
    val files: List<PageFile>,
    /** The number of the file that is the page itself. */
    val entry: Long,
    /** Whether the Fonso that made it may use the network, or nobody knows. */
    val network: Boolean,
    /** Whether the person wants 3D graphics, WebAssembly and workers for this page. */
    val fully: Boolean,
    val webView: WebViewKind,
    /** New for each opening, so no page can name another one, or find what an earlier one has left. */
    val host: String = newHost(),
) {
    private val byPath = files.associateBy(PageFile::path)

    /**
     * Without network a page has no scripts either. A script could keep what it reads and send it later, from a place
     * that has network. Without a process of its own, or in an old web view, a script could get at the app's data.
     */
    val scripts = network && webView.keptApart && !webView.tooOld

    val runsFully = fully && scripts

    /**
     * "http" on purpose. Browsers keep service workers, the clipboard, USB and more for pages that came encrypted.
     * Nothing of this travels: the app itself answers every request to this host.
     */
    val origin = "http://$host"

    val address = origin + PagePath.path(files.first { it.number == entry }.path)

    /**
     * [wholePage]: the web view wants to show it as a page, and not as a part of one. Only the page itself may be that.
     * Going elsewhere is refused before it gets here (see [leave]), but a web view also loads pages ahead that nobody
     * has opened yet, and doesn't ask about those.
     */
    fun answer(method: String, address: String, wholePage: Boolean = false): Answer {
        if (wholePage && address.takeWhile { it != '#' } != this.address) return Answer.NotThere
        if (address.startsWith("$origin/")) {
            if (method != "GET" && method != "HEAD") return Answer.NotThere
            val name = PagePath.name(address.removePrefix(origin).takeWhile { it != '?' && it != '#' })
            val file = byPath[name] ?: return Answer.NotThere
            val mime = readMime(file.mime)
            return Answer.OfThePage(file.number, if (file.number == entry && mime.first != XHTML) HTML else mime.first, mime.second)
        }
        val read = WebAddress.read(address)
        val allowed = network && read != null && read.scheme in ON_THE_WEB && isOnTheWeb(read.host)
        return if (allowed) Answer.FromTheWeb else Answer.NotThere
    }

    /** Every wish of the page, or of somebody in it, to show something else. [tapped]: a finger was on the page just before. */
    fun leave(address: String, tapped: Boolean): Leaving {
        val target = if (tapped) PageTarget.of(address) else null
        return if (target == null) Leaving.Refused else Leaving.Ask(target)
    }

    /**
     * Goes with every file of the page. The engine itself enforces the first one, also in frames that a script makes.
     *
     * The page is asked for only once and never kept: "no-store".
     */
    val headers: Map<String, String> = mapOf(
        "Content-Security-Policy" to contentPolicy(),
        "X-Content-Type-Options" to "nosniff",
        "X-DNS-Prefetch-Control" to "off",
        "Referrer-Policy" to "no-referrer",
        "Cache-Control" to "no-store",
    )

    private fun contentPolicy(): String {
        val web = if (network) " https:" else ""
        val sockets = if (network) " https: wss:" else ""
        val script = when {
            !scripts -> "'none'"
            // Without the two words with "eval", a page has neither WebAssembly nor code that it writes itself.
            runsFully -> "'self'$web 'unsafe-inline' 'unsafe-eval' 'wasm-unsafe-eval'"
            else -> "'self'$web 'unsafe-inline'"
        }
        return listOf(
            "default-src 'self'$web data: blob:",
            "script-src $script",
            "style-src 'self'$web 'unsafe-inline'",
            "connect-src 'self'$sockets",
            "worker-src ${if (runsFully) "'self' blob:" else "'none'"}",
            "frame-src 'none'",
            "object-src 'none'",
            "form-action 'none'",
            "base-uri 'none'",
            "webrtc 'block'",
        ).joinToString("; ")
    }

    companion object {
        private const val HTML = "text/html"
        private const val XHTML = "application/xhtml+xml"
        private val ON_THE_WEB = setOf("https", "wss")
        private val MIME = Regex("[A-Za-z0-9!#$&^_.+-]+/[A-Za-z0-9!#$&^_.+-]+")
        private val ENCODING = Regex(""";\s*charset\s*=\s*"?([A-Za-z0-9_.:+-]+)"?""", RegexOption.IGNORE_CASE)

        /** The kind of a file and its encoding, if it names one. Only plain words, because they become a header. */
        private fun readMime(mime: String): Pair<String, String?> {
            val type = mime.substringBefore(';').trim()
            if (!MIME.matches(type)) return "application/octet-stream" to null
            return type.lowercase() to ENCODING.find(mime)?.groupValues?.get(1)
        }

        /** 128 bits by chance. ".invalid" is an ending that never exists on any network (RFC 2606). */
        fun newHost(): String = ByteArray(16).also(SecureRandom()::nextBytes).joinToString("") { "%02x".format(it) } + ".invalid"
    }
}

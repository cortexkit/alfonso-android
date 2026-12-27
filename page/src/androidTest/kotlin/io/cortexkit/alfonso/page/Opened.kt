package io.cortexkit.alfonso.page

import java.io.File
import java.util.concurrent.CopyOnWriteArrayList

/** One page that a test opens, from the app's side, with all that the app hears of it. */
internal class Opened(
    private val name: String,
    network: Boolean = true,
    fully: Boolean = false,
    lift: Boolean = true,
    words: Map<String, String> = emptyMap(),
    leftOut: String? = null,
    state: PageState? = null,
    val pages: SamplePages = SamplePages(context),
) : PageEvents {
    val wishes = CopyOnWriteArrayList<PageWish>()

    @Volatile
    var closed = false
    val opening: PageOpening

    init {
        openTestPage()
        TrialWatcher.log(context).delete()
        TrialWatcher.orders(context).writeText("log=yes\nlift=${if (lift) "yes" else "no"}\n")
        opening = onMain {
            Pages.files = pages
            Pages.open(TestPage.page!!, "$name.html", "home-pc · ${pages.list(name).size} files", "home-pc", isFromRight = false, this)
        }
        onMain { if (state == null) pages.ready(opening, name, network, fully, words, leftOut) else opening.show(state) }
    }

    /** The address of the page's host, once it's known. */
    fun host(): String = seen().first { it.what == "rules" }.detail.substringAfter("http://").substringBefore("/")

    fun waitForLoad() = waitUntil("the page is drawn") { seen().any { it.what == "finished" } }
    fun waitForEnd(seconds: Int = 60) = waitUntil("the page has said everything", seconds) { said().any { it.way == "page" && it.result == "over" } }

    fun close() {
        onMain(opening::close)
        waitUntil("the page's process has ended") { processes().none { it in PAGES } }
    }

    override fun wish(wish: PageWish) {
        wishes += wish
    }

    override fun closed() {
        closed = true
    }
}

/** Every file of this app. The page's process may be emptying its folders at the same moment, and Kotlin's own walk fails when a folder goes. */
private fun files(folder: File = context.dataDir): Sequence<File> =
    folder.listFiles().orEmpty().asSequence().flatMap { if (it.isDirectory) files(it) else sequenceOf(it) }

/** Every file in a folder of this app that belongs to the web view of a page. */
internal fun leftByPages(): List<String> =
    files().filter { PAGES.any { page -> it.path.contains("webview_$page/", ignoreCase = true) } || "Crash Reports/" in it.path || "OriginVisit" in it.path }
        .map { it.relativeTo(context.dataDir).path }.toList()

internal fun allFiles(): Map<String, Long> = files().associate { it.relativeTo(context.dataDir).path to it.length() }

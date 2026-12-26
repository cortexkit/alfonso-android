package io.cortexkit.alfonso

import android.os.ParcelFileDescriptor
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.DocumentPage
import io.cortexkit.alfonso.bridge.documents.WebPage
import io.cortexkit.alfonso.page.PageFile
import io.cortexkit.alfonso.page.PageFiles
import io.cortexkit.alfonso.page.PageOpening
import io.cortexkit.alfonso.page.PageState
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.ThreadPoolExecutor
import java.util.concurrent.TimeUnit

/**
 * Brings together the process that shows a page of the web and the core that has its files. The one knows a page by the number of its
 * opening, and the other by the document. There is one in the app.
 */
class WebPages(private val core: Core) : PageFiles {
    private class Shown(val page: DocumentPage, val web: WebPage) {
        /** The numbers of an earlier core mean nothing for this one, so they are the same page only with the same core. */
        fun isSameAs(other: Shown) = page.core == other.page.core && page.number == other.page.number && web.entry == other.web.entry
    }

    private val shown = ConcurrentHashMap<Long, Shown>()

    // A web view asks for so many files at once, and each one is waited for on a thread of its own.
    private val threads = ThreadPoolExecutor(FILES_AT_ONCE, FILES_AT_ONCE, 10, TimeUnit.SECONDS, LinkedBlockingQueue()) { Thread(it, "page-file") }
        .apply { allowCoreThreadTimeOut(true) }

    /**
     * This opening shows this page now. To be said with everything new of the document: only another page makes the screen begin anew.
     * Main thread.
     *
     * @param web the page, from [WebState.There][io.cortexkit.alfonso.bridge.documents.WebState.There] of [page].
     * @param leftOut the finished sentence about files that are missing, or null.
     * @param detail the line below its name: from where it comes and how large it is.
     */
    fun show(opening: PageOpening, page: DocumentPage, web: WebPage, leftOut: String?, detail: String? = null) {
        val now = Shown(page, web)
        if (shown.put(opening.number, now)?.isSameAs(now) == true) return
        val files = web.files.map { PageFile(it.number, it.path, it.mime) }
        opening.show(PageState.Ready(files, web.entry, web.network, web.runsFully, leftOut, detail))
    }

    override fun file(opening: Long, number: Long, answer: (ParcelFileDescriptor?) -> Unit) = threads.execute {
        // It can have been closed while this waited for a thread.
        val page = shown[opening]?.page
        answer(page?.let { core.pageFile(it, number) { file -> ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY) } })
    }

    override fun closed(opening: Long) {
        shown.remove(opening)
    }

    private companion object {
        const val FILES_AT_ONCE = 6
    }
}

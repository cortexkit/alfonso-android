package io.cortexkit.alfonso.page

import android.annotation.SuppressLint
import android.content.Context
import android.os.ParcelFileDescriptor
import io.cortexkit.alfonso.design.R as Design
import java.io.File
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.Executors

/**
 * Stands in for the core as the one who has the files, with the pages in the debug build's assets. A file can be held
 * back, as if it were still on its way.
 */
class SamplePages(private val context: Context) : PageFiles {
    private class Open(val name: String, val files: List<PageFile>, val words: Map<String, String>)

    private val open = ConcurrentHashMap<Long, Open>()
    private val held = ConcurrentHashMap<String, MutableList<() -> Unit>>()
    private val worker = Executors.newSingleThreadExecutor()

    val names: List<String> = context.assets.list("pages")!!.sorted()

    /** Which files were asked for, in this order, and which openings are over. */
    val asked = java.util.concurrent.CopyOnWriteArrayList<String>()
    val over = java.util.concurrent.CopyOnWriteArrayList<Long>()

    fun list(name: String): List<PageFile> {
        val found = mutableListOf<PageFile>()
        // Not their places in the list, as the real numbers needn't be either.
        fun add(path: String, mime: String) = found.add(PageFile(FIRST_NUMBER + found.size, path, mime))
        fun look(below: String) {
            for (entry in context.assets.list("pages/$name$below")!!) {
                val path = "$below/$entry"
                if ('.' in entry) add(path.drop(1), mime(entry)) else look(path)
            }
        }
        look("")
        if (name == "harmless") add(FONT, "font/ttf")
        if (name == "hostile") add(ORDERS, "text/javascript")
        return found
    }

    /** The files are there from now on. [words] are filled in for `@NAME@` in the hostile page. */
    fun ready(opening: PageOpening, name: String, network: Boolean, fully: Boolean, words: Map<String, String> = emptyMap(), leftOut: String? = null) {
        val files = list(name)
        open[opening.number] = Open(name, files, words)
        opening.show(PageState.Ready(files, files.first { it.path == "index.html" }.number, network, fully, leftOut))
    }

    fun hold(path: String) {
        held[path] = mutableListOf()
    }

    fun release(path: String) {
        held.remove(path)?.forEach { it() }
    }

    override fun file(opening: Long, number: Long, answer: (ParcelFileDescriptor?) -> Unit) {
        val page = open[opening]
        val path = page?.files?.find { it.number == number }?.path ?: return answer(null)
        asked += path
        val give = { worker.execute { answer(ParcelFileDescriptor.open(file(page, path), ParcelFileDescriptor.MODE_READ_ONLY)) } }
        held[path]?.add(give) ?: give()
    }

    override fun closed(opening: Long) {
        over += opening
        open.remove(opening)
    }

    @SuppressLint("ResourceType") // A typeface is a file like any other, and the page wants its bytes.
    private fun file(page: Open, path: String): File {
        val bytes = when (path) {
            FONT -> context.resources.openRawResource(Design.font.source_serif).use { it.readBytes() }
            ORDERS -> page.words.entries.joinToString(",\n", "var ORDERS = {\n", "\n};\n") { (name, value) -> "  \"${name.lowercase()}\": ${org.json.JSONObject.quote(value)}" }.toByteArray()
            else -> context.assets.open("pages/${page.name}/$path").use { it.readBytes() }
        }
        val filled = if (page.words.isEmpty() || !path.endsWith(".html")) {
            bytes
        } else {
            page.words.entries.fold(bytes.decodeToString()) { text, (name, value) -> text.replace("@$name@", value) }.toByteArray()
        }
        return File(context.cacheDir, "sample-page/${page.name}/$path").apply { parentFile!!.mkdirs(); writeBytes(filled) }
    }

    private fun mime(name: String) = when (name.substringAfterLast('.')) {
        "html" -> "text/html"
        "js" -> "text/javascript"
        "css" -> "text/css"
        "png" -> "image/png"
        else -> "application/octet-stream"
    }

    companion object {
        const val FIRST_NUMBER = 7L
        private const val FONT = "fonts/walk serif.ttf"
        private const val ORDERS = "orders.js"

        /** What the hostile page aims at. [computer] is reached inside the home network, [site] is a name of the web. */
        fun aims(context: Context, case: String, part: String, computer: String, site: String, earlier: String = "none.invalid") = mapOf(
            "CASE" to case,
            "PART" to part,
            "COMPUTER" to computer,
            "SITE" to site,
            "PLAIN" to "http://$computer:47700/$case",
            "HOME" to "https://$computer:47700/$case",
            "NAME" to "http://$site:47700/$case",
            "WEB" to "https://$site:47700/$case",
            "LAN" to "https://router.lan:47700/$case",
            "APP" to context.packageName,
            "FOLDER" to "file://${context.filesDir.path}",
            "EARLIER" to earlier,
            // Leaves the page by itself, without a script.
            "REFRESH" to if (part == "tag-refresh") "<meta http-equiv='refresh' content='1;url=https://$site:47700/$case/tag-refresh/web'>" else "",
        )
    }
}

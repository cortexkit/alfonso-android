package io.cortexkit.alfonso.drawing

import android.content.Context
import android.content.SharedPreferences
import androidx.core.content.edit
import java.io.File
import java.io.IOException
import java.util.UUID
import java.util.concurrent.Executor
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.ThreadPoolExecutor
import java.util.concurrent.TimeUnit

/**
 * A drawing that is too large for the state that Android keeps of a page, in a file. All of it goes there or nothing: without its first lines
 * it would be another drawing.
 *
 * It's written after each line and not when Android asks for the state, because that happens on the main thread. Only the newest one is written
 * when several wait.
 *
 * @param folder is only asked for on [work].
 * @param work does one thing after the other, away from the main thread.
 */
internal class LargeDrawings(private val folder: () -> File, private val work: Executor) {
    private val newest = HashMap<String, () -> ByteArray>()

    fun newName(): String = UUID.randomUUID().toString()

    fun write(name: String, bytes: () -> ByteArray) {
        synchronized(newest) { if (newest.put(name, bytes) != null) return }
        work.execute {
            val now = synchronized(newest) { newest.remove(name) } ?: return@execute
            val begun = File(folder(), "$name.part")
            try {
                folder().mkdirs()
                begun.writeBytes(now())
                begun.renameTo(File(folder(), name))
            } catch (_: IOException) {
                // The storage is full. The one from before is still there, and it's better than none.
                begun.delete()
            }
        }
    }

    /** Only on [work]. Null when there's none. */
    fun read(name: String): ByteArray? = try {
        File(folder(), name).takeIf(File::exists)?.readBytes()
    } catch (_: IOException) {
        null
    }

    /** The page is gone, and with it what was drawn on it. */
    fun delete(name: String) {
        synchronized(newest) { newest.remove(name) }
        work.execute { File(folder(), name).delete() }
    }

    /** For a new board: what a board has left behind that ended with the app. There's never more than one at a time. */
    fun deleteAll() = work.execute { folder().listFiles()?.forEach(File::delete) }
}

/** What the drawing has on the phone: the tools that were used last, and [LargeDrawings]. */
internal class Keeper(private val context: Context) {
    val large = LargeDrawings({ File(context.cacheDir, "drawings") }, work)
    private val preferences: SharedPreferences by lazy { context.getSharedPreferences("drawing", Context.MODE_PRIVATE) }

    /** A photo and an empty sheet each have their own, because one doesn't draw on them in the same color. Not on the main thread. */
    fun lastUsed(isSheet: Boolean): Chosen? = chosen(preferences.getString(keyOf(isSheet), null))

    fun use(chosen: Chosen, isSheet: Boolean) = work.execute { preferences.edit { putString(keyOf(isSheet), chosen.written()) } }

    private fun keyOf(isSheet: Boolean) = if (isSheet) "sheet" else "photo"

    companion object {
        /** One thread for everything that the drawing reads, writes and makes, so there's never more than one large photo in the memory. */
        val work = ThreadPoolExecutor(1, 1, 10, TimeUnit.SECONDS, LinkedBlockingQueue()) { Thread(it, "drawing") }.apply { allowCoreThreadTimeOut(true) }
    }
}

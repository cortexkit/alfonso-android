package io.cortexkit.alfonso.exchange

import android.content.Intent
import android.net.Uri
import java.io.File
import java.io.FileInputStream
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import java.util.concurrent.Executor

/** What has become of "Save". */
sealed interface Saved {
    /** Every byte is written. Only now may a page say so. */
    data object Done : Saved

    /** Nothing is saved, and what was begun is deleted, as far as the place allows it. */
    data class Not(val why: NotSaved) : Saved
}

enum class NotSaved {
    /** Certainly this, and not only perhaps. */
    StorageFull,

    /** The file to save isn't on the phone any more. The page has to load it again (`core.documentIsGone`). */
    FileGone,

    /** Anything else. */
    Failed,
}

/** A new file outside of the app that isn't finished yet. */
internal interface Begun {
    val out: OutputStream

    /**
     * Closes it. Returns when everything is really on the storage, nothing else is in it, and others can see it. Otherwise it throws.
     */
    fun finish()

    /** Takes it away again. */
    fun delete()
}

/** Something has failed, so what was begun goes. */
internal fun Begun.end() {
    try {
        out.close()
    } catch (_: Exception) {
        // It has failed already.
    }
    try {
        delete()
    } catch (_: Exception) {
        // Some places can't delete anything. The page says that nothing was saved.
    }
}

internal interface Places {
    /** @param type of a picture or a video. */
    fun inGallery(name: String, type: String): Begun

    /** @param address where Android's own dialog has just made an empty file, or an older one that the person replaces. */
    fun at(address: Address): Begun

    /** @param address of the file that the person has chosen in Android's own dialog. */
    fun open(address: Address): InputStream
    fun deleteEmpty(address: Address)
    fun isStorageFull(e: Throwable): Boolean
}

/**
 * "Save". A picture or a video goes into the phone's gallery at once, see [isForGallery]. For everything else the page opens the [dialog] of
 * Android and gives what comes back to [at].
 *
 * One file after the other is written, and never on the main thread. Every `then` comes on it.
 */
class Saving internal constructor(
    private val places: Places,
    private val writes: Writes,
    private val worker: Executor,
    private val main: Executor,
) {
    /** @param type of the core (`Offers.mime`), which has looked at the bytes. */
    fun isForGallery(type: String) = isShownInGalleries(type)

    /** The folder "Alfonso" among the phone's pictures or videos. Only for a type that [isForGallery]. */
    fun intoGallery(file: File, name: String, type: String, then: (Saved) -> Unit) =
        save(file, then, hasEnded = {}) { places.inGallery(safeName(name), type) }

    /**
     * Android's own page, on which the person chooses a place and a name. To be opened for a result. The page writes down in its saved
     * state which file it was for, because Android may end the app meanwhile.
     */
    fun dialog(name: String): Intent = dialogForSaving(name)

    /** The dialog has given this address, and an empty file is there. */
    fun at(address: Uri, file: File, then: (Saved) -> Unit) = at(address.address(), file, then)

    internal fun at(address: Address, file: File, then: (Saved) -> Unit) {
        // Another write to the same document hasn't ended. Its file is none of this one's business.
        if (!writes.begin(address)) return main.execute { then(Saved.Not(NotSaved.Failed)) }
        save(file, then, hasEnded = { writes.end(address) }) { places.at(address) }
    }

    /** The dialog has given this address, and nobody knows any more for which file. An empty one mustn't look as if it had been saved. */
    fun forget(address: Uri) = forget(address.address())

    internal fun forget(address: Address) = worker.execute {
        writes.alone(address) {
            try {
                places.deleteEmpty(address)
            } catch (_: Exception) {
                // It's gone already, or its place can't delete anything.
            }
        }
    }

    /** @param hasEnded nothing touches the new file any more. */
    private fun save(file: File, then: (Saved) -> Unit, hasEnded: () -> Unit, begin: () -> Begun) = worker.execute {
        val result = try {
            write(file, begin)
        } finally {
            hasEnded()
        }
        main.execute { then(result) }
    }

    private fun write(file: File, begin: () -> Begun): Saved {
        // Not only an IOException below: these places are other apps, and they throw what they like.
        fun failed(e: Exception) = Saved.Not(if (places.isStorageFull(e)) NotSaved.StorageFull else NotSaved.Failed)
        // First the place: when the file is gone, an empty one that the dialog has made has to go, too.
        val begun = try {
            begin()
        } catch (e: Exception) {
            return failed(e)
        }
        val from = try {
            FileInputStream(file)
        } catch (_: IOException) {
            begun.end()
            return Saved.Not(NotSaved.FileGone)
        }
        return try {
            from.use { input ->
                val length = input.channel.size()
                if (input.copyTo(begun.out, PIECE) != length) throw IOException("shorter than it was")
                begun.finish()
            }
            Saved.Done
        } catch (e: Exception) {
            begun.end()
            failed(e)
        }
    }
}

/** Android's own page, on which the person chooses a place and a name for a new file. To be opened for a result. */
fun dialogForSaving(name: String): Intent = Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
    // With any other type, Android may put an ending of its own behind the name.
    .setType("application/octet-stream")
    .putExtra(Intent.EXTRA_TITLE, name)

/** Android's own page, on which the person chooses a file. To be opened for a result. */
fun dialogForOpening(): Intent = Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*")

internal const val PIECE = 64 * 1024

/** A drawing (SVG) isn't one of them: Android would take it, and nobody would find it there. */
internal fun isShownInGalleries(type: String) = (type.startsWith("image/") || type.startsWith("video/")) && type != "image/svg+xml"

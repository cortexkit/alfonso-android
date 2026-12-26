package io.cortexkit.alfonso.exchange

import android.content.ClipData
import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.ParcelFileDescriptor
import android.os.Parcelable
import android.os.SystemClock
import android.provider.DocumentsContract
import android.provider.MediaStore
import android.provider.OpenableColumns
import android.system.ErrnoException
import android.system.OsConstants
import androidx.core.net.toUri
import io.cortexkit.alfonso.files.KeepResult
import io.cortexkit.alfonso.files.KeptFile
import io.cortexkit.alfonso.files.OutgoingFiles
import io.cortexkit.alfonso.files.PhotoResult
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import java.util.concurrent.Executor

// What this module needs of others, on a real phone.

/** Brings every answer to the main thread. */
internal class AndroidOutgoing(private val files: OutgoingFiles, private val main: Executor) : Outgoing {
    override fun keep(address: Address, then: (KeepResult) -> Unit): Cancel {
        val keeping = files.keep(listOf(address.text.toUri()), MOST_OF_A_PHOTO, MOST_OF_A_FILE) { _, result -> main.execute { then(result) } }
        return Cancel(keeping::cancel)
    }

    override fun keepAside(address: Address, onPiece: () -> Unit, then: (KeepResult) -> Unit): Cancel {
        val keeping = files.keepAside(address.text.toUri(), MOST_OF_A_PHOTO, MOST_OF_A_FILE, onPiece) { result -> main.execute { then(result) } }
        return Cancel(keeping::cancel)
    }

    override fun keepDrawn(name: String, shownName: String?, then: (KeepResult) -> Unit) =
        files.keepDrawn(name, shownName) { result -> main.execute { then(result) } }

    override fun makeAnew(photo: KeptFile, longestSide: Int, mostBytes: Long, types: Set<String>, then: (PhotoResult) -> Unit) =
        files.makeAnew(photo, longestSide, mostBytes, types) { result -> main.execute { then(result) } }

    override fun delete(name: String) = files.delete(name)
}

internal class AndroidClock : Clock {
    private val main = Handler(Looper.getMainLooper())

    override fun now() = SystemClock.uptimeMillis()

    override fun later(milliseconds: Long, then: () -> Unit): Cancel {
        val work = Runnable(then)
        main.postDelayed(work, milliseconds)
        return Cancel { main.removeCallbacks(work) }
    }
}

internal fun Uri.address() = Address(toString(), scheme, authority)

/**
 * Takes an intent of another app apart. It holds what that app likes, also objects of classes that this one doesn't have, and then
 * nothing of it can be read.
 */
internal fun Intent.given(): GivenByApp = try {
    val clip = clipData
    val items = (0 until (clip?.itemCount ?: 0)).map { clip!!.getItemAt(it) }
    val extras = extras ?: Bundle.EMPTY
    GivenByApp(
        type = type,
        title = extras.words(Intent.EXTRA_SUBJECT).firstOrNull(),
        texts = extras.words(Intent.EXTRA_TEXT),
        files = extras.addresses(Intent.EXTRA_STREAM),
        textsOfClip = items.mapNotNull { it.text?.toString() },
        filesOfClip = items.mapNotNull(ClipData.Item::getUri).map(Uri::address),
        // The word of `Intent.EXTRA_SHORTCUT_ID`.
        target = extras.words(Intent.EXTRA_SHORTCUT_ID).firstOrNull(),
    )
} catch (_: RuntimeException) {
    GivenByApp(null, null, emptyList(), emptyList())
}

/** Some apps give one, others a list, whichever of the two actions they use. */
@Suppress("DEPRECATION") // The newer function wants to know the class, and here it can be one of several.
private fun Bundle.words(name: String): List<String> = when (val it = get(name)) {
    is CharSequence -> listOf(it.toString())
    is List<*> -> it.filterIsInstance<CharSequence>().map(CharSequence::toString)
    else -> emptyList()
}

@Suppress("DEPRECATION")
private fun Bundle.addresses(name: String): List<Address> = when (val it = get(name)) {
    is Uri -> listOf(it.address())
    is List<*> -> it.filterIsInstance<Parcelable>().filterIsInstance<Uri>().map(Uri::address)
    else -> emptyList()
}

internal class AndroidPlaces(private val context: Context) : Places {
    private val resolver = context.contentResolver

    /**
     * Other apps don't see it before it's finished. If this app is ended in the middle, Android itself deletes it after a week.
     */
    override fun inGallery(name: String, type: String): Begun {
        val isVideo = type.startsWith("video/")
        val volume = MediaStore.VOLUME_EXTERNAL_PRIMARY
        val gallery = if (isVideo) MediaStore.Video.Media.getContentUri(volume) else MediaStore.Images.Media.getContentUri(volume)
        val about = ContentValues().apply {
            put(MediaStore.MediaColumns.DISPLAY_NAME, name)
            put(MediaStore.MediaColumns.MIME_TYPE, type)
            put(MediaStore.MediaColumns.RELATIVE_PATH, if (isVideo) "Movies/Alfonso" else "Pictures/Alfonso")
            put(MediaStore.MediaColumns.IS_PENDING, 1)
        }
        val address = resolver.insert(gallery, about) ?: throw IOException("no place in the gallery")
        return begin(address, delete = { resolver.delete(address, null, null) }) {
            val isPublic = ContentValues().apply { put(MediaStore.MediaColumns.IS_PENDING, 0) }
            if (resolver.update(address, isPublic, null, null) != 1) throw IOException("the gallery has lost it")
        }
    }

    override fun at(address: Address): Begun = AndroidDocument(address.fromOutside()).writeAnew()

    override fun open(address: Address): InputStream =
        resolver.openInputStream(address.fromOutside()) ?: throw IOException("can't be opened")

    private fun Address.fromOutside(): Uri {
        if (!isFromOutside(context.packageName)) throw IOException("not a place of another app")
        return text.toUri()
    }

    override fun deleteEmpty(address: Address) = AndroidDocument(address.text.toUri()).deleteEmpty()

    /** Only for a new file, see [writeAnew]. */
    private fun begin(address: Uri, delete: () -> Unit, publish: () -> Unit): Begun {
        val opened = try {
            resolver.openFileDescriptor(address, "w") ?: throw IOException("can't be opened")
        } catch (e: Exception) {
            delete()
            throw e
        }
        return object : Begun {
            override val out: OutputStream = ParcelFileDescriptor.AutoCloseOutputStream(opened)

            override fun finish() {
                if (opened.statSize >= 0) opened.fileDescriptor.sync()
                out.close()
                publish()
            }

            override fun delete() = delete()
        }
    }

    private inner class AndroidDocument(private val address: Uri) : Document {
        override fun open(how: String): OpenDocument {
            val opened = resolver.openFileDescriptor(address, how) ?: throw IOException("can't be opened")
            return object : OpenDocument {
                override val out = ParcelFileDescriptor.AutoCloseOutputStream(opened)

                // Android gives a size below zero for a pipe. A place on the network gets the bytes through one.
                override val length get() = opened.statSize.takeIf { it >= 0 }

                override fun cut(length: Long) {
                    out.channel.truncate(length)
                }

                override fun flush() = opened.fileDescriptor.sync()
            }
        }

        override fun length(): Long = (resolver.openInputStream(address) ?: throw IOException("can't be opened")).use { from ->
            val piece = ByteArray(PIECE)
            generateSequence { from.read(piece).takeIf { count -> count >= 0 } }.sumOf { it.toLong() }
        }

        override fun delete() {
            DocumentsContract.deleteDocument(resolver, address)
        }

        override fun deleteEmpty() {
            val size = resolver.query(address, arrayOf(OpenableColumns.SIZE), null, null, null)
                ?.use { if (it.moveToFirst() && !it.isNull(0)) it.getLong(0) else null }
            if (size == 0L) delete()
        }
    }

    override fun isStorageFull(e: Throwable) =
        generateSequence(e) { it.cause }.any { it is ErrnoException && it.errno in listOf(OsConstants.ENOSPC, OsConstants.EDQUOT) }
}

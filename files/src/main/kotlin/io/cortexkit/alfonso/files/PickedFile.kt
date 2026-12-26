package io.cortexkit.alfonso.files

import android.content.ContentResolver
import android.content.res.AssetFileDescriptor
import android.net.Uri
import android.os.CancellationSignal
import android.provider.OpenableColumns
import android.system.Os
import android.system.OsConstants
import android.system.StructPollfd
import java.io.FileNotFoundException
import java.io.FilterInputStream
import java.io.IOException
import java.io.InputStream

/** How often a file that comes slowly is asked whether it's still wanted, in milliseconds. */
private const val LOOK_AGAIN = 250

/** A file that another app gives us. What it says about it can be missing or wrong. */
internal class PickedFile(private val resolver: ContentResolver, private val uri: Uri) {
    val name: String?
    val size: Long?
    val type: String?

    init {
        // An address like file:///data/… could name a file of our own, which we can read and nobody may have sent.
        if (uri.scheme != ContentResolver.SCHEME_CONTENT) throw SecurityException()
        var name: String? = null
        var size: Long? = null
        ask {
            resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE), null, null, null)?.use { answer ->
                if (answer.moveToFirst()) {
                    val nameAt = answer.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                    val sizeAt = answer.getColumnIndex(OpenableColumns.SIZE)
                    if (nameAt >= 0) name = answer.getString(nameAt)
                    if (sizeAt >= 0 && !answer.isNull(sizeAt)) size = answer.getLong(sizeAt).takeIf { it > 0 }
                }
            }
        }
        this.name = name
        this.size = size
        type = ask { resolver.getType(uri) }
    }

    /** Whatever an app throws at a question about its file, the file itself may still be readable. */
    private fun <T> ask(question: () -> T): T? = try {
        question()
    } catch (_: RuntimeException) {
        null
    }

    fun open(signal: CancellationSignal): PickedStream {
        val opened = resolver.openAssetFileDescriptor(uri, "r", signal) ?: throw FileNotFoundException()
        return PickedStream(opened, size)
    }
}

/** The content of a file from another app, which can stop coming at any moment. */
internal class PickedStream(private val opened: AssetFileDescriptor, private val expected: Long?) :
    FilterInputStream(opened.createInputStream()) {
    private val pipe = opened.parcelFileDescriptor

    /** Whether the other app sends the bytes one after the other, instead of handing over a real file. */
    private val isSent = pipe.statSize < 0

    /** Returns when there is something to read. A file from the network can take minutes, so it can be cancelled. */
    fun waitForMore(signal: CancellationSignal) {
        do signal.throwIfCanceled() while (isSent && Os.poll(arrayOf(readable()), LOOK_AGAIN) == 0)
    }

    private fun readable() = StructPollfd().apply {
        fd = pipe.fileDescriptor
        events = OsConstants.POLLIN.toShort()
    }

    /**
     * The end of what is sent looks the same whether the other app was ready or has crashed. So the number of
     * bytes has to be right. A real file says the truth about its end, and there the announced size may be old.
     */
    fun checkComplete(size: Long) {
        if (!isSent) return
        try {
            if (pipe.canDetectErrors()) pipe.checkError()
        } catch (e: IOException) {
            throw VanishedException(e)
        }
        if (expected != null && size < expected) throw VanishedException(IOException())
    }
}

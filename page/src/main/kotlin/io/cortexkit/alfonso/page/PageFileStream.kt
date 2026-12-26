package io.cortexkit.alfonso.page

import android.content.Context
import android.os.ParcelFileDescriptor
import java.io.FileNotFoundException
import java.io.IOException
import java.io.InputStream
import java.util.concurrent.Semaphore

/**
 * A file of the page that is opened only when the web view begins to read it. It asks for one request after the other,
 * so a request that waited for its file would hold up all the others, also those whose files are there already.
 */
internal class PageFileStream(private val open: () -> ParcelFileDescriptor) : InputStream() {
    private var stream: InputStream? = null
    private var closed = false

    @Synchronized
    private fun opened(): InputStream {
        if (closed) throw IOException("closed")
        return stream ?: ParcelFileDescriptor.AutoCloseInputStream(open()).also { stream = it }
    }

    override fun read(): Int = opened().read()
    override fun read(into: ByteArray, offset: Int, length: Int): Int = opened().read(into, offset, length)
    override fun skip(count: Long): Long = opened().skip(count)

    /** The web view asks for it first, and takes it for the length of the file. */
    override fun available(): Int = opened().available()

    @Synchronized
    override fun close() {
        closed = true
        stream?.close()
        stream = null
    }

    companion object {
        /**
         * Each file that is waited for holds one of the 16 threads on which the app's process hears other processes.
         * With all of them taken, the app would stand still.
         */
        private val waiting = Semaphore(6, true)

        fun of(context: Context, opening: Long, number: Long) = PageFileStream {
            waiting.acquire()
            try {
                context.contentResolver.openFileDescriptor(PageFileProvider.address(context, opening, number), "r")
                    ?: throw FileNotFoundException()
            } finally {
                waiting.release()
            }
        }
    }
}

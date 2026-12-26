package io.cortexkit.alfonso.viewer.pdf

import android.app.Service
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Color
import android.graphics.Matrix
import android.graphics.pdf.PdfRenderer
import android.os.IBinder
import android.os.ParcelFileDescriptor
import android.os.SharedMemory
import android.os.SystemClock
import java.io.IOException
import java.nio.ByteBuffer

/** The most points of one picture that crosses the border. A page of A4 on a screen that is 720 points wide has 733,000. */
internal const val MOST_POINTS = 768 * 1024

internal const val BYTES_PER_POINT = 4

/** Answers of [IPdfService.open] in place of the number of pages. */
internal const val NEEDS_PASSWORD = -1
internal const val NOT_A_PDF = -2

private const val MEASURE_MILLISECONDS = 30L
private const val MOST_MEASURED = 256

/**
 * Reads one PDF with Android's own [PdfRenderer] and draws its pages. This class is the only one that touches a byte of
 * a PDF, and it runs in a process that has nothing else (see the manifest). Each PDF gets a new process, so one file
 * can't do anything to the next one either.
 *
 * It holds back nothing: when Android's renderer crashes or never returns, this process goes, and [PdfReader] on the
 * other side of the border notices.
 */
internal open class PdfService : Service() {
    override fun onBind(intent: Intent): IBinder = Reader()

    protected open class Reader : IPdfService.Stub() {
        private var renderer: PdfRenderer? = null
        private var memory: ByteBuffer? = null

        // Kept open between two pictures, because opening reads the whole page and unpacks its images.
        private var page: PdfRenderer.Page? = null

        /** One piece of memory for all pictures. */
        private val canvas by lazy { Bitmap.createBitmap(MOST_POINTS, 1, Bitmap.Config.ARGB_8888) }

        @Synchronized
        override fun open(file: ParcelFileDescriptor, memory: SharedMemory): Int {
            check(renderer == null) { "this process has its file already" }
            val opened = try {
                PdfRenderer(file)
            } catch (_: SecurityException) {
                return NEEDS_PASSWORD
            } catch (_: IOException) {
                return NOT_A_PDF
            } catch (_: RuntimeException) {
                return NOT_A_PDF
            }
            this.memory = memory.mapReadWrite()
            renderer = opened
            return opened.pageCount
        }

        @Synchronized
        override fun measure(from: Int): IntArray {
            val count = renderer!!.pageCount
            val end = SystemClock.uptimeMillis() + MEASURE_MILLISECONDS
            val sizes = ArrayList<Int>()
            var next = from
            do {
                val page = pageOrNull(next++)
                sizes += page?.width ?: 0
                sizes += page?.height ?: 0
            } while (next < count && sizes.size < 2 * MOST_MEASURED && SystemClock.uptimeMillis() < end)
            return sizes.toIntArray()
        }

        @Synchronized
        override fun draw(page: Int, pageWidth: Int, left: Int, top: Int, width: Int, height: Int): Boolean {
            val opened = pageOrNull(page) ?: return false
            canvas.reconfigure(width, height, Bitmap.Config.ARGB_8888)
            // The renderer draws only what is on the page, and the paper isn't.
            canvas.eraseColor(Color.WHITE)
            val scale = pageWidth.toFloat() / opened.width
            val place = Matrix().apply {
                setScale(scale, scale)
                postTranslate(-left.toFloat(), -top.toFloat())
            }
            try {
                opened.render(canvas, null, place, PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY)
            } catch (_: RuntimeException) {
                return false
            }
            canvas.copyPixelsToBuffer(memory!!.apply { rewind() })
            return true
        }

        private fun pageOrNull(index: Int): PdfRenderer.Page? {
            page?.let { if (it.index == index) return it }
            // Android's renderer allows only one open page.
            page?.close()
            page = null
            page = try {
                renderer!!.openPage(index)
            } catch (_: RuntimeException) {
                null
            }
            return page?.takeIf { it.width > 0 && it.height > 0 }
        }
    }
}

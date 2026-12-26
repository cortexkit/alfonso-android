package io.cortexkit.alfonso.drawing

import android.graphics.Bitmap
import android.graphics.BlendMode
import android.graphics.Canvas
import android.graphics.Color
import androidx.compose.runtime.Immutable
import androidx.core.graphics.createBitmap
import io.cortexkit.alfonso.files.longestSide
import java.io.File
import java.io.FileOutputStream
import java.io.IOException
import java.io.OutputStream
import java.util.UUID

/**
 * A new picture: the photo and what was drawn on it, as one.
 *
 * @property file it's whole on the storage. Its name is new, says nothing and has no ending.
 * @property type `image/jpeg` or `image/png`.
 */
@Immutable
data class DrawnPicture(val file: File, val type: String, val width: Int, val height: Int)

/**
 * Makes the new picture. Not on the main thread.
 *
 * It's drawn in the size in which the photo would be sent, and `files/` says which one that is. A larger one would only be made smaller
 * afterwards, and in between it would fill the memory of a cheap phone.
 *
 * What was drawn becomes one with the photo, and the new file has nothing of the old one but the pixels that can be seen: no place, no time, no
 * small preview, no second picture for bright screens, and nothing of what lies below a cover.
 *
 * @param memory how much the phone has, in bytes.
 * @param held hears how many bytes of pictures are in the memory now. For the tests.
 */
internal class Making(memory: Long, private val held: (Long) -> Unit = {}) {
    private val longest = longestSide(Int.MAX_VALUE, memory)
    private val painter = Painter()

    /**
     * @param photo null for an empty sheet.
     * @param into the folder of the new file.
     * @throws IOException when the photo can't be read or the storage is full. Then [into] is as it was.
     * @throws OutOfMemoryError when it doesn't fit into the memory at half the size either.
     */
    fun make(photo: File?, sheet: Paper?, marks: List<Mark>, into: File): DrawnPicture {
        if (photo == null) {
            val paper = checkNotNull(sheet)
            val bitmap = createBitmap(paper.width, paper.height)
            bitmap.eraseColor(Color.WHITE)
            return drawnOn(bitmap, marks, PNG, into)
        }
        val header = headerOf(photo)
        val type = if (header.type in WITH_LETTERS) PNG else JPEG
        val side = minOf(longest, maxOf(header.paper.width, header.paper.height))
        return try {
            drawnOn(photoOf(photo, side, isChanged = true), marks, type, into)
        } catch (_: OutOfMemoryError) {
            // As with every new photo: half the size is better than none.
            drawnOn(photoOf(photo, side / 2, isChanged = true), marks, type, into)
        }
    }

    private fun drawnOn(bitmap: Bitmap, marks: List<Mark>, type: String, into: File): DrawnPicture = try {
        held(bitmap.allocationByteCount.toLong())
        val canvas = Canvas(bitmap)
        layOnWhite(canvas, bitmap)
        val paper = Paper(bitmap.width, bitmap.height)
        val view = View(paper.shorter / ONE.toFloat(), 0f, 0f)
        for (mark in marks) painter.draw(canvas, mark, view)
        bitmap.setHasAlpha(false)
        written(into, type, paper) { out ->
            val format = if (type == PNG) Bitmap.CompressFormat.PNG else Bitmap.CompressFormat.JPEG
            if (!bitmap.compress(format, QUALITY, out)) throw IOException()
        }
    } finally {
        bitmap.recycle()
        held(0)
    }

    /** Where a photo lets something through there can still be colors that nobody has ever seen. With white below it they are gone. */
    private fun layOnWhite(canvas: Canvas, bitmap: Bitmap) {
        if (bitmap.hasAlpha()) canvas.drawColor(Color.WHITE, BlendMode.DST_OVER)
    }

    /** The file gets its name only when it's whole and really on the storage. Whoever finds one without the ending can trust it. */
    private fun written(into: File, type: String, paper: Paper, write: (OutputStream) -> Unit): DrawnPicture {
        into.mkdirs()
        val name = UUID.randomUUID().toString().replace("-", "")
        val begun = File(into, name + BEGUN)
        val whole = File(into, name)
        try {
            FileOutputStream(begun).use { file ->
                val out = Remembering(file)
                try {
                    write(out)
                } catch (e: IOException) {
                    // Android only says that it didn't work.
                    throw out.failure ?: e
                }
                out.failure?.let { throw it }
                file.fd.sync()
            }
            if (!begun.renameTo(whole)) throw IOException()
        } finally {
            begun.delete()
        }
        return DrawnPicture(whole, type, paper.width, paper.height)
    }

    /** Android's own writer swallows it when the storage is full. */
    private class Remembering(private val out: OutputStream) : OutputStream() {
        var failure: IOException? = null
            private set

        override fun write(byte: Int) = write(byteArrayOf(byte.toByte()), 0, 1)

        override fun write(bytes: ByteArray, offset: Int, count: Int) = try {
            out.write(bytes, offset, count)
        } catch (e: IOException) {
            failure = failure ?: e
            throw e
        }
    }

    companion object {
        private const val JPEG = "image/jpeg"
        private const val PNG = "image/png"

        /** Pictures of a screen are among them, whose letters a JPEG makes dirty. */
        private val WITH_LETTERS = setOf(PNG, "image/gif", "image/bmp")

        /** Before it's sent it's written once more, and there it loses more than here. */
        private const val QUALITY = 95
        private const val BEGUN = ".part"

        /** Deletes what was begun in this folder when the app ended in the middle. */
        fun deletesBegun(folder: File) {
            folder.listFiles { file -> file.name.endsWith(BEGUN) }?.forEach(File::delete)
        }
    }
}

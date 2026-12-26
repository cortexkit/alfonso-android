package io.cortexkit.alfonso.scan

import com.google.zxing.Binarizer
import com.google.zxing.BinaryBitmap
import com.google.zxing.DecodeHintType
import com.google.zxing.LuminanceSource
import com.google.zxing.ReaderException
import com.google.zxing.common.GlobalHistogramBinarizer
import com.google.zxing.common.HybridBinarizer
import com.google.zxing.qrcode.QRCodeReader
import java.nio.ByteBuffer

/**
 * Finds the text of a QR code in the pictures of a camera. It knows nothing of Android, and only one thread may use it.
 *
 * It keeps one copy of the brightness, as large as a picture, and one of half its width and height, and uses both
 * again for each following picture. New ones each time would be tens of megabytes a second for the phone to clear away.
 *
 * What makes a code hard to read is mostly the step from brightness to black and white. No single way of doing it
 * finds every code, so the pictures take turns with two: every second one is searched more thoroughly. Doing both
 * for each picture would find nothing more, only halve the number of pictures.
 */
internal class CodeReader {
    private val finder = QRCodeReader()
    private var full = Brightness(0, 0)
    private var half = Brightness(0, 0)
    private var pictures = 0

    /**
     * The text of the code in this picture, or null when there is none.
     *
     * @param brightness one byte for each point, 0 for black. It is only read.
     * @param rowLength the bytes from the start of one row to the start of the next. Many cameras fill up each row.
     */
    fun read(brightness: ByteBuffer, rowLength: Int, width: Int, height: Int): String? {
        if (full.width != width || full.height != height) {
            full = Brightness(width, height)
            half = Brightness(width / 2, height / 2)
        }
        full.take(brightness, rowLength)
        val search = if (pictures++ % 2 == 0) ::quickly else ::thoroughly
        return search() ?: run {
            // Most terminals are dark, and there the code stands in light squares on a dark ground.
            full.turnAround()
            search()
        }
    }

    /** Compares each point with its neighbours. The best way for small squares, soft pictures and a shadow. */
    private fun quickly() = find(HybridBinarizer(full))

    /**
     * Half the size takes away the grain of a dim room and the gaps between a terminal's lines, and finds large codes.
     * Comparing with the whole picture finds small ones that are turned.
     */
    private fun thoroughly(): String? {
        half.takeHalf(full)
        return find(HybridBinarizer(half)) ?: find(GlobalHistogramBinarizer(full))
    }

    private fun find(picture: Binarizer): String? = try {
        finder.decode(BinaryBitmap(picture), HINTS).text
    } catch (_: ReaderException) {
        null
    } catch (_: RuntimeException) {
        // The library stumbles over some pictures that only look like a code, for example with an index outside of
        // an array. The next picture comes in a moment.
        null
    }

    private companion object {
        /** Makes the library look at more rows of a picture. It costs next to nothing. */
        val HINTS = mapOf(DecodeHintType.TRY_HARDER to true)
    }
}

/** Shows its points to the library as they are. The library's own classes would copy them for each picture. */
private class Brightness(width: Int, height: Int) : LuminanceSource(width, height) {
    private val points = ByteArray(width * height)

    fun take(brightness: ByteBuffer, rowLength: Int) {
        val source = brightness.duplicate()
        val start = source.position()
        for (row in 0 until height) {
            source.position(start + row * rowLength)
            source.get(points, row * width, width)
        }
    }

    /** Each point becomes the mean of four. */
    fun takeHalf(whole: Brightness) {
        val from = whole.points
        for (y in 0 until height) {
            var at = 2 * y * whole.width
            for (x in 0 until width) {
                val below = at + whole.width
                val sum = (from[at].toInt() and 0xff) + (from[at + 1].toInt() and 0xff) +
                    (from[below].toInt() and 0xff) + (from[below + 1].toInt() and 0xff)
                points[y * width + x] = (sum / 4).toByte()
                at += 2
            }
        }
    }

    /** Black becomes white. */
    fun turnAround() {
        for (i in points.indices) points[i] = (points[i].toInt() xor 0xff).toByte()
    }

    override fun getMatrix() = points

    override fun getRow(y: Int, row: ByteArray?): ByteArray {
        val into = if (row != null && row.size >= width) row else ByteArray(width)
        points.copyInto(into, 0, y * width, (y + 1) * width)
        return into
    }
}

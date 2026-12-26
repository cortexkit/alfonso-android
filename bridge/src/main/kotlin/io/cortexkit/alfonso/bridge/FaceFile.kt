package io.cortexkit.alfonso.bridge

import android.graphics.Bitmap
import java.io.File
import java.io.IOException
import java.nio.ByteBuffer
import java.nio.ByteOrder

/** The mark at the beginning, and the length of an edge. */
private const val HEAD = 8

/** No finished picture of a Fonso is as large as this, on any display. A longer edge means a broken file. */
private const val MOST_PIXELS = 1_024

/** Reads a finished picture and makes a bitmap of it. Null as in [readFacePixels]. Not on the main thread. */
fun readFace(folder: File, name: String): Bitmap? = readFacePixels(folder, name)?.bitmap()

/**
 * The finished picture of a Fonso, as [Face.file] names it. **No other reader knows this format,** and Android's own one only says that it's no
 * picture. Null when the file isn't there or isn't a whole one: Android may delete it at any time, and whatever shows it has to look right
 * without it as well.
 *
 * @param folder [Core.picturesFolder]
 */
fun readFacePixels(folder: File, name: String): FacePixels? {
    val file = File(folder, name)
    // It's a name and never a way to another folder.
    if (file.name != name || file.length() > HEAD + 4L * MOST_PIXELS * MOST_PIXELS) return null
    return try {
        faceOf(file.readBytes())
    } catch (_: IOException) {
        null
    } catch (_: OutOfMemoryError) {
        null
    }
}

/**
 * The pixels of a finished picture, which is as wide as it's high.
 *
 * @property colors red, green, blue and alpha of each pixel, the colors multiplied with alpha. That's how Android has them in memory, too.
 */
class FacePixels internal constructor(val edge: Int, val colors: ByteBuffer) {
    /** To be made once. Null when there's no memory left for it. */
    fun bitmap(): Bitmap? = try {
        Bitmap.createBitmap(edge, edge, Bitmap.Config.ARGB_8888).apply { copyPixelsFromBuffer(colors) }
    } catch (_: OutOfMemoryError) {
        null
    }
}

/** Reads what `rust/phone-core/src/pictures/folder.rs` writes: `FACE`, the length of an edge as four bytes with the lowest first, and the colors. */
internal fun faceOf(bytes: ByteArray): FacePixels? {
    if (bytes.size < HEAD || String(bytes, 0, 4, Charsets.ISO_8859_1) != "FACE") return null
    val edge = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN).getInt(4)
    if (edge !in 1..MOST_PIXELS || bytes.size != HEAD + 4 * edge * edge) return null
    return FacePixels(edge, ByteBuffer.wrap(bytes, HEAD, bytes.size - HEAD))
}

package io.cortexkit.alfonso.files

import android.graphics.Bitmap
import android.graphics.BlendMode
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.ColorSpace
import android.graphics.ImageDecoder
import android.os.Build
import java.io.File
import java.io.FileOutputStream
import java.io.IOException
import java.io.OutputStream
import java.security.MessageDigest

/** What the start of a picture says about it. */
internal class Header(val sides: Sides, val moves: Boolean)

/** Ends the decoding of a picture after its start has been read. */
private class HeaderRead(val header: Header) : RuntimeException(null, null, false, false)

/** Reads only the start of the picture, which takes a moment. Null when Android can't read it. */
internal fun headerOf(file: File): Header? = try {
    ImageDecoder.decodeBitmap(ImageDecoder.createSource(file)) { _, info, _ ->
        // The size already has the turn in it that the file asks for.
        throw HeaderRead(Header(Sides(info.size.width, info.size.height), info.isAnimated))
    }
    null
} catch (e: HeaderRead) {
    e.header
} catch (_: IOException) {
    null
}

/**
 * Decodes the photo in the size that is asked for, turned the right way. For a JPEG, Android then never has more
 * than about four times the points of that size in the memory, however large the photo is.
 */
internal fun decode(file: File, longestSide: Int): Bitmap {
    val bitmap = ImageDecoder.decodeBitmap(ImageDecoder.createSource(file)) { decoder, info, _ ->
        val sides = Sides(info.size.width, info.size.height).within(longestSide)
        decoder.setTargetSize(sides.width, sides.height)
        // Android otherwise likes to keep it in the graphics memory, from where it can't be written into a file.
        decoder.allocator = ImageDecoder.ALLOCATOR_SOFTWARE
        decoder.isMutableRequired = true
        // Every model and every computer knows these colors, without the table that a wider range would need.
        decoder.setTargetColorSpace(ColorSpace.get(ColorSpace.Named.SRGB))
    }
    // The second picture that newer phones add for very bright screens. It would go along in a JPEG.
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) bitmap.gainmap = null
    return bitmap
}

/** Writes a photo into new files of [folder]. The ones that nobody has taken are deleted at the end. */
internal class PaintedBitmap(private val bitmap: Bitmap, private val folder: File) : Painted {
    private val written = mutableMapOf<String, WrittenFile>()

    override val sides = Sides(bitmap.width, bitmap.height)
    override val seesThrough = bitmap.hasAlpha()

    override fun write(type: String, mostBytes: Long): Long? {
        val file = WrittenFile(File(folder, newName()), mostBytes)
        val format = if (type == PNG) Bitmap.CompressFormat.PNG else Bitmap.CompressFormat.JPEG
        val done = file.use { bitmap.compress(format, QUALITY, it) && it.finish() }
        if (!done) {
            file.file.delete()
            // Android only says that it didn't work. Our own output knows why.
            file.failure?.let { throw it }
            if (!file.isFull) throw IOException("Android couldn't write the picture")
            return null
        }
        written[type] = file
        return file.size
    }

    override fun layOnWhite() = Canvas(bitmap).drawColor(Color.WHITE, BlendMode.DST_OVER)

    /** The file of this type, which then stays. */
    fun take(type: String): WrittenFile = written.remove(type)!!

    override fun close() {
        // Not left to the garbage collector: the next photo may need the room at once.
        bitmap.recycle()
    }

    fun deleteTheRest() = written.values.forEach { it.file.delete() }

    private companion object {
        /** Of 100, for JPEG. */
        const val QUALITY = 80
    }
}

/** A file that counts its bytes and their digest while it's written, and ends with an exception when it gets too large. */
internal class WrittenFile(val file: File, private val mostBytes: Long) : OutputStream() {
    private val out = FileOutputStream(file)
    private val digest = MessageDigest.getInstance("SHA-256")

    var size = 0L
        private set
    var isFull = false
        private set

    /** Why the storage didn't take it. */
    var failure: IOException? = null
        private set

    val sha256: String by lazy { digest.digest().toHex() }

    override fun write(bytes: ByteArray, offset: Int, count: Int) {
        if (size + count > mostBytes) {
            isFull = true
            throw TooLargeException()
        }
        guarded { out.write(bytes, offset, count) }
        digest.update(bytes, offset, count)
        size += count
    }

    override fun write(byte: Int) = write(byteArrayOf(byte.toByte()), 0, 1)

    /** Makes sure that the file is really there before anybody writes down its digest. False when it isn't. */
    fun finish(): Boolean = try {
        guarded { out.fd.sync() }
        true
    } catch (_: IOException) {
        false
    }

    override fun close() = out.close()

    private fun guarded(work: () -> Unit) = try {
        work()
    } catch (e: IOException) {
        failure = e
        throw e
    }
}

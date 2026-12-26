package io.cortexkit.alfonso.files

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.media.ExifInterface
import java.io.ByteArrayOutputStream
import java.io.File

/** The camera that these photos claim to be from. The new files may not contain it. */
internal const val MAKER = "Invented Cameras Ltd"

/** A made-up photo that is dark on the left and light on the right, with a turn and a place written into it. */
internal fun photoWithPlace(file: File, turn: Int) {
    // With the grain of a real photo. Smooth areas would be smaller as a PNG, and it would rightly become one.
    val random = java.util.Random(1)
    val points = IntArray(400 * 300) {
        val brightness = if (it % 400 < 200) 25 else 225
        fun grain() = brightness + random.nextInt(41) - 20
        Color.rgb(grain(), grain(), grain())
    }
    val bitmap = Bitmap.createBitmap(points, 400, 300, Bitmap.Config.ARGB_8888)
    file.outputStream().use { bitmap.compress(Bitmap.CompressFormat.JPEG, 95, it) }
    bitmap.recycle()
    writePlace(file, turn)
}

internal fun writePlace(file: File, turn: Int) = ExifInterface(file.path).run {
    setAttribute(ExifInterface.TAG_ORIENTATION, turn.toString())
    setAttribute(ExifInterface.TAG_MAKE, MAKER)
    setAttribute(ExifInterface.TAG_GPS_LATITUDE, "38/1,42/1,0/1")
    setAttribute(ExifInterface.TAG_GPS_LATITUDE_REF, "N")
    setAttribute(ExifInterface.TAG_GPS_LONGITUDE, "9/1,8/1,0/1")
    setAttribute(ExifInterface.TAG_GPS_LONGITUDE_REF, "W")
    saveAttributes()
}

/**
 * A grey JPEG of any size, written by hand, because painting one of 50 megapixels would need the 200 MB that the
 * test is about. Each square of 8 by 8 points is two bits, "as bright as the one before" and "nothing else in it".
 */
internal fun hugeJpeg(file: File, width: Int, height: Int) {
    val head = ByteArrayOutputStream()
    fun put(vararg bytes: Int) = bytes.forEach(head::write)
    put(0xff, 0xd8)
    put(0xff, 0xdb, 0, 67, 0)
    repeat(64) { put(1) }
    put(0xff, 0xc0, 0, 11, 8, height shr 8, height and 0xff, width shr 8, width and 0xff, 1, 1, 0x11, 0)
    // Two tables of codes, each with one code of one bit that stands for zero.
    for (table in listOf(0x00, 0x10)) {
        put(0xff, 0xc4, 0, 20, table, 1)
        repeat(15) { put(0) }
        put(0)
    }
    put(0xff, 0xda, 0, 8, 1, 1, 0, 0, 63, 0)
    val squares = ((width + 7) / 8L) * ((height + 7) / 8L)
    file.outputStream().use { out ->
        out.write(head.toByteArray())
        out.write(ByteArray(((squares * 2 + 7) / 8).toInt()))
        out.write(byteArrayOf(0xff.toByte(), 0xd9.toByte()))
    }
}

/** A GIF of one point that is black, then white. */
internal val MOVING_GIF: ByteArray = intArrayOf(
    0x47, 0x49, 0x46, 0x38, 0x39, 0x61, 1, 0, 1, 0, 0x80, 0, 0, 0, 0, 0, 0xff, 0xff, 0xff,
    0x21, 0xff, 0x0b, 0x4e, 0x45, 0x54, 0x53, 0x43, 0x41, 0x50, 0x45, 0x32, 0x2e, 0x30, 3, 1, 0, 0, 0,
    0x21, 0xf9, 4, 0, 10, 0, 0, 0, 0x2c, 0, 0, 0, 0, 1, 0, 1, 0, 0, 2, 2, 0x44, 1, 0,
    0x21, 0xf9, 4, 0, 10, 0, 0, 0, 0x2c, 0, 0, 0, 0, 1, 0, 1, 0, 0, 2, 2, 0x4c, 1, 0,
    0x3b,
).map(Int::toByte).toByteArray()

/** A picture of a screen: few colors and thin lines. The upper half is transparent when [seesThrough]. */
internal fun screenshot(file: File, seesThrough: Boolean = false) {
    val bitmap = Bitmap.createBitmap(720, 1640, Bitmap.Config.ARGB_8888)
    Canvas(bitmap).apply {
        if (!seesThrough) drawColor(Color.WHITE)
        val ink = Paint().apply { color = Color.rgb(30, 30, 30) }
        for (line in 0 until 20) drawRect(40f, 860f + 36 * line, 200f + 23 * line, 862f + 36 * line, ink)
    }
    file.outputStream().use { bitmap.compress(Bitmap.CompressFormat.PNG, 100, it) }
    bitmap.recycle()
}

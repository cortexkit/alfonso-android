package io.cortexkit.alfonso.files

import java.io.ByteArrayOutputStream
import java.nio.ByteBuffer
import java.nio.ByteOrder
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class PlaceTest {
    @get:Rule
    val folder = TemporaryFolder()

    private fun says(picture: ByteArray) = folder.newFile().run {
        writeBytes(picture)
        saysPlace(this)
    }

    @Test
    fun aMovingWebp() {
        assertEquals(false, says(webp()))
        assertEquals(false, says(webp("EXIF" to exif(ByteOrder.LITTLE_ENDIAN, place = null))))
        for (order in listOf(ByteOrder.LITTLE_ENDIAN, ByteOrder.BIG_ENDIAN)) {
            assertEquals("$order", true, says(webp("EXIF" to exif(order, place = 2))))
            assertEquals("$order, behind the mark of a JPEG", true, says(webp("EXIF" to "Exif\u0000\u0000".bytes() + exif(order, place = 2))))
            assertEquals("only the version of the list", false, says(webp("EXIF" to exif(order, place = 0))))
        }
        assertEquals(false, says(webp("XMP " to "<x:xmpmeta><xmp:CreatorTool>A program</xmp:CreatorTool></x:xmpmeta>".bytes())))
        assertEquals(true, says(webp("XMP " to "<x:xmpmeta exif:GPSLatitude=\"41,0N\"/>".bytes())))
        assertEquals(true, says(webp("XMP " to "<photoshop:City>Istanbul</photoshop:City>".bytes())))
        assertEquals("two bytes for each letter", true, says(webp("XMP " to "<x exif:GPSLatitude=\"41,0N\"/>".toByteArray(Charsets.UTF_16LE))))
    }

    @Test
    fun aMovingGif() {
        val xmp = { text: String -> byteArrayOf(0x21, 0xff.toByte(), 11) + "XMP DataXMP".bytes() + text.bytes() + trailer() + byteArrayOf(0) }
        val remark = { text: String -> byteArrayOf(0x21, 0xfe.toByte(), text.length.toByte()) + text.bytes() + byteArrayOf(0) }
        assertEquals(false, says(gif()))
        assertEquals("without its last byte", false, says(gif().dropLast(1).toByteArray()))
        assertEquals(false, says(gif(xmp("<x:xmpmeta xmp:CreatorTool=\"A program\"/>"))))
        assertEquals(true, says(gif(xmp("<x:xmpmeta exif:GPSLatitude=\"41,0N\"/>"))))
        assertEquals(false, says(gif(remark("made by a program"))))
        assertEquals(true, says(gif(remark("GPS 41.0, 29.0"))))
        assertEquals("notes behind the pictures count, too", true, says(gif(FRAME + xmp("<x exif:GPSLatitude=\"41,0N\"/>"))))
    }

    @Test
    fun othersThatAndroidCantDecode() {
        assertEquals("a TIFF", false, says(exif(ByteOrder.LITTLE_ENDIAN, place = null)))
        assertEquals("a TIFF", true, says(exif(ByteOrder.BIG_ENDIAN, place = 4)))
        assertEquals("a BMP", false, says("BM".bytes() + ByteArray(60)))
        assertEquals("a drawing", false, says("\u00ef\u00bb\u00bf <svg xmlns=\"http://www.w3.org/2000/svg\"/>".bytes()))
        assertEquals("a drawing", true, says("<svg><metadata><rdf:Description exif:GPSLatitude=\"41\"/></metadata></svg>".bytes()))
    }

    /** Then nobody knows what else is in it. */
    @Test
    fun damagedAndUnknownOnesCountAsIfTheySaidIt() {
        val whole = webp("EXIF" to exif(ByteOrder.LITTLE_ENDIAN, place = 2))
        for (length in 0 until whole.size) assertEquals("$length bytes of a WebP", true, says(whole.copyOf(length)))
        val note = exif(ByteOrder.LITTLE_ENDIAN, place = null)
        for (length in 0 until note.size) assertEquals("$length bytes of a TIFF", true, says(note.copyOf(length)))
        for (first in listOf("\u00ff\u00d8\u00ff\u00e0", "\u0089PNG\r\n\u001a\n", "\u0000\u0000\u0000\u0018ftypheic", "8BPS", "?")) {
            assertEquals(first, true, says(first.bytes() + ByteArray(50)))
        }
        // A list that leads back to itself.
        val endless = exif(ByteOrder.LITTLE_ENDIAN, place = null)
        ByteBuffer.wrap(endless).order(ByteOrder.LITTLE_ENDIAN).putInt(endless.size - 4, 8)
        assertEquals(true, says(endless))
    }

    private fun webp(vararg parts: Pair<String, ByteArray>): ByteArray {
        val out = ByteArrayOutputStream()
        for ((name, bytes) in listOf("VP8X" to ByteArray(10), "ANIM" to ByteArray(6)) + parts) {
            out.write(name.bytes())
            out.write(ByteBuffer.allocate(4).order(ByteOrder.LITTLE_ENDIAN).putInt(bytes.size).array())
            out.write(bytes + ByteArray(bytes.size % 2))
        }
        return "RIFF".bytes() + ByteBuffer.allocate(4).order(ByteOrder.LITTLE_ENDIAN).putInt(out.size() + 4).array() + "WEBP".bytes() + out.toByteArray()
    }

    /** With a table of two colors, and one tiny picture. */
    private fun gif(notes: ByteArray = ByteArray(0)) =
        "GIF89a".bytes() + byteArrayOf(1, 0, 1, 0, 0x80.toByte(), 0, 0) + ByteArray(6) + notes + FRAME + byteArrayOf(0x3b)

    /** So that a program that knows nothing of XMP finds the end of the pieces, whatever they begin with. */
    private fun trailer() = byteArrayOf(1) + ByteArray(256) { (255 - it).toByte() }

    /** The model of the camera, and if [place] is given, a list for the place with one line of this number. */
    private fun exif(order: ByteOrder, place: Int?): ByteArray {
        val lines = if (place == null) 1 else 2
        val listOfPlace = 8 + 2 + lines * 12 + 4
        val bytes = ByteBuffer.allocate(listOfPlace + if (place == null) 0 else 18).order(order)
        bytes.put((if (order == ByteOrder.LITTLE_ENDIAN) "II" else "MM").bytes()).putShort(42).putInt(8).putShort(lines.toShort())
        bytes.putShort(0x0110).putShort(2).putInt(4).put("Fox\u0000".bytes())
        if (place != null) bytes.putShort(0x8825.toShort()).putShort(4).putInt(1).putInt(listOfPlace)
        bytes.putInt(0)
        if (place != null) bytes.putShort(1).putShort(place.toShort()).putShort(5).putInt(3).putInt(0).putInt(0)
        return bytes.array()
    }

    private fun String.bytes() = toByteArray(Charsets.ISO_8859_1)

    private companion object {
        /** A pause, and a picture of one point. */
        val FRAME = byteArrayOf(0x21, 0xf9.toByte(), 4, 0, 0, 0, 0, 0, 0x2c, 0, 0, 0, 0, 1, 0, 1, 0, 0, 2, 2, 0x44, 1, 0)
    }
}

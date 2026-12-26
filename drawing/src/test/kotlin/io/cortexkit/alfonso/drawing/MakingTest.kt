package io.cortexkit.alfonso.drawing

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.Shader
import java.io.ByteArrayOutputStream
import java.io.DataOutputStream
import java.io.File
import java.io.IOException
import kotlin.math.abs
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** The new file, made and read by Android's own code. */
@RunWith(RobolectricTestRunner::class)
class MakingTest {
    @get:Rule
    val folder = TemporaryFolder()
    private val into by lazy { File(folder.root, "new") }

    private val everything = listOf(
        Mark.Line(Ink.Red, Width.Medium, isMarker = false, wavy(4_000, 6_000)),
        Mark.Line(Ink.Amber, Width.Thin, isMarker = true, wavy(5_000, 20_000)),
        Mark.Arrow(Ink.Blue, Width.Thick, Spot(28_000, 38_000), Spot(18_000, 30_000)),
        Mark.Box(Ink.Green, Width.Medium, Spot(3_000, 28_000), Spot(12_000, 36_000), isCover = false),
        Mark.Writing(Ink.White, Width.Medium, Spot(16_000, 12_000), ONE / 3, "this one, or the other?"),
        Mark.Box(Ink.Black, Width.Medium, Spot(20_000, 2_000), Spot(30_000, 7_000), isCover = true),
    )

    private fun wavy(x: Int, y: Int) = GrowingPoints().also { points -> repeat(40) { points.add(Spot(x + it * 500, y + (it * 1_900) % 5_000)) } }.finished()

    // ---- The same picture everywhere ----

    @Test
    fun `the same drawing on a photo of twice the size is the same picture`() {
        val small = pixels(make(photo(480, 640), everything))
        val large = pixels(make(photo(960, 1_280), everything))
        assertEquals(480 to 640, small.width to small.height)
        assertEquals(960 to 1_280, large.width to large.height)
        var other = 0
        for (y in 0 until 640) for (x in 0 until 480) {
            fun part(shift: Int) = (0..1).sumOf { dy -> (0..1).sumOf { dx -> large.at(2 * x + dx, 2 * y + dy) shr shift and 255 } } / 4
            if ((0..16 step 8).any { abs(part(it) - (small.at(x, y) shr it and 255)) > 48 }) other++
        }
        // Only at the edges, where one pixel of the small photo is half inside.
        assertTrue("$other pixels are others", other < 480 * 640 / 400)
    }

    @Test
    fun `what is drawn on the screen is what comes into the file`() {
        val made = pixels(make(png(blank(480, 640, Color.WHITE)), everything))
        val painter = Painter()
        val screen = Finished(View(480f / ONE, 0f, 0f), Room(0, 0, 480, 640), painter).also { for (mark in everything) it.add(mark) }
        val shown = blank(480, 640, Color.WHITE).also { Canvas(it).drawBitmap(screen.bitmap, 0f, 0f, null) }
        for (y in 0 until 640) for (x in 0 until 480) assertTrue("$x,$y", isNear(made.at(x, y), shown.getPixel(x, y), 2))
    }

    @Test
    fun `the marker lets the photo through, and doesn't get darker where it crosses itself`() {
        val cross = GrowingPoints().also { for ((x, y) in listOf(5_000 to 5_000, 25_000 to 25_000, 25_000 to 5_000, 5_000 to 25_000)) it.add(Spot(x, y)) }.finished()
        val made = pixels(make(png(blank(400, 400, Color.WHITE)), listOf(Mark.Line(Ink.Black, Width.Medium, isMarker = true, cross))))
        val seen = HashSet<Int>()
        for (y in 0 until 400) for (x in 0 until 400) seen += made.at(x, y) and 255
        // 60 % of the white and 40 % of the ink.
        assertEquals(0.6f * 255 + 0.4f * 0x19, seen.min().toFloat(), 2f)
    }

    // ---- What is covered is gone ----

    @Test
    fun `each pixel of a covered area has exactly the color`() {
        // At odd places, so that the edges aren't on whole pixels.
        val cover = Mark.Box(Ink.Red, Width.Medium, Spot(5_001, 7_003), Spot(21_007, 15_555), isCover = true)
        val made = pixels(make(png(letters(600, 800)), listOf(cover)))
        val scale = 600f / ONE
        var count = 0
        for (y in (7_003 * scale).toInt()..(15_555 * scale).toInt()) for (x in (5_001 * scale).toInt()..(21_007 * scale).toInt()) {
            assertEquals("$x,$y", Ink.Red.color, made.at(x, y))
            count++
        }
        assertTrue(count > 40_000)
        assertEquals("beside it the photo is as it was", letters(600, 800).getPixel(50, 700), made.at(50, 700))
    }

    @Test
    fun `nothing of what the photo's file says beside its picture is in the new one`() {
        val secret = "SMALL-PREVIEW-OF-A-PASSWORD"
        val old = File(folder.root, "old.jpg").apply { writeBytes(withNotes(photo(400, 300).readBytes(), turn = 1, preview = secret)) }
        assertTrue("the test's photo has a place and a preview", String(old.readBytes(), Charsets.ISO_8859_1).let { secret in it && "Exif" in it && "+1.5" in it })
        val made = make(old, everything)
        val text = String(made.file.readBytes(), Charsets.ISO_8859_1)
        for (word in listOf(secret, "Exif", "+1.5", "http", "MPF", "GPS")) assertFalse(word, word in text)
        assertEquals("one picture and no other in it", 1, Regex("\u00ff\u00d8\u00ff").findAll(text).count())
        assertEquals("image/jpeg", made.type)
    }

    @Test
    fun `colors that nobody could see are gone, too`() {
        val clear = blank(200, 200, Color.TRANSPARENT).apply { for (x in 50 until 100) setPixel(x, 60, 0x01ff0000) }
        val made = make(png(clear), listOf(Mark.Arrow(Ink.Blue, Width.Thin, Spot(0, 30_000), Spot(20_000, 30_000))))
        assertFalse(BitmapFactory.decodeFile(made.file.path).hasAlpha())
        assertTrue(isNear(-1, pixels(made).at(70, 60), 2))
    }

    // ---- Large photos, and turned ones ----

    @Test
    fun `it's drawn on the photo as a person sees it, however the camera was held`() {
        val cover = Mark.Box(Ink.Red, Width.Medium, Spot(5_000, 5_000), Spot(20_000, 12_000), isCover = true)
        for (turn in 1..8) {
            val old = File(folder.root, "turned-$turn.jpg").apply { writeBytes(withNotes(photo(640, 480).readBytes(), turn, "")) }
            val seen = photoOf(old, Int.MAX_VALUE, isChanged = false)
            assertEquals("turned by $turn", if (turn >= 5) 480 to 640 else 640 to 480, seen.width to seen.height)
            val made = pixels(make(old, listOf(cover)))
            assertEquals(seen.width to seen.height, made.width to made.height)
            assertTrue(isNear(Ink.Red.color, made.at(180, 120), 4))
            for ((x, y) in listOf(10 to 10, made.width - 10 to 10, 10 to made.height - 10, made.width - 10 to made.height - 10)) {
                assertTrue("turned by $turn, $x,$y", isNear(seen.getPixel(x, y), made.at(x, y), 6))
            }
        }
    }

    @Test
    fun `a photo of 50 megapixels on a phone with 2 GB`() {
        val large = Bitmap.createBitmap(8_160, 6_120, Bitmap.Config.RGB_565).apply { eraseColor(0xff305070.toInt()) }
        val old = File(folder.root, "large.jpg").also { file -> file.outputStream().use { large.compress(Bitmap.CompressFormat.JPEG, 90, it) } }
        large.recycle()
        var most = 0L
        val made = Making(2L shl 30) { most = maxOf(most, it) }.make(old, null, listOf(Mark.Box(Ink.Red, Width.Medium, Spot(0, 0), Spot(ONE, ONE), isCover = true)), into)
        // The size in which files/ would send it from such a phone.
        assertEquals(2_560 to 1_920, made.width to made.height)
        assertEquals("only the smaller one is in the memory", 4L * 2_560 * 1_920, most)
        val seen = pixels(made)
        assertTrue(isNear(Ink.Red.color, seen.at(1_900, 1_900), 6))
        assertTrue(isNear(0xff305070.toInt(), seen.at(1_940, 1_900), 12))
    }

    // ---- What can go wrong ----

    @Test
    fun `an empty sheet is white and has its own size`() {
        val made = Making(BIG).make(null, Paper(300, 500), listOf(everything[0]), into)
        assertEquals("image/png", made.type)
        val seen = pixels(made)
        assertEquals(300 to 500, seen.width to seen.height)
        assertEquals(-1, seen.at(299, 499))
    }

    @Test
    fun `when it can't be written nothing of it stays, and the photo is as it was`() {
        val old = photo(400, 300)
        val before = old.readBytes()
        val file = File(folder.root, "no-folder").apply { writeText("") }
        assertThrows(IOException::class.java) { Making(BIG).make(old, null, everything, file) }
        val broken = File(folder.root, "broken.jpg").apply { writeBytes(before.copyOf(before.size / 3)) }
        assertThrows(IOException::class.java) { make(broken, everything) }
        assertThrows(IOException::class.java) { make(File(folder.root, "none.jpg"), everything) }
        assertEquals(emptyList<String>(), into.list().orEmpty().toList())
        assertArrayEquals(before, old.readBytes())
    }

    @Test
    fun `the new file is there under its name only when it's whole, and what was begun is taken away`() {
        val made = make(photo(400, 300), everything)
        assertEquals(listOf(made.file.name), into.list()!!.toList())
        assertTrue(made.file.name, Regex("[0-9a-f]{32}").matches(made.file.name))
        File(into, "0123.part").writeText("begun")
        Making.deletesBegun(into)
        assertEquals(listOf(made.file.name), into.list()!!.toList())
    }

    // ---- Help ----

    private fun make(photo: File, marks: List<Mark>) = Making(BIG).make(photo, null, marks, into)

    private class Pixels(val width: Int, val height: Int, private val all: IntArray) {
        fun at(x: Int, y: Int) = all[y * width + x]
    }

    private fun pixels(made: DrawnPicture): Pixels {
        val bitmap = photoOf(made.file, Int.MAX_VALUE, isChanged = false)
        return Pixels(bitmap.width, bitmap.height, IntArray(bitmap.width * bitmap.height).also { bitmap.getPixels(it, 0, bitmap.width, 0, 0, bitmap.width, bitmap.height) }).also { bitmap.recycle() }
    }

    private fun isNear(one: Int, other: Int, room: Int) = (0..16 step 8).all { abs((one shr it and 255) - (other shr it and 255)) <= room }

    private fun blank(width: Int, height: Int, color: Int) = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888).apply { eraseColor(color) }

    /** Something with sharp edges everywhere, as a page with a password has. */
    private fun letters(width: Int, height: Int) = blank(width, height, Color.WHITE).also { bitmap ->
        for (y in 0 until height) for (x in 0 until width) if ((x / 3 + y / 5) % 3 == 0) bitmap.setPixel(x, y, 0xff102030.toInt())
    }

    private var count = 0

    private fun png(bitmap: Bitmap) = File(folder.root, "photo-${count++}.png").also { file -> file.outputStream().use { bitmap.compress(Bitmap.CompressFormat.PNG, 100, it) } }

    private fun photo(width: Int, height: Int) = File(folder.root, "photo-${count++}.jpg").also { file ->
        val bitmap = blank(width, height, Color.WHITE)
        val shader = LinearGradient(0f, 0f, width.toFloat(), height.toFloat(), 0xff305070.toInt(), 0xffd0b090.toInt(), Shader.TileMode.CLAMP)
        Canvas(bitmap).drawPaint(Paint().apply { this.shader = shader })
        file.outputStream().use { bitmap.compress(Bitmap.CompressFormat.JPEG, 95, it) }
    }

    /** What a camera writes beside its picture: how it was held, where that was, and a small preview. */
    private fun withNotes(jpeg: ByteArray, turn: Int, preview: String): ByteArray {
        val note = ByteArrayOutputStream()
        DataOutputStream(note).run {
            writeBytes("Exif\u0000\u0000MM")
            writeShort(42)
            writeInt(8)
            writeShort(2)
            for ((tag, value) in listOf(0x0112 to (turn shl 16), 0x8825 to 38)) {
                writeShort(tag)
                writeShort(if (tag == 0x0112) 3 else 4)
                writeInt(1)
                writeInt(value)
            }
            writeInt(0)
            // The list for the place: the letters N and E, and behind it what other programs write as words.
            writeShort(1)
            writeShort(1)
            writeShort(2)
            writeInt(2)
            writeBytes("N\u0000\u0000\u0000")
            writeInt(0)
            writeBytes("GPS +1.5, +2.5 $preview")
        }
        val out = ByteArrayOutputStream()
        out.write(jpeg, 0, 2)
        DataOutputStream(out).run {
            writeShort(0xffe1)
            writeShort(note.size() + 2)
            write(note.toByteArray())
        }
        out.write(jpeg, 2, jpeg.size - 2)
        return out.toByteArray()
    }

    private companion object {
        const val BIG = 8L shl 30
    }
}

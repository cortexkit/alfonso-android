package io.cortexkit.alfonso.bridge

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** The finished picture of a Fonso. Whatever isn't a whole one is no picture, and never an exception. */
class FaceFileTest {
    private fun file(edge: Int, colors: ByteArray) = "FACE".toByteArray() + byteArrayOf(edge.toByte(), (edge shr 8).toByte(), 0, 0) + colors

    @Test
    fun `a whole picture has its colors as they are`() {
        val colors = ByteArray(2 * 2 * 4) { it.toByte() }
        val face = faceOf(file(2, colors))!!
        assertEquals(2, face.edge)
        assertArrayEquals(colors, ByteArray(face.colors.remaining()).also(face.colors::get))
        assertEquals(300, faceOf(file(300, ByteArray(300 * 300 * 4)))!!.edge)
    }

    @Test
    fun `what was cut off, damaged or is something else is no picture`() {
        val good = file(2, ByteArray(16))
        fun with(place: Int, byte: Byte) = good.copyOf().also { it[place] = byte }
        val bad = listOf(
            ByteArray(0), good.copyOf(7), good.copyOf(good.size - 1), good + 0, with(0, 'f'.code.toByte()), with(4, 3), with(4, 0),
            // A negative length, and one whose square is larger than any number here.
            with(7, -1), with(6, 1),
        )
        bad.forEachIndexed { at, bytes -> assertNull("$at", faceOf(bytes)) }
    }
}

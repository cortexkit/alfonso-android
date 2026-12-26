package io.cortexkit.alfonso.exchange

import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.Rgb
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** What stands in Android's share sheet for a Fonso. */
class ShortcutLookTest {
    @get:Rule val folder = TemporaryFolder()

    private val yellow = 0xFFFFC83D.toInt()

    /** The core writes these files in a format of its own. For Android's reader they are no pictures, and then every Fonso would be only a color. */
    @Test
    fun `the Fonso's finished picture is in it`() {
        val colors = ByteArray(2 * 2 * 4) { it.toByte() }
        folder.newFile("ada").writeBytes("FACE".toByteArray() + byteArrayOf(2, 0, 0, 0) + colors)
        val look = lookOf(Face("ada", Rgb(0xFFC83D)), folder.root)
        assertEquals(yellow, look.color)
        val fonso = checkNotNull(look.fonso) { "there's only the color" }
        assertEquals(2, fonso.edge)
        assertArrayEquals(colors, ByteArray(fonso.colors.remaining()).also(fonso.colors::get))
    }

    @Test
    fun `without a picture there's the color, and without a color grey`() {
        assertNull("Android has deleted it", lookOf(Face("ada", null), folder.root).fonso)
        assertEquals(yellow, lookOf(Face(null, Rgb(0xFFC83D)), folder.root).color)
        assertEquals(0xFFCCCCCC.toInt(), lookOf(Face(null, null), folder.root).color)
    }
}

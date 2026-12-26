package io.cortexkit.alfonso.drawing

import java.io.File
import java.util.concurrent.Executor
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class LargeDrawingsTest {
    @get:Rule
    val folder = TemporaryFolder()
    private val waits = ArrayList<Runnable>()
    private val large by lazy { LargeDrawings({ File(folder.root, "drawings") }, Executor { waits += it }) }

    private fun works() {
        while (waits.isNotEmpty()) waits.removeAt(0).run()
    }

    @Test
    fun `only the newest one is written, and it goes with its page`() {
        var made = 0
        for (number in 1..5) large.write("one") { byteArrayOf(number.toByte()).also { made++ } }
        assertEquals("nothing on the main thread", 0, made)
        works()
        assertEquals(1, made)
        assertArrayEquals(byteArrayOf(5), large.read("one"))
        assertEquals(listOf("one"), File(folder.root, "drawings").list()!!.toList())
        large.write("one") { byteArrayOf(6) }
        large.delete("one")
        works()
        assertNull(large.read("one"))
    }

    @Test
    fun `a new board takes away what an old one has left`() {
        large.write("one") { byteArrayOf(1) }
        large.deleteAll()
        works()
        assertNull(large.read("one"))
    }

    @Test
    fun `a full storage loses nothing that was there`() {
        File(folder.root, "drawings").writeText("a file in the place of the folder")
        large.write("one") { byteArrayOf(1) }
        works()
        assertNull(large.read("one"))
    }
}

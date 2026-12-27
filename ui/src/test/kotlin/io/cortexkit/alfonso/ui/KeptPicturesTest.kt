package io.cortexkit.alfonso.ui

import androidx.compose.runtime.State
import androidx.compose.ui.graphics.ImageBitmap
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Test

class KeptPicturesTest : ScreenTest() {
    /** Room for three pictures of [come]. */
    private val pictures = KeptPictures<Int>(3 * 400)

    /** The reads that have begun, each with whom to tell. */
    private val reads = ArrayList<Pair<Int, (ImageBitmap?) -> Unit>>()

    private fun ask(key: Int): State<ImageBitmap?> = pictures.picture(key) { then -> reads += key to then }

    private fun come(key: Int) = reads.first { it.first == key }.also(reads::remove).second(ImageBitmap(10, 10))

    @Test
    fun `no more stay than there is room for`() {
        // Somebody holds all of them, as on a long page.
        val held = List(8) { ask(it) }
        assertEquals("nothing has come yet", 8, pictures.bytes)
        repeat(8, ::come)
        assertEquals(1200, pictures.bytes)
        assertEquals("one that is held isn't read again", held, List(8) { ask(it) })
        assertEquals(0, reads.size)
        assertEquals(1200, pictures.bytes)
    }

    @Test
    fun `nothing is left when all of them are forgotten`() {
        val seen = ask(1)
        come(1)
        val late = ask(2)
        pictures.forget()
        assertEquals(0, pictures.bytes)
        come(2)
        assertEquals("one that comes afterwards doesn't stay", 0, pictures.bytes)
        assertNotNull(late.value)
        assertNotSame(seen, ask(1))
        assertNotSame(late, ask(2))
    }

    @Test
    fun `one that couldn't be read is read again for the next who asks`() {
        val first = ask(1)
        assertSame(first, ask(1))
        reads.removeAt(0).second(null)
        assertEquals(listOf(null, 0), listOf(first.value, pictures.bytes))
        val second = ask(1)
        assertNotSame(first, second)
        come(1)
        assertNull(first.value)
        assertNotNull(second.value)
    }
}

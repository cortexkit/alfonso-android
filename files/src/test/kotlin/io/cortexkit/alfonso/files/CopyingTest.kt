package io.cortexkit.alfonso.files

import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import java.security.MessageDigest
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.random.Random

class CopyingTest {
    private val content = Random(1).nextBytes(3 * PIECE + 17)

    /** Gives at most [most] bytes at once, as a slow app does. */
    private class Slow(content: ByteArray, private val most: Int) : ByteArrayInputStream(content) {
        override fun read(into: ByteArray, offset: Int, count: Int) = super.read(into, offset, minOf(count, most))
    }

    @Test
    fun oneRunFindsSizeDigestAndFirstBytes() {
        val digest = MessageDigest.getInstance("SHA-256").digest(content).toHex()
        for (most in listOf(7, 1_000, PIECE)) {
            val out = ByteArrayOutputStream()
            val copied = copy(Slow(content, most), out, Long.MAX_VALUE) {}
            assertArrayEquals(content, out.toByteArray())
            assertEquals(content.size.toLong(), copied.size)
            assertEquals(digest, copied.sha256)
            assertArrayEquals(content.copyOf(FIRST_BYTES), copied.first)
        }
    }

    @Test
    fun anEmptyFileIsAFile() {
        val copied = copy(ByteArrayInputStream(ByteArray(0)), ByteArrayOutputStream(), 10) {}
        assertEquals(0L, copied.size)
        assertEquals(0, copied.first.size)
        assertEquals("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855", copied.sha256)
    }

    /** Were it read as a whole, this one wouldn't fit into the memory of the test. */
    @Test
    fun aLargeFileComesInPiecesOf64Kilobytes() {
        val size = 20L * 1024 * 1024 * 1024 / 8
        var left = size
        var largest = 0
        val pieces = mutableSetOf<ByteArray>()
        val from = object : InputStream() {
            override fun read() = throw AssertionError("one byte at a time")
            override fun read(into: ByteArray, offset: Int, count: Int): Int {
                pieces += into
                if (left == 0L) return -1
                return minOf(count.toLong(), left).toInt().also { left -= it }
            }
        }
        val to = object : OutputStream() {
            override fun write(byte: Int) = throw AssertionError("one byte at a time")
            override fun write(bytes: ByteArray, offset: Int, count: Int) {
                largest = maxOf(largest, count)
            }
        }
        assertEquals(size, copy(from, to, Long.MAX_VALUE) {}.size)
        assertEquals(64 * 1024, largest)
        assertEquals("the same piece of memory each time", 1, pieces.size)
    }

    @Test
    fun theLimitEndsItWithoutWritingMore() {
        val out = ByteArrayOutputStream()
        assertThrows(TooLargeException::class.java) { copy(ByteArrayInputStream(content), out, content.size - 1L) {} }
        assertTrue(out.size() < content.size)
        assertEquals(content.size.toLong(), copy(ByteArrayInputStream(content), out, content.size.toLong()) {}.size)
    }

    @Test
    fun whoFailedIsToldApart() {
        val broken = object : InputStream() {
            override fun read() = throw IOException()
            override fun read(into: ByteArray, offset: Int, count: Int) = throw IOException()
        }
        assertThrows(VanishedException::class.java) { copy(broken, ByteArrayOutputStream(), 10) {} }

        val full = object : OutputStream() {
            override fun write(byte: Int) = throw IOException("full")
        }
        val error = assertThrows(IOException::class.java) { copy(ByteArrayInputStream(content), full, Long.MAX_VALUE) {} }
        assertEquals("full", error.message)
    }

    @Test
    fun itCanBeEndedBetweenTwoPieces() {
        var pieces = 0
        assertThrows(IllegalStateException::class.java) {
            copy(ByteArrayInputStream(content), ByteArrayOutputStream(), Long.MAX_VALUE) { check(pieces++ < 2) }
        }
        assertEquals(3, pieces)
    }
}

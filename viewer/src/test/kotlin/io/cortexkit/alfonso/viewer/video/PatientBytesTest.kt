package io.cortexkit.alfonso.viewer.video

import java.io.IOException
import java.util.concurrent.CompletableFuture
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicLong
import kotlin.random.Random
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class PatientBytesTest {
    private val content = Random(1).nextBytes(300_000)
    private val now = AtomicLong(1_000)
    private val failures = AtomicInteger()

    private fun patient(length: Long = content.size.toLong(), bytes: VideoBytes) = PatientBytes(bytes, length, now::get, failures::incrementAndGet)

    /** Gives fewer bytes than it's asked for, as a file on its way does. */
    private val file = VideoBytes { into, at ->
        if (at >= content.size) return@VideoBytes -1
        val count = minOf(into.size, content.size - at.toInt(), 7_000)
        System.arraycopy(content, at.toInt(), into, 0, count)
        count
    }

    private fun PatientBytes.readLater(at: Long, size: Int): CompletableFuture<Int> = CompletableFuture.supplyAsync { read(at, ByteArray(size), 0, size) }

    private fun waitUntil(condition: () -> Boolean) {
        val end = System.nanoTime() + TimeUnit.SECONDS.toNanos(20)
        while (!condition()) {
            assertTrue(System.nanoTime() < end)
            Thread.sleep(1)
        }
    }

    @Test
    fun everyByteComesToItsPlace() {
        for (length in listOf(content.size.toLong(), -1L)) {
            val patient = patient(length, file)
            for (size in listOf(1, 6_999, 65_536, 200_000)) for (at in listOf(0, 1, 123_456)) {
                val into = ByteArray(size + 10)
                val expected = minOf(size, content.size - at)
                assertEquals(expected, patient.read(at.toLong(), into, 10, size))
                assertArrayEquals(content.copyOfRange(at, at + expected), into.copyOfRange(10, 10 + expected))
            }
            assertEquals("behind the end", -1, patient.read(content.size.toLong(), ByteArray(5), 0, 5))
            assertEquals("across the end", 3, patient.read(content.size - 3L, ByteArray(5), 0, 5))
            patient.abandon()
        }
        assertEquals(0, failures.get())
    }

    @Test
    fun abandoningFreesThePlayerWhateverTheBytesDo() {
        val stubborn = CountDownLatch(1)
        val patient = patient { _, _ ->
            // Doesn't hear of being interrupted, as a call into Rust doesn't.
            while (stubborn.count > 0) try {
                stubborn.await()
            } catch (_: InterruptedException) {
            }
            5
        }
        val reading = patient.readLater(0, 100)
        waitUntil { patient.waitsFor() > 0 }
        patient.abandon()
        assertEquals(-1, reading.get(20, TimeUnit.SECONDS))
        assertEquals("from now on nothing is asked for", -1, patient.read(0, ByteArray(5), 0, 5))
        assertEquals("to be given up is no failure", 0, failures.get())
        stubborn.countDown()
    }

    @Test
    fun bytesThatWillNeverComeAreToldBeforeThePlayerHearsOfIt() {
        val toldFirst = CompletableFuture<Boolean>()
        var reading: CompletableFuture<Int>? = null
        val asked = CountDownLatch(1)
        val patient = PatientBytes({ _, _ -> asked.await(); throw IOException() }, 100, now::get) { toldFirst.complete(!reading!!.isDone) }
        reading = patient.readLater(0, 10)
        asked.countDown()
        assertTrue(toldFirst.get(20, TimeUnit.SECONDS))
        assertEquals(-1, reading.get(20, TimeUnit.SECONDS))
    }

    @Test
    fun itKnowsForHowLongThePlayerWaits() {
        val come = CountDownLatch(1)
        val patient = patient { into, _ -> come.await(); into.size }
        assertEquals(0, patient.waitsFor())
        now.addAndGet(500)
        assertEquals(500, patient.restsFor())
        val reading = patient.readLater(0, 10)
        waitUntil { patient.waitsFor() > 0 }
        now.addAndGet(6_000)
        assertEquals(6_000, patient.waitsFor())
        assertEquals(0, patient.restsFor())
        come.countDown()
        assertEquals(10, reading.get(20, TimeUnit.SECONDS))
        assertEquals(0, patient.waitsFor())
        patient.abandon()
    }

    @Test
    fun anAnswerOfNothingIsTheEnd() {
        val patient = patient { _, _ -> 0 }
        assertEquals(-1, patient.read(0, ByteArray(5), 0, 5))
        patient.abandon()
    }
}

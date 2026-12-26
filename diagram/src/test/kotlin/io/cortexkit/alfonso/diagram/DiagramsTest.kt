package io.cortexkit.alfonso.diagram

import java.util.concurrent.CountDownLatch
import java.util.concurrent.atomic.AtomicInteger
import kotlin.concurrent.thread
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test

class DiagramsTest {
    /** A diagram without anything in it. */
    private val empty = ByteArray(12)

    private val drawn = mutableListOf<String>()

    /** Counts what is drawn. A source that begins with "no" can't be. */
    private val engine = Engine { source, _, _, _, _ ->
        val text = String(source)
        synchronized(drawn) { drawn += text }
        empty.takeUnless { text.startsWith("no") }
    }

    private fun diagrams(engine: Engine = this.engine, longest: Long = 10_000) = Diagrams({ engine }, { MadeUpWords }, longest)

    @Test
    fun `a finished diagram is kept, and so is that one can't be drawn`() {
        val diagrams = diagrams()
        assertNull(diagrams.kept("a", 300f, false))
        val first = diagrams.draw("a", 300f, false)
        assertNotNull(first)
        assertSame(first, diagrams.draw("a", 300f, false))
        assertSame(first, diagrams.kept("a", 300f, false))
        assertNull(diagrams.draw("no", 300f, false))
        assertNull(diagrams.draw("no", 300f, false))
        assertEquals(listOf("a", "no"), drawn)
        // Another width and the dark colors are other drawings.
        diagrams.draw("a", 301f, false)
        diagrams.draw("a", 300f, true)
        assertEquals(4, drawn.size)
    }

    @Test
    fun `sixteen are kept, and the one that nobody has asked for longest goes first`() {
        val diagrams = diagrams()
        repeat(16) { diagrams.draw("$it", 300f, false) }
        diagrams.kept("0", 300f, false)
        diagrams.draw("16", 300f, false)
        assertNotNull(diagrams.kept("0", 300f, false))
        assertNull(diagrams.kept("1", 300f, false))
        assertEquals(16, (0..16).count { diagrams.kept("$it", 300f, false) != null })
    }

    @Test
    fun `at most eight different ones of a reply are tried`() {
        val sources = listOf("0", "0", "no") + (1..20).map { "$it" } + "0"
        val answers = diagrams().drawReply(sources, 300f, false)
        assertEquals(listOf("0", "no", "1", "2", "3", "4", "5", "6"), drawn)
        assertEquals(sources.size, answers.size)
        assertEquals(sources.map { it in drawn && it != "no" }, answers.map { it != null })
    }

    @Test
    fun `the library is asked for at the first diagram and not before`() {
        var asked = 0
        val diagrams = Diagrams({ engine.also { asked++ } }, { MadeUpWords }, 10_000)
        diagrams.kept("a", 300f, false)
        diagrams.draw("a".repeat(16 * 1024 + 1), 300f, false)
        assertEquals(0, asked)
        diagrams.draw("a", 300f, false)
        assertEquals(1, asked)
    }

    @Test
    fun `a missing library, wrong bytes and a full memory are only diagrams that can't be drawn`() {
        val missing = Diagrams({ throw UnsatisfiedLinkError() }, { MadeUpWords }, 10_000)
        assertNull(missing.draw("a", 300f, false))
        assertNull(diagrams({ _, _, _, _, _ -> ByteArray(3) }).draw("a", 300f, false))
        val full = diagrams({ _, _, _, _, _ -> throw OutOfMemoryError() })
        assertNull(full.draw("a", 300f, false))
        assertNull(full.draw("b", 300f, false))
    }

    @Test
    fun `all are drawn on one thread, one after the other`() {
        val inside = AtomicInteger()
        val threads = mutableSetOf<Thread>()
        val diagrams = diagrams({ _, _, _, _, _ ->
            assertEquals(1, inside.incrementAndGet())
            synchronized(threads) { threads += Thread.currentThread() }
            Thread.sleep(1)
            inside.decrementAndGet()
            empty
        })
        val callers = List(4) { caller -> thread { repeat(10) { assertNotNull(diagrams.draw("$caller $it", 300f, false)) } } }
        callers.forEach { it.join() }
        assertEquals(1, threads.size)
    }

    /** The engine that hangs waits for the test, not for a time. */
    @Test
    fun `one that takes too long is code, isn't tried again, and lets nobody else begin`() {
        val goOn = CountDownLatch(1)
        val slow = Engine { source, width, isDark, longest, words ->
            if (String(source) == "slow") goOn.await()
            engine.draw(source, width, isDark, longest, words)
        }
        val diagrams = diagrams(slow, longest = 50)
        assertNull(diagrams.draw("slow", 300f, false))
        assertNull(diagrams.draw("slow", 300f, false))
        // The thread is still at work.
        assertNull(diagrams.draw("a", 300f, false))
        assertTrue(drawn.isEmpty())
        goOn.countDown()
        // That it couldn't begin isn't remembered.
        assertNotNull(diagrams.draw("a", 300f, false))
        assertNull(diagrams.draw("slow", 300f, false))
        assertEquals(listOf("slow", "a"), drawn)
    }

    @Test
    fun `the engine is told how long it may take`() {
        val times = mutableListOf<Long>()
        val engine = Engine { _, _, _, longest, _ -> empty.also { times += longest } }
        diagrams(engine, longest = 1_234).draw("a", 300f, false)
        assertEquals(listOf(1_234L), times)
    }

    @Test
    fun `whoever is interrupted doesn't wait any longer`() {
        val goOn = CountDownLatch(1)
        val begun = CountDownLatch(1)
        val diagrams = diagrams({ _, _, _, _, _ -> begun.countDown(); goOn.await(); empty })
        var wasInterrupted = false
        val caller = thread {
            try {
                diagrams.draw("a", 300f, false)
            } catch (_: InterruptedException) {
                wasInterrupted = true
            }
        }
        begun.await()
        caller.interrupt()
        caller.join()
        assertTrue(wasInterrupted)
        goOn.countDown()
        assertNotNull(diagrams.draw("b", 300f, false))
    }
}

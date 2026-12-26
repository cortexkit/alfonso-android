package io.cortexkit.alfonso.voice

import java.io.File
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import kotlin.concurrent.thread

/** The same with real threads, where everything comes at the same moment. */
class RecorderThreadsTest {
    @get:Rule val folder = TemporaryFolder()

    private val voice = Executors.newFixedThreadPool(1)
    private val main = Executors.newFixedThreadPool(1)

    @After
    fun end() {
        voice.shutdownNow()
        main.shutdownNow()
    }

    @Test
    fun whoeverComesFirstEachRecordingEndsOnceAndNoTwoRunAtOnce() {
        val microphone = MadeUpMicrophone()
        val quiet = MadeUpQuiet()
        val parts = RecorderParts(microphone, quiet, MadeUpStorage(), isCall = { false }) {
            microphone.said.addAndGet(ROUND_SAMPLES.toLong())
            Thread.yield()
        }
        val recorder = Recorder(parts, voice, main)
        val heard = List(400) { Heard() }
        val files = List(heard.size) { File(folder.root, "$it") }

        for (number in heard.indices step 2) {
            recorder.screenIs(true)
            val go = CountDownLatch(1)
            // Two fingers start at once, and each one's recording is ended by several things at once.
            val people = List(2) { finger ->
                thread {
                    go.await()
                    val running = recorder.start(files[number + finger], heard[number + finger])
                    if (finger == 0) running.stop() else running.discard()
                }
            }
            val others = listOf(thread { go.await(); quiet.take() }, thread { go.await(); recorder.screenIs(false) })
            go.countDown()
            (people + others).forEach(Thread::join)
        }
        // Whatever is told twice stands before the end of these two.
        voice.submit {}.get(60, TimeUnit.SECONDS)
        main.submit {}.get(60, TimeUnit.SECONDS)

        heard.forEachIndexed { number, its ->
            assertEquals("the ends of $number", 1, its.ends.size)
            assertEquals("the file of $number", its.end is RecordingEnd.Kept, files[number].exists())
        }
        assertTrue("some have begun", microphone.opened.get() > 0)
        assertEquals(microphone.opened.get(), microphone.closed.get())
        assertEquals(1, microphone.mostAtOnce.get())
        assertEquals(quiet.asked.get(), quiet.givenBack.get())
    }
}

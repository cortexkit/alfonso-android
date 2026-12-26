package io.cortexkit.alfonso.voice

import java.io.ByteArrayOutputStream
import java.io.File
import java.io.IOException
import java.io.PrintStream
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

private const val SECOND = 20

class RecorderTest {
    @get:Rule val folder = TemporaryFolder()

    private fun phone(name: String = "recording") = MadeUpPhone(File(folder.root, "voice/$name"))

    @Test
    fun theFileCanBeReadAfterEverySingleWriteAndMissesNoMoreThanATenthOfASecond() {
        for (most in listOf(Int.MAX_VALUE, 333)) {
            val phone = phone("up-to-$most")
            val heard = Heard()
            var writes = 0
            var isThere = false
            phone.storage.afterWrite = { file ->
                writes++
                // Between the sound and its header, too.
                val inFile = samplesIn(file)
                if (most == Int.MAX_VALUE) {
                    val missing = phone.microphone.said.get() - inFile
                    assertTrue("$missing samples are missing", missing <= 1_600)
                }
                isThere = true
            }
            phone.microphone.most = most
            phone.saidInRound = if (most == 333) 320 else ROUND_SAMPLES
            lateinit var running: Running
            phone.inRound = { round ->
                if (isThere) {
                    assertTrue(phone.microphone.said.get() - samplesIn(phone.file) <= 1_600)
                    assertEquals("the header names all of it", samplesIn(phone.file), samplesNamedIn(phone.file))
                }
                if (round == 2 * SECOND) running.stop()
            }
            running = phone.recorder.start(phone.file, heard)
            phone.goOn()

            assertEquals(RecordingEnd.Kept(Why.Asked), heard.end)
            assertEquals("everything until the stop", phone.microphone.said.get(), samplesIn(phone.file))
            assertTrue(writes > 2 * 2 * SECOND)
        }
    }

    /** What ends a recording from outside or inside, and what the caller hears of it. */
    private class Ending(val name: String, val end: RecordingEnd, val prepare: MadeUpPhone.(() -> Running) -> Unit)

    private fun inTheMiddle(name: String, why: Why, happens: MadeUpPhone.() -> Unit) =
        Ending(name, RecordingEnd.Kept(why)) { _ -> inRound = { if (it == SECOND) happens() } }

    private val failure = "a message with /data/user/0/a-name"

    private val endings = listOf(
        Ending("stopped", RecordingEnd.Kept(Why.Asked)) { running -> inRound = { if (it == SECOND) running().stop() } },
        Ending("thrown away", RecordingEnd.Discarded) { running -> inRound = { if (it == SECOND) running().discard() } },
        Ending("stopped, then thrown away", RecordingEnd.Discarded) { running ->
            inRound = { if (it == SECOND) { running().stop(); running().discard() } }
        },
        Ending("thrown away before it began", RecordingEnd.Discarded) { running -> microphone.onOpen = { running().discard() } },
        inTheMiddle("the app leaves", Why.LeftScreen) { recorder.screenIs(false) },
        inTheMiddle("another app has the microphone", Why.MicrophoneTaken) { microphone.isSilenced = true },
        inTheMiddle("another app wants to be heard", Why.SoundTaken) { quiet.take() },
        inTheMiddle("somebody calls", Why.Call) { quiet.take(); isCall = true },
        inTheMiddle("a call takes the microphone", Why.Call) { isCall = true; microphone.isSilenced = true },
        inTheMiddle("no spare room", Why.StorageFull) { storage.hasSpare = false },
        inTheMiddle("no room at all", Why.StorageFull) { storage.room = 7 },
        inTheMiddle("the microphone breaks", Why.MicrophoneFails) { microphone.onRead = { throw Hindrance(Why.MicrophoneFails) } },
        inTheMiddle("the microphone hangs", Why.MicrophoneFails) { saidInRound = 0 },
        inTheMiddle("a fault of ours", Why.Other("java.lang.IllegalStateException")) {
            microphone.onRead = { throw IllegalStateException(failure) }
        },
        inTheMiddle("the storage breaks", Why.Other("java.io.IOException")) { storage.afterWrite = { throw IOException(failure) } },
        inTheMiddle("not even an exception", Why.Other("java.lang.OutOfMemoryError")) {
            microphone.onRead = { throw OutOfMemoryError(failure) }
        },
        inTheMiddle("closing fails", Why.LeftScreen) {
            microphone.onClose = { throw IllegalStateException(failure) }
            recorder.screenIs(false)
        },
        inTheMiddle("everything at once, and the first counts", Why.LeftScreen) {
            recorder.screenIs(false)
            quiet.take()
            microphone.isSilenced = true
            storage.room = 0
            microphone.onRead = { throw IllegalStateException(failure) }
        },
        Ending("ten minutes", RecordingEnd.Kept(Why.TimeIsUp)) {},
        Ending("not allowed", RecordingEnd.NotBegun(Why.NotAllowed)) { microphone.onOpen = { throw Hindrance(Why.NotAllowed) } },
        Ending("no room from the start", RecordingEnd.NotBegun(Why.StorageFull)) { storage.hasSpare = false },
        Ending("the file can't be made", RecordingEnd.NotBegun(Why.Other("java.io.IOException"))) {
            storage.onCreate = { throw IOException(failure) }
        },
        Ending("a call from the start", RecordingEnd.NotBegun(Why.Call)) { microphone.isSilenced = true; isCall = true },
        Ending("the microphone never gives anything", RecordingEnd.NotBegun(Why.MicrophoneFails)) { saidInRound = 0 },
        Ending("the app has left before it began", RecordingEnd.NotBegun(Why.LeftScreen)) {
            microphone.onOpen = { recorder.screenIs(false) }
        },
    )

    private fun go(number: Int, ending: Ending): Pair<MadeUpPhone, Heard> {
        val phone = phone("$number")
        val heard = Heard(phone)
        lateinit var running: Running
        ending.prepare(phone) { running }
        running = phone.recorder.start(phone.file, heard)
        phone.goOn()
        // Whatever comes too late changes nothing.
        phone.quiet.take()
        phone.recorder.screenIs(false)
        running.stop()
        running.discard()
        phone.goOn()
        return phone to heard
    }

    @Test
    fun whateverEndsItTheMicrophoneIsReleasedOnceAndTheEndIsToldOnce() = endings.forEachIndexed { number, ending ->
        val (phone, heard) = go(number, ending)

        assertEquals("${ending.name}: the ends", listOf(ending.end), heard.ends.toList())
        assertEquals("${ending.name}: values after the end", 0, heard.levelsAfterEnd)
        val microphone = phone.microphone
        assertEquals("${ending.name}: released", microphone.opened.get(), microphone.closed.get())
        assertTrue("${ending.name}: opened", microphone.opened.get() <= 1)
        assertEquals("${ending.name}: others may play again", 1, phone.quiet.asked.get())
        assertEquals("${ending.name}: others may play again", 1, phone.quiet.givenBack.get())
        assertEquals("${ending.name}: the file stays", ending.end is RecordingEnd.Kept, phone.file.exists())
    }

    /** A disturbance that comes back with silence leaves up to a fifth of a second of it at the end, so this looks at the others. */
    @Test
    fun afterAnInterruptionEverythingSaidBeforeIsThere() {
        for ((number, ending) in endings.withIndex()) {
            val why = (ending.end as? RecordingEnd.Kept)?.why ?: continue
            if (why == Why.MicrophoneTaken || ending.name == "a call takes the microphone" || ending.name.startsWith("everything")) continue
            val (phone, _) = go(number, ending)
            val said = if (why == Why.TimeIsUp) 16_000L * 600 else 16_000L
            val missing = said - samplesIn(phone.file)
            assertTrue("${ending.name}: $missing samples are missing", missing <= 1_600)
        }
    }

    @Test
    fun nothingGetsIntoALogAndAnEndNamesNoFile() {
        android.util.Log.lines.clear()
        val (out, err) = System.out to System.err
        val printed = ByteArrayOutputStream()
        val said = mutableListOf<String>()
        try {
            PrintStream(printed, true).let { System.setOut(it); System.setErr(it) }
            endings.forEachIndexed { number, ending -> said += go(number, ending).second.ends.map { it.toString() } }
        } finally {
            System.setOut(out)
            System.setErr(err)
        }
        assertEquals(emptyList<String>(), android.util.Log.lines.toList())
        assertEquals("", printed.toString())
        assertEquals(endings.size, said.size)
        assertFalse(said.any { "a-name" in it || "/" in it })
    }

    @Test
    fun afterAFullStorageTheFileHasOnlyWholeSamplesAndARightHeader() {
        val phone = phone()
        val heard = Heard()
        phone.storage.room = 32_000 + 7
        phone.recorder.start(phone.file, heard)
        phone.goOn()

        assertEquals(RecordingEnd.Kept(Why.StorageFull), heard.end)
        assertEquals(44L + 32_000, phone.file.length())
        assertEquals(16_000L, samplesIn(phone.file))
        assertEquals("the header", 16_000L, samplesNamedIn(phone.file))
    }

    @Test
    fun twoNeverRunAtOnce() {
        val phone = phone()
        val (first, second, third) = List(3) { Heard() }
        val (other, last) = File(folder.root, "other") to File(folder.root, "last")
        lateinit var running: Running
        phone.inRound = { round ->
            if (round == 5) {
                phone.recorder.start(other, second)
                assertEquals("told at once", RecordingEnd.NotBegun(Why.AnotherRuns), second.end)
                assertTrue(first.ends.isEmpty())
            }
            if (round == SECOND) {
                running.stop()
                // The first one still has to write its end, so this one waits for it.
                phone.recorder.start(last, third).also { running = it }
                phone.inRound = { running.stop() }
            }
        }
        running = phone.recorder.start(phone.file, first)
        phone.goOn()

        assertEquals(RecordingEnd.Kept(Why.Asked), first.end)
        assertEquals(16_000L, samplesIn(phone.file))
        assertEquals(RecordingEnd.Kept(Why.Asked), third.end)
        assertEquals(800L, samplesIn(last))
        assertFalse(other.exists())
        assertEquals(2, phone.microphone.opened.get())
        assertEquals(1, phone.microphone.mostAtOnce.get())
    }

    @Test
    fun nothingBeginsWhileTheAppIsNotOnTheScreen() {
        val phone = phone()
        phone.recorder.screenIs(false)
        val heard = Heard()
        phone.recorder.start(phone.file, heard)
        phone.goOn()
        assertEquals(RecordingEnd.NotBegun(Why.LeftScreen), heard.end)
        assertEquals(0, phone.microphone.opened.get())

        phone.recorder.screenIs(true)
        val next = Heard()
        phone.recorder.start(phone.file, next)
        phone.goOn()
        assertEquals(RecordingEnd.Kept(Why.TimeIsUp), next.end)
    }

    @Test
    fun aFileThatIsThereAlreadyIsNeverTouched() {
        val phone = phone()
        phone.file.parentFile!!.mkdirs()
        phone.file.writeText("said yesterday")
        val heard = Heard()
        phone.recorder.start(phone.file, heard)
        phone.goOn()
        assertEquals(RecordingEnd.NotBegun(Why.FileExists), heard.end)
        assertEquals("said yesterday", phone.file.readText())
        assertEquals(1, phone.microphone.closed.get())
    }

    /** The caller has stopped it and reads the file next, so it has to be there. */
    @Test
    fun aStopBeforeTheMicrophoneIsOnLeavesAFileWithoutSound() {
        val phone = phone()
        val heard = Heard()
        phone.recorder.start(phone.file, heard).stop()
        phone.goOn()
        assertEquals(RecordingEnd.Kept(Why.Asked), heard.end)
        assertEquals(0L, samplesIn(phone.file))
        assertEquals(0, phone.microphone.opened.get())
    }

    @Test
    fun tenMinutesAreExactlyTenMinutes() {
        val phone = phone()
        val heard = Heard()
        phone.saidInRound = 777
        phone.recorder.start(phone.file, heard)
        phone.goOn()
        assertEquals(RecordingEnd.Kept(Why.TimeIsUp), heard.end)
        assertEquals(44L + 600 * 32_000, phone.file.length())
        assertEquals(6_000, heard.levels.size)
    }

    /** The recorder is busy with the end of the file at that moment, and has decided already that it stays. */
    @Test
    fun whoeverHearsThatItIsDiscardedFindsNoFile() {
        val phone = phone()
        val heard = Heard()
        lateinit var running: Running
        phone.inRound = { if (it == SECOND) running.stop() }
        phone.storage.onSync = { running.discard() }
        running = phone.recorder.start(phone.file, heard)
        phone.goOn()
        assertEquals(RecordingEnd.Discarded, heard.end)
        assertFalse(phone.file.exists())
    }

    /** The microphone keeps what is said while the storage is slow, and all of it comes in one go. */
    @Test
    fun aSlowStorageLosesNothing() {
        val phone = phone()
        val heard = Heard()
        lateinit var running: Running
        phone.inRound = { round ->
            if (round == 3) phone.microphone.said.addAndGet(3 * 16_000L + 11)
            if (round == 11) running.stop()
        }
        running = phone.recorder.start(phone.file, heard)
        phone.goOn()
        assertEquals(11 * 800L + 3 * 16_000 + 11, samplesIn(phone.file))
        assertEquals("one value for each tenth of a second", 35, heard.levels.size)
    }

    /** Android can say so for a moment while a recording begins. */
    @Test
    fun aShortSilenceEndsNothing() {
        val phone = phone()
        val heard = Heard()
        lateinit var running: Running
        phone.microphone.isSilenced = true
        phone.inRound = { round ->
            if (round == 3) phone.microphone.isSilenced = false
            if (round == SECOND) running.stop()
        }
        running = phone.recorder.start(phone.file, heard)
        phone.goOn()
        assertEquals(RecordingEnd.Kept(Why.Asked), heard.end)
        assertEquals(44L + 32_000, phone.file.length())
    }
}

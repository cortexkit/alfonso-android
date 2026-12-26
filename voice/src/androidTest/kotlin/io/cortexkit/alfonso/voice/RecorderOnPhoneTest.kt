package io.cortexkit.alfonso.voice

import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioManager
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.Process
import android.os.SystemClock
import androidx.test.ext.junit.runners.AndroidJUnit4
import java.io.File
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.util.UUID
import java.util.concurrent.CopyOnWriteArrayList
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

class Told : Recorder.Listener {
    val levels = CopyOnWriteArrayList<Float>()
    val ends = CopyOnWriteArrayList<RecordingEnd>()

    override fun onLevel(level: Float) {
        levels += level
    }

    override fun onEnd(end: RecordingEnd) {
        ends += end
    }
}

/** With the real microphone. What it hears doesn't matter, and a simulated phone may hear nothing. */
@RunWith(AndroidJUnit4::class)
class RecorderOnPhoneTest {
    private val audio = context.getSystemService(AudioManager::class.java)
    private val file = File(context.filesDir, "voice/${UUID.randomUUID()}")
    private val told = Told()

    @Before
    fun begin() {
        giveTheMicrophone()
        openPage()
    }

    @After
    fun end() {
        switchTheMicrophone("allow")
        File(context.filesDir, "voice").deleteRecursively()
    }

    private fun record(): Running {
        val running = recorder.start(file, told)
        waitUntil("a second of sound, but it says ${told.ends}") { told.levels.size >= 10 || told.ends.isNotEmpty() }
        assertEquals(emptyList<RecordingEnd>(), told.ends)
        return running
    }

    private fun waitForTheEnd(): RecordingEnd {
        waitUntil("the end") { told.ends.isNotEmpty() }
        // Time for a second one, which must not come.
        SystemClock.sleep(300)
        waitUntil("the microphone is free") { audio.activeRecordingConfigurations.isEmpty() }
        return told.ends.single()
    }

    /** Checks the header, and returns how many bytes of sound it names. */
    private fun soundIn(file: File): Int {
        val bytes = ByteBuffer.wrap(file.readBytes()).order(ByteOrder.LITTLE_ENDIAN)
        assertEquals("RIFF", String(bytes.array(), 0, 4))
        assertEquals(16_000, bytes.getInt(24))
        assertEquals(36 + bytes.getInt(40), bytes.getInt(4))
        return bytes.getInt(40)
    }

    @Test
    fun aRecordingFromTheBeginningToTheEnd() {
        val from = SystemClock.elapsedRealtime()
        val running = record()
        assertEquals(1, audio.activeRecordingConfigurations.size)
        assertEquals(16_000, audio.activeRecordingConfigurations.single().clientFormat.sampleRate)
        val second = Told()
        recorder.start(File(file.path + "-2"), second)
        waitUntil("the second one is told") { second.ends.isNotEmpty() }
        assertEquals(RecordingEnd.NotBegun(Why.AnotherRuns), second.ends.single())
        assertEquals("the first one goes on", emptyList<RecordingEnd>(), told.ends)
        SystemClock.sleep(600)
        running.stop()
        assertEquals(RecordingEnd.Kept(Why.Asked), waitForTheEnd())
        val sound = soundIn(file)
        assertEquals(file.length(), 44L + sound)
        assertTrue("$sound bytes", sound >= 32_000 && sound / 32 <= SystemClock.elapsedRealtime() - from)
        assertFalse(File(file.path + "-2").exists())
        assertFalse("the name is in the log", file.name in shell("logcat -d --pid=${Process.myPid()}"))
    }

    @Test
    fun leavingTheScreenEndsIt() {
        record()
        pressHome()
        assertEquals(RecordingEnd.Kept(Why.LeftScreen), waitForTheEnd())
        assertTrue(soundIn(file) >= 32_000)
        // From the back, nothing begins.
        val second = Told()
        recorder.start(File(file.path + "-2"), second)
        waitUntil("an answer") { second.ends.isNotEmpty() }
        assertEquals(RecordingEnd.NotBegun(Why.LeftScreen), second.ends.single())
    }

    @Test
    fun othersArePutOnHoldAndCanEndIt() {
        val changes = CopyOnWriteArrayList<Int>()
        fun asking(gain: Int) = AudioFocusRequest.Builder(gain)
            .setAudioAttributes(AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_MEDIA).build())
            .setOnAudioFocusChangeListener({ changes += it }, Handler(Looper.getMainLooper()))
            .build()

        val music = asking(AudioManager.AUDIOFOCUS_GAIN)
        assertEquals(AudioManager.AUDIOFOCUS_REQUEST_GRANTED, audio.requestAudioFocus(music))
        val another = asking(AudioManager.AUDIOFOCUS_GAIN_TRANSIENT)
        try {
            record()
            assertEquals("music pauses", listOf(AudioManager.AUDIOFOCUS_LOSS_TRANSIENT), changes)
            audio.requestAudioFocus(another)
            assertEquals(RecordingEnd.Kept(Why.SoundTaken), waitForTheEnd())
            audio.abandonAudioFocusRequest(another)
            waitUntil("music goes on") { changes.lastOrNull() == AudioManager.AUDIOFOCUS_GAIN }
        } finally {
            audio.abandonAudioFocusRequest(another)
            audio.abandonAudioFocusRequest(music)
        }
    }

    /** Android gives silence in place of the sound then, as it does when another app takes the microphone. */
    @Test
    fun aMicrophoneThatIsTakenAwayEndsIt() {
        // Before Android 12, taking the right away in the middle silences nothing.
        assumeTrue(Build.VERSION.SDK_INT >= Build.VERSION_CODES.S)
        record()
        switchTheMicrophone("ignore")
        val end = waitForTheEnd()
        // When the simulated microphone gave nothing but zeros, nothing was recorded at all.
        assertTrue("$end", end == RecordingEnd.Kept(Why.MicrophoneTaken) || end == RecordingEnd.NotBegun(Why.MicrophoneTaken))
    }

    @Test
    fun theFileOfAnEndedProcessIsThereAndCanBeRead() {
        val other = context.contentResolver.acquireUnstableContentProviderClient(OtherProcess.AUTHORITY)!!
        other.use {
            val process = it.call("record", file.path, null)!!.getInt(OtherProcess.PROCESS)
            assertTrue(process != Process.myPid())
            waitUntil("a second of sound") { file.length() >= 44 + 32_000 }
            val before = file.length()
            Process.killProcess(process)
            waitUntil("the microphone is free") { audio.activeRecordingConfigurations.isEmpty() }
            val sound = soundIn(file)
            assertTrue(file.length() >= before)
            assertTrue("the header names all but the last piece", file.length() - 44 - sound in 0..3_200)
        }
    }
}

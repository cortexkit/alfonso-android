package io.cortexkit.alfonso.viewer

import android.app.UiAutomation
import android.graphics.Color
import android.media.AudioFocusRequest
import android.media.AudioManager
import android.os.Process
import android.os.SystemClock
import android.view.Surface
import android.view.View
import android.view.ViewGroup
import android.widget.ImageButton
import android.widget.SeekBar
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.cortexkit.alfonso.viewer.video.VideoPlace
import io.cortexkit.alfonso.viewer.video.VideoState
import io.cortexkit.alfonso.viewer.video.VideoState.Why
import java.io.File
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

/** So many bytes are enough for the player to start playing, and more than a third of the sample is still missing. */
private const val FIRST_PART = 200_000L

/** The sample is red for ten seconds and then blue, and a whole picture stands in it for each second. */
@RunWith(AndroidJUnit4::class)
class VideoOnPhoneTest {
    private val states get() = ViewerPage.videoStates
    private val view get() = ViewerPage.page!!.video!!
    private val ourselves = Process.myPid()

    @Before
    fun start() {
        openPage()
    }

    @After
    fun tidyUp() {
        instrumentation.uiAutomation.setRotation(UiAutomation.ROTATION_UNFREEZE)
        onMain { view.close() }
        assertEquals("the app is still the same process", ourselves, Process.myPid())
        waitUntil("no thread is left") { Thread.getAllStackTraces().keys.none { it.name == "video" || it.name == "video-bytes" } }
    }

    private fun show(name: String, place: VideoPlace = VideoPlace(), prepare: TestBytes.() -> Unit = {}): TestBytes = show(sample(name), place, prepare)

    private fun show(file: File, place: VideoPlace = VideoPlace(), prepare: TestBytes.() -> Unit = {}): TestBytes {
        val bytes = TestBytes(file).apply(prepare)
        onMain { ViewerPage.page!!.showVideo(bytes, bytes.content.size.toLong(), place) }
        return bytes
    }

    private fun waitFor(state: VideoState, seconds: Int = 60) = waitUntil("$state", seconds, { "$states at ${onMain { view.place }}" }) { onMain { view.state } == state }

    /** Near the edge, where no sign is. */
    private fun color(): String = view.colorAt(0.05f, 0.5f).let {
        when {
            Color.red(it) > 150 && Color.blue(it) < 100 -> "red"
            Color.blue(it) > 150 && Color.red(it) < 100 -> "blue"
            Color.green(it) > 80 && Color.red(it) < 60 -> "green"
            it == Color.BLACK -> "black"
            else -> "#%x".format(it)
        }
    }

    private fun waitForColor(color: String) = waitUntil("the picture is $color", now = { "${color()}, $states at ${onMain { view.place }}" }) { color() == color }

    private val controls get() = view.getChildAt(1) as ViewGroup
    private fun line(): SeekBar = (0 until controls.childCount).map(controls::getChildAt).filterIsInstance<SeekBar>().single()

    /** Ten seconds back, play or pause, ten seconds on. */
    private fun sign(index: Int): ImageButton = (0 until controls.childCount).map(controls::getChildAt).filterIsInstance<ImageButton>()[index]

    /** As a finger does it: down, a few places on the way, up. */
    private fun drag(vararg parts: Float) = onMain {
        val line = line()
        val place = IntArray(2)
        line.getLocationInWindow(place)
        val y = line.height / 2f
        fun x(part: Float) = line.paddingLeft + part * (line.width - line.paddingLeft - line.paddingRight)
        val start = SystemClock.uptimeMillis()
        fun send(action: Int, part: Float) = android.view.MotionEvent.obtain(start, SystemClock.uptimeMillis(), action, x(part), y, 0).let {
            line.dispatchTouchEvent(it)
            it.recycle()
        }
        send(android.view.MotionEvent.ACTION_DOWN, parts.first())
        for (part in parts) send(android.view.MotionEvent.ACTION_MOVE, part)
        send(android.view.MotionEvent.ACTION_UP, parts.last())
    }

    private fun tap() = onMain { sign(1).performClick() }

    // Playing

    @Test
    fun itPlaysStandsAndEnds() {
        for (name in listOf("table-at-end.mp4", "table-at-start.mp4")) {
            show(name)
            assertEquals(VideoState.Loading, onMain { view.state })
            waitFor(VideoState.Playing)
            waitForColor("red")
            assertTrue("the screen stays on", onMain { view.keepScreenOn })
            waitUntil("the time goes on") { onMain { view.place.at } > 700 }
            tap()
            waitFor(VideoState.Standing)
            assertTrue("and may go off", !onMain { view.keepScreenOn })
            SystemClock.sleep(300)
            val at = onMain { view.place }
            SystemClock.sleep(600)
            assertEquals(at, onMain { view.place })
            assertTrue(!at.plays)
            drag(0.7f, 0.95f)
            waitForColor("blue")
            assertEquals("it still stands", VideoState.Standing, onMain { view.state })
            tap()
            waitFor(VideoState.Ended)
            assertTrue("${onMain { view.place }}", onMain { view.place.at } in 19_500..20_600)
            tap()
            waitFor(VideoState.Playing)
            waitForColor("red")
            assertEquals(emptyList<VideoState>(), states.filter { it is VideoState.NotPlayable || it == VideoState.StoppedLoading })
        }
    }

    @Test
    fun tenSecondsBackAndOn() {
        show("table-at-end.mp4", VideoPlace(5_000, plays = false))
        waitFor(VideoState.Standing)
        onMain { sign(2).performClick() }
        waitForColor("blue")
        assertEquals(15_000L, onMain { view.place.at })
        onMain { repeat(2) { sign(0).performClick() } }
        waitForColor("red")
        assertEquals("not before the start", 0L, onMain { view.place.at })
        onMain { repeat(3) { sign(2).performClick() } }
        waitForColor("blue")
        waitUntil("not behind the end, now ${onMain { view.place }}") { onMain { view.place.at } in 19_500..20_600 }
        assertEquals("nothing of it has made it play", emptyList<VideoState>(), states.filter { it == VideoState.Playing })
    }

    @Test
    fun aTapShowsAndHidesTheControls() {
        show("table-at-end.mp4")
        waitFor(VideoState.Playing)
        assertTrue(onMain { view.areControlsShown })
        shellTap(0.5f, 0.2f)
        waitUntil("they are gone") { onMain { !view.areControlsShown } }
        assertEquals("and the video plays on", VideoState.Playing, onMain { view.state })
        assertEquals(View.GONE, onMain { controls.visibility })
        shellTap(0.5f, 0.5f)
        waitUntil("they are back") { onMain { view.areControlsShown } }
        assertEquals("the first tap in the middle only brings them", VideoState.Playing, onMain { view.state })
        shellTap(0.5f, 0.5f)
        waitFor(VideoState.Standing)
        tap()
        waitFor(VideoState.Playing)
        onMain { view.areControlsShown = false }
        drag(0.95f)
        waitFor(VideoState.Ended)
        assertTrue("they come when it has ended", onMain { view.areControlsShown })
    }

    private fun shellTap(across: Float, down: Float) {
        val place = IntArray(2)
        onMain { view.getLocationOnScreen(place) }
        shell("input tap ${place[0] + (view.width * across).toInt()} ${place[1] + (view.height * down).toInt()}")
    }

    @Test
    fun itHasItsShape() {
        show("table-at-end.mp4")
        waitForColor("red")
        val shape = onMain { view.getChildAt(0).run { width / height.toFloat() } }
        assertEquals(16 / 9f, shape, 0.03f)
        // Turned by the file itself.
        show("turned.mp4", VideoPlace(500, plays = false))
        waitFor(VideoState.Standing)
        waitUntil("it stands upright") { onMain { view.getChildAt(0).run { width / height.toFloat() } } < 0.6f }
        waitUntil("it has a picture") { view.colorAt(0.4f, 0.3f).let { Color.green(it) > 80 && Color.red(it) < 60 } }
    }

    @Test
    fun aPlaceInTheMiddleIsShownStanding() {
        show("table-at-end.mp4", VideoPlace(15_000, plays = false))
        waitFor(VideoState.Standing)
        waitForColor("blue")
        assertEquals(VideoPlace(15_000, false), onMain { view.place })
        assertEquals("it never played", emptyList<VideoState>(), states.filter { it == VideoState.Playing })
    }

    // Bytes that are on their way

    @Test
    fun eachPieceComesLate() {
        show("table-at-end.mp4") { delay = 250 }
        waitFor(VideoState.Playing)
        waitForColor("red")
        waitForColor("blue")
        waitFor(VideoState.Ended)
        note("each piece 250 ms late: $states")
    }

    @Test
    fun aHoleAtEachPlace() {
        val size = sample("table-at-start.mp4").length()
        for (tenth in 0..9) {
            val hole = size * tenth / 10
            val bytes = show("table-at-start.mp4") { isThere = { it < hole } }
            waitUntil("the player has come to the hole at $hole, now ${bytes.asked}") { bytes.asked.any { it + 65_536 >= hole } }
            SystemClock.sleep(1_000)
            assertEquals("$states", emptyList<VideoState>(), states.filter { it is VideoState.NotPlayable || it == VideoState.StoppedLoading })
            bytes.isThere = { true }
            waitFor(VideoState.Playing)
            drag(0.97f)
            waitFor(VideoState.Ended)
        }
    }

    @Test
    fun bytesThatDoNotComeAreWaitedFor() {
        val bytes = show("table-at-start.mp4") { isThere = { it < FIRST_PART } }
        waitFor(VideoState.Playing)
        waitFor(VideoState.Waiting)
        val at = onMain { view.place }
        note("waiting at $at: $states")
        assertTrue("the picture stands", color() == "red" || color() == "blue")
        assertTrue("it still wants to play", at.plays)
        bytes.isThere = { true }
        waitFor(VideoState.Playing)
        waitUntil("it goes on") { onMain { view.place.at } > at.at + 500 }
        assertEquals(listOf(VideoState.Loading, VideoState.Playing, VideoState.Waiting, VideoState.Playing), states)
    }

    @Test
    fun bytesThatWillNeverComeEndIt() {
        val bytes = show("table-at-start.mp4") { isThere = { it < FIRST_PART } }
        waitFor(VideoState.Playing)
        bytes.isBroken = true
        waitFor(VideoState.StoppedLoading)
        SystemClock.sleep(1_000)
        assertEquals("and nothing comes after it", VideoState.StoppedLoading, states.last())
        show("table-at-end.mp4") { isThere = { false }; isBroken = true }
        waitFor(VideoState.StoppedLoading)
        show("table-at-end.mp4")
        waitForColor("red")
        onMain { view.stopLoading() }
        waitFor(VideoState.StoppedLoading)
        waitForColor("black")
    }

    @Test
    fun aJumpToTheEndBeforeAnythingIsThere() {
        val bytes = show("table-at-end.mp4") { isThere = { false } }
        waitUntil("it asks for the start") { bytes.asked.isNotEmpty() }
        drag(0.3f, 0.6f, 0.9f)
        SystemClock.sleep(500)
        assertEquals(VideoState.Loading, onMain { view.state })
        bytes.isThere = { true }
        waitForColor("blue")
        assertTrue("${onMain { view.place }}", onMain { view.place.at } >= 17_500)
        waitFor(VideoState.Ended)
    }

    @Test
    fun aJumpOverAHoleDoesNotWaitForIt() {
        val bytes = show("table-at-start.mp4") { isThere = { it < FIRST_PART } }
        waitFor(VideoState.Playing)
        waitUntil("the player waits in the hole") { bytes.asked.last() >= FIRST_PART - 2_048 }
        SystemClock.sleep(500)
        // The end is there, and the middle never comes.
        val end = bytes.content.size * 8 / 10
        bytes.isThere = { it < FIRST_PART || it > end }
        drag(0.5f, 0.92f)
        waitForColor("blue")
        waitFor(VideoState.Ended)
        assertEquals("$states", emptyList<VideoState>(), states.filter { it is VideoState.NotPlayable || it == VideoState.StoppedLoading })
    }

    // What can't be played

    @Test
    fun whatThePhoneCannotPlayHasItsReason() {
        val noVideo = File(context.cacheDir, "text.mp4").apply { writeText("An invented letter.\n".repeat(500)) }
        val found = LinkedHashMap<String, VideoState>()
        for (file in listOf(sample("unknown-picture.mov"), sample("only-sound.mp4"), sample("cut.mp4"), noVideo, File(context.cacheDir, "nothing.mp4").apply { writeText("") })) {
            show(file)
            waitUntil("${file.name} is refused, now $states") { onMain { view.state } is VideoState.NotPlayable }
            found[file.name] = onMain { view.state }
            note("${file.name}: ${onMain { view.state }}")
            assertTrue("${file.name}: $states", VideoState.Playing !in states)
        }
        assertEquals(VideoState.NotPlayable(Why.NoPicture), found["only-sound.mp4"])
        assertEquals(VideoState.NotPlayable(Why.UnknownKind), found["text.mp4"])
    }

    // Sound

    @Test
    fun anotherAppThatWantsTheSoundGetsIt() {
        show("table-at-end.mp4")
        waitFor(VideoState.Playing)
        val audio = context.getSystemService(AudioManager::class.java)
        for (kind in listOf(AudioManager.AUDIOFOCUS_GAIN, AudioManager.AUDIOFOCUS_GAIN_TRANSIENT)) {
            val heard = ArrayList<Int>()
            val other = AudioFocusRequest.Builder(kind).setOnAudioFocusChangeListener({ heard += it }, android.os.Handler(android.os.Looper.getMainLooper())).build()
            assertEquals(AudioManager.AUDIOFOCUS_REQUEST_GRANTED, audio.requestAudioFocus(other))
            waitFor(VideoState.Standing)
            if (kind == AudioManager.AUDIOFOCUS_GAIN_TRANSIENT) audio.abandonAudioFocusRequest(other)
            SystemClock.sleep(1_000)
            assertEquals("it doesn't begin again by itself", VideoState.Standing, onMain { view.state })
            tap()
            waitFor(VideoState.Playing)
            // The other app only pauses, and gets it back when the video stands.
            if (kind == AudioManager.AUDIOFOCUS_GAIN) {
                waitUntil("the other one pauses, heard $heard") { onMain { heard.lastOrNull() } == AudioManager.AUDIOFOCUS_LOSS_TRANSIENT }
                tap()
                waitFor(VideoState.Standing)
                waitUntil("the other one goes on, heard $heard") { onMain { heard.last() } == AudioManager.AUDIOFOCUS_GAIN }
                audio.abandonAudioFocusRequest(other)
                tap()
                waitFor(VideoState.Playing)
            }
        }
    }

    @Test
    fun aVideoThatHasToStandAtOnceHasAPicture() {
        val audio = context.getSystemService(AudioManager::class.java)
        val other = AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN).build()
        repeat(5) { round ->
            show("table-at-end.mp4")
            waitUntil("it begins") { onMain { view.state } == VideoState.Playing }
            SystemClock.sleep(15L * round)
            audio.requestAudioFocus(other)
            waitFor(VideoState.Standing)
            waitForColor("red")
            audio.abandonAudioFocusRequest(other)
        }
    }

    @Test
    fun pulledOutHeadphonesStopIt() {
        // Only the system may say it. A simulated phone lets the shell become the system.
        assumeTrue("uid=0" in shell("su 0 id"))
        show("table-at-end.mp4")
        waitFor(VideoState.Playing)
        shell("su 0 am broadcast -a ${AudioManager.ACTION_AUDIO_BECOMING_NOISY}")
        waitFor(VideoState.Standing)
    }

    // The page

    @Test
    fun turningGoesOnAndLeavingStops() {
        show("table-at-end.mp4")
        waitFor(VideoState.Playing)
        waitUntil("it has played a little") { onMain { view.place.at } > 1_500 }
        for (turn in listOf(Surface.ROTATION_90, Surface.ROTATION_0)) {
            val before = ViewerPage.page
            instrumentation.uiAutomation.setRotation(turn)
            waitUntil("a new page") { ViewerPage.page != before && ViewerPage.page!!.video != null }
            waitFor(VideoState.Playing)
            assertTrue("from where it was: ${onMain { view.place }}", onMain { view.place.at } >= 1_500)
        }
        pressHome()
        waitFor(VideoState.Standing)
        waitUntil("the decoder is free") { Thread.getAllStackTraces().keys.none { it.name == "video-bytes" } }
        openPage()
        SystemClock.sleep(1_000)
        assertEquals("it doesn't begin by itself", VideoState.Standing, onMain { view.state })
        waitForColor("red")
        tap()
        waitFor(VideoState.Playing)
    }

    @Test
    fun openedAndClosedQuickly() {
        repeat(15) { round ->
            show("table-at-end.mp4") { if (round % 3 == 0) isThere = { false } }
            SystemClock.sleep(40L * round)
            onMain { view.close() }
            assertEquals(VideoState.Closed, onMain { view.state })
        }
        show("table-at-end.mp4")
        waitForColor("red")
        assertEquals(View.VISIBLE, onMain { view.getChildAt(0).visibility })
    }

    @Test
    fun aViewThatLeavesItsWindowAndComesBackStands() {
        show("table-at-end.mp4")
        waitFor(VideoState.Playing)
        onMain {
            val view = view
            val around = ViewerPage.page!!.around
            around.removeView(view)
            assertEquals(VideoState.Standing, view.state)
            around.addView(view)
        }
        waitFor(VideoState.Standing)
        waitForColor("red")
    }
}

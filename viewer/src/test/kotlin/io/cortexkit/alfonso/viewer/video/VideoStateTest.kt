package io.cortexkit.alfonso.viewer.video

import io.cortexkit.alfonso.viewer.video.VideoState.Why
import java.util.Locale
import org.junit.Assert.assertEquals
import org.junit.Test

class VideoStateTest {
    private val playing = VideoFacts(isKnown = true, wanted = true)

    @Test
    fun eachStateHasItsFacts() {
        assertEquals(VideoState.Loading, VideoFacts(wanted = true).state)
        assertEquals(VideoState.Loading, VideoFacts(isStarved = true).state)
        assertEquals(VideoState.Playing, playing.state)
        assertEquals(VideoState.Standing, playing.copy(wanted = false).state)
        assertEquals("one that stands doesn't wait", VideoState.Standing, playing.copy(wanted = false, isStarved = true).state)
        assertEquals(VideoState.Waiting, playing.copy(isStarved = true).state)
        assertEquals(VideoState.Ended, playing.copy(wanted = false, hasEnded = true).state)
        val broken = VideoState.NotPlayable(Why.Broken)
        assertEquals("nothing leads out of trouble", broken, playing.copy(trouble = broken, hasEnded = true).state)
    }

    @Test
    fun aPlaceIsReadAsItWasWritten() {
        for (place in listOf(VideoPlace(), VideoPlace(123_456, false))) assertEquals(place, VideoPlace.read(place.written()))
        for (wrong in listOf(null, "", "5", "-5 true", "5 maybe", "5 true 1")) assertEquals(null, VideoPlace.read(wrong))
    }

    @Test
    fun theVideoFitsIntoTheView() {
        assertEquals(720 to 405, fit(1920, 1080, 720, 1640))
        assertEquals(405 to 720, fit(1080, 1920, 1640, 720))
        assertEquals(1 to 1, fit(0, 0, 720, 1640))
        assertEquals(720 to 1, fit(100_000, 1, 720, 1640))
    }

    @Test
    fun timesAreShort() {
        val before = Locale.getDefault()
        Locale.setDefault(Locale.ENGLISH)
        assertEquals(listOf("0:00", "0:09", "1:05", "59:59", "1:02:03"), listOf(999L, 9_999, 65_000, 3_599_999, 3_723_000).map(::clock))
        Locale.setDefault(before)
    }
}

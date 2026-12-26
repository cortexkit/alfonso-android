package io.cortexkit.alfonso.call

import java.nio.ByteBuffer
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Test
import org.webrtc.VideoFrame

/** The two places where something leaves the phone. */
class LeavingTest {
    private var now = 0L
    private val gate = HeldGate { now }

    private fun open() {
        gate.give(ONE)
        gate.set(Order.Gate(ONE, sound = true, picture = true, until = 10_000))
        now += OLD_SOUND
    }

    /** One piece of sound, as WebRTC gives it: the place in the buffer is anywhere. */
    private fun recorded() = ByteBuffer.allocateDirect(960).apply {
        while (hasRemaining()) put(77)
    }

    private fun bytes(buffer: ByteBuffer) = ByteArray(buffer.capacity()).also { all -> buffer.duplicate().apply { clear() }.get(all) }

    @Test
    fun soundIsSilenceWhileTheGateIsShut() {
        val microphone = Microphone(ONE, gate)
        val sound = recorded()
        assertEquals("the time of the sound is passed on", 5L, microphone.onBuffer(sound, 2, 1, 48_000, 960, 5))
        assertArrayEquals(ByteArray(960), bytes(sound))

        open()
        val open = recorded()
        microphone.onBuffer(open, 2, 1, 48_000, 960, 5)
        assertArrayEquals(ByteArray(960) { 77 }, bytes(open))

        now = 10_000
        val late = recorded()
        microphone.onBuffer(late, 2, 1, 48_000, 960, 5)
        assertArrayEquals(ByteArray(960), bytes(late))
    }

    @Test
    fun aShortReadLeavesNothingOldBehindIt() {
        val sound = recorded()
        Microphone(ONE, gate).onBuffer(sound, 2, 1, 48_000, 10, 5)
        assertArrayEquals("WebRTC sends the whole buffer", ByteArray(960), bytes(sound))
    }

    @Test
    fun picturesStayInsideWhileTheGateIsShut() {
        var first = 0
        var shown = 0
        var sent = 0
        val outlet = CameraOutlet(ONE, gate, { now }, onFirst = { first++ }, show = { shown++ }, send = { sent++ })
        fun picture() = outlet.onFrameCaptured(VideoFrame(Nothing(), 0, 0))

        outlet.onCapturerStarted(true)
        assertEquals("an open camera without a picture isn't on", 0, first)
        repeat(3) { picture() }
        assertEquals("said once", 1, first)
        assertEquals("the person sees every one", 3, shown)
        assertEquals(0, sent)

        open()
        picture()
        assertEquals("the first one goes at once", 1, sent)
        repeat(9) {
            now += PICTURE_PAUSE / 10
            picture()
        }
        assertEquals("then one a second", 1, sent)
        now += PICTURE_PAUSE / 10
        picture()
        assertEquals(2, sent)

        now = 10_000
        picture()
        assertEquals("the time of the gate is over", 2, sent)
        assertEquals(1, first)
    }

    private class Nothing : VideoFrame.Buffer {
        override fun getWidth() = 640
        override fun getHeight() = 480
        override fun toI420(): VideoFrame.I420Buffer = throw AssertionError("nobody needs it here")
        override fun retain() = Unit
        override fun release() = Unit
        override fun cropAndScale(x: Int, y: Int, width: Int, height: Int, toWidth: Int, toHeight: Int) = this
    }
}

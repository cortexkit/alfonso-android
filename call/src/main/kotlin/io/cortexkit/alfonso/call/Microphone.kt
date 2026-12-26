package io.cortexkit.alfonso.call

import java.nio.ByteBuffer
import org.webrtc.audio.JavaAudioDeviceModule

/**
 * Stands between the microphone and WebRTC. Every piece of sound, a hundredth of a second long, passes here before anything
 * else gets it, and becomes silence while the gate is shut.
 *
 * WebRTC calls it on the thread that records.
 *
 * @param record puts something else in place of what was recorded, for the tests: a simulated phone hears nothing.
 */
internal class Microphone(
    private val call: CallNumber,
    private val gate: HeldGate,
    private val record: ((ByteBuffer) -> Unit)? = null,
) : JavaAudioDeviceModule.AudioBufferCallback {
    private var silence = ByteArray(0)

    override fun onBuffer(buffer: ByteBuffer, format: Int, channels: Int, rate: Int, bytesRead: Int, capturedAt: Long): Long {
        record?.invoke(buffer)
        if (!gate.letsSound(call)) {
            // The whole buffer and not only what was read: WebRTC sends the whole one.
            val all = buffer.duplicate()
            all.clear()
            if (silence.size != all.capacity()) silence = ByteArray(all.capacity())
            all.put(silence)
        }
        return capturedAt
    }
}

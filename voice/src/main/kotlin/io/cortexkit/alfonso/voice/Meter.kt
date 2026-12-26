package io.cortexkit.alfonso.voice

import kotlin.math.log10

/** Ten values a second. */
private const val SAMPLES_A_VALUE = SAMPLES_A_SECOND / 10

/**
 * How loud a quiet room and a loud voice are, in decibels below the loudest that fits into a sample. Android asks makers to let a
 * tone of 90 dB come out at -22 for this kind of recording. So speech in front of a phone, 60 to 70 dB, lies around -45.
 */
private const val QUIET = -65f
private const val LOUD = -25f

/** Makes the values for the line that moves. However the sound arrives, there is one value for each tenth of a second. */
internal class Meter(private val tell: (Float) -> Unit) {
    private var samples = 0
    private var squares = 0.0

    /** Whether there was anything but perfect silence. A real microphone always hears a little. */
    var hasHeard = false
        private set

    fun hear(sound: ByteArray, count: Int) {
        for (at in 0 until count - 1 step BYTES_A_SAMPLE) {
            val sample = (sound[at + 1].toInt() shl 8) or (sound[at].toInt() and 0xff)
            if (sample != 0) hasHeard = true
            squares += sample.toDouble() * sample
            if (++samples == SAMPLES_A_VALUE) {
                tell(levelOf(squares / samples))
                samples = 0
                squares = 0.0
            }
        }
    }
}

private fun levelOf(power: Double): Float {
    if (power == 0.0) return 0f
    val decibels = (10 * log10(power / (32_768.0 * 32_768.0))).toFloat()
    return ((decibels - QUIET) / (LOUD - QUIET)).coerceIn(0f, 1f)
}

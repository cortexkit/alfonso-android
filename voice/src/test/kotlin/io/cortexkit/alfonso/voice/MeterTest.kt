package io.cortexkit.alfonso.voice

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.math.PI
import kotlin.math.sin

class MeterTest {
    private val levels = mutableListOf<Float>()
    private val meter = Meter(levels::add)

    private fun hear(loudness: Double, samples: Int = 1_600) {
        val sound = ByteArray(samples * 2)
        for (at in 0 until samples) {
            val sample = (loudness * sin(2 * PI * at / 16)).toInt()
            sound[2 * at] = sample.toByte()
            sound[2 * at + 1] = (sample shr 8).toByte()
        }
        meter.hear(sound, sound.size)
    }

    @Test
    fun louderIsHigherAndNothingLeavesTheLine() {
        listOf(0.0, 10.0, 100.0, 300.0, 1_000.0, 2_000.0, 32_767.0).forEach(::hear)
        assertEquals(0f, levels.first())
        assertEquals("a whisper far away", 0f, levels[1])
        assertEquals(1f, levels.last())
        levels.drop(1).dropLast(1).zipWithNext().forEach { (quiet, loud) -> assertTrue("$levels", quiet < loud) }
        // An even tone has the same value whichever way its samples point, so the signs are read rightly.
        assertEquals("a voice in front of the phone", 0.5f, levels[3], 0.1f)
    }

    @Test
    fun thereIsOneValueForEachTenthOfASecondHoweverTheSoundComes() {
        repeat(160) { hear(1_000.0, 7) }
        assertEquals(0, levels.size)
        hear(1_000.0, 480 + 1_600)
        assertEquals(2, levels.size)
    }

    @Test
    fun onlyPerfectSilenceIsNothing() {
        hear(0.0)
        assertFalse(meter.hasHeard)
        hear(1.5)
        assertTrue(meter.hasHeard)
    }
}

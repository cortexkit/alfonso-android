package io.cortexkit.alfonso.voice

import org.junit.Assert.assertEquals
import org.junit.Test

class MicrophonePermissionTest {
    private var refused = false

    /** What the page hears, when it looks each time that Android's two answers have changed. */
    private fun look(given: Boolean, refusedOnce: Boolean, switchedOff: Boolean = false): MicrophonePermission {
        refused = remembersRefusal(given, refusedOnce, refused)
        return permissionOf(given, switchedOff, refusedOnce, refused)
    }

    @Test
    fun refusedTwiceIsForGood() {
        assertEquals(MicrophonePermission.NeverAsked, look(given = false, refusedOnce = false))
        assertEquals(MicrophonePermission.Refused, look(given = false, refusedOnce = true))
        assertEquals(MicrophonePermission.RefusedForGood, look(given = false, refusedOnce = false))
        assertEquals(MicrophonePermission.RefusedForGood, look(given = false, refusedOnce = false))
    }

    @Test
    fun aQuestionThatWasOnlyClosedCanBeAskedAgain() {
        repeat(3) { assertEquals(MicrophonePermission.NeverAsked, look(given = false, refusedOnce = false)) }
    }

    @Test
    fun aGivenPermissionThatIsSwitchedOffElsewhereNeedsTheSettings() {
        assertEquals(MicrophonePermission.RefusedForGood, look(given = true, refusedOnce = false, switchedOff = true))
        assertEquals(MicrophonePermission.Given, look(given = true, refusedOnce = false))
    }

    @Test
    fun whatWasGivenForOnceBeginsAnew() {
        look(given = false, refusedOnce = true)
        assertEquals(MicrophonePermission.Given, look(given = true, refusedOnce = false))
        assertEquals(MicrophonePermission.NeverAsked, look(given = false, refusedOnce = false))
    }
}

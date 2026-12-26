package io.cortexkit.alfonso.scan

import org.junit.Assert.assertEquals
import org.junit.Test

class CameraPermissionTest {
    private var refused = false

    /** What the page hears, when it looks each time that Android's two answers have changed. */
    private fun look(given: Boolean, refusedOnce: Boolean, switchedOff: Boolean = false): CameraPermission {
        refused = remembersRefusal(given, refusedOnce, refused)
        return permissionOf(given, switchedOff, refusedOnce, refused)
    }

    @Test
    fun refusedTwiceIsForGood() {
        assertEquals(CameraPermission.NeverAsked, look(given = false, refusedOnce = false))
        assertEquals(CameraPermission.Refused, look(given = false, refusedOnce = true))
        assertEquals(CameraPermission.RefusedForGood, look(given = false, refusedOnce = false))
        assertEquals(CameraPermission.RefusedForGood, look(given = false, refusedOnce = false))
    }

    @Test
    fun aQuestionThatWasOnlyClosedCanBeAskedAgain() {
        repeat(3) { assertEquals(CameraPermission.NeverAsked, look(given = false, refusedOnce = false)) }
    }

    @Test
    fun aGivenPermissionThatIsSwitchedOffElsewhereNeedsTheSettings() {
        assertEquals(CameraPermission.RefusedForGood, look(given = true, refusedOnce = false, switchedOff = true))
        assertEquals(CameraPermission.Given, look(given = true, refusedOnce = false))
    }

    @Test
    fun whatWasGivenForOnceBeginsAnew() {
        look(given = false, refusedOnce = true)
        assertEquals(CameraPermission.Given, look(given = true, refusedOnce = false))
        assertEquals(CameraPermission.NeverAsked, look(given = false, refusedOnce = false))
    }
}

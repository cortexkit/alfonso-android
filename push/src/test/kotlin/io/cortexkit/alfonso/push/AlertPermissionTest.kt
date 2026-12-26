package io.cortexkit.alfonso.push

import io.cortexkit.alfonso.push.AlertPermission.Allowed
import io.cortexkit.alfonso.push.AlertPermission.NotAsked
import io.cortexkit.alfonso.push.AlertPermission.OnlyInSettings
import org.junit.Assert.assertEquals
import org.junit.Test

/** The way of a person through Android's question, with what Android says at each step. */
class AlertPermissionTest {
    private var decided = false

    private fun look(isAllowed: Boolean = false, refusedOnce: Boolean = false, canBeAsked: Boolean = true): AlertPermission {
        val state = permissionOf(isAllowed, canBeAsked, refusedOnce, decided)
        decided = decided || isAllowed || refusedOnce
        return state
    }

    @Test
    fun `after the second no, only the settings help`() {
        assertEquals(NotAsked, look())
        assertEquals("the question was closed without an answer", NotAsked, look())
        assertEquals(NotAsked, look(refusedOnce = true))
        assertEquals(OnlyInSettings, look())
        assertEquals(Allowed, look(isAllowed = true))
    }

    @Test
    fun `whoever has switched them off in the settings isn't asked again`() {
        assertEquals(Allowed, look(isAllowed = true))
        assertEquals(OnlyInSettings, look())
    }

    @Test
    fun `before Android 13 there's no question`() {
        assertEquals(OnlyInSettings, look(canBeAsked = false))
        assertEquals(Allowed, look(isAllowed = true, canBeAsked = false))
    }
}

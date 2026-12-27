package io.cortexkit.alfonso

import io.cortexkit.alfonso.bridge.features.OpenRecovery
import io.cortexkit.alfonso.navigation.Destination
import org.junit.Assert.assertEquals
import org.junit.Test

class RecoveryWarningsTest {
    @Test
    fun `only leaving a recovery page that showed a warning acknowledges it`() {
        var known = 0
        val warnings = RecoveryWarnings { known++ }
        val page = Destination.Recovery(OpenRecovery.File)
        warnings.navigationChanged(listOf(page))
        warnings.navigationChanged(emptyList())
        assertEquals(0, known)

        warnings.navigationChanged(listOf(page))
        warnings.saw(page)
        warnings.navigationChanged(listOf(page))
        warnings.navigationChanged(listOf(page, Destination.Computers))
        assertEquals(0, known)
        warnings.navigationChanged(emptyList())
        warnings.navigationChanged(emptyList())
        assertEquals(1, known)
    }
}

package io.cortexkit.alfonso.calls

import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.CallPage
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.OnCall
import io.cortexkit.alfonso.bridge.call.Why
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

class SmallCallTest : ScreenTest() {
    private val did = ArrayList<OnCall>()
    private var taps = 0

    @Composable
    private fun Small(page: CallPage) = SmallCall(page, face, ComputerName("home-pc", null), { did += it }) { taps++ }

    /** All of its states below each other. Each keeps the room for the status bar, which on a phone only one of them has to do. */
    @Test
    fun small() = looks("small", Display.all) {
        Column {
            Small(connecting)
            Small(speaks)
            Small(speaks.copy(isMuted = true))
            Small(speaks.copy(isOnHold = true))
            Small(speaks.copy(isConnectingAgain = true))
            Small(over(Why.SoundFailed, wasRunning = true))
        }
    }

    @Test
    fun `it leads back, and ends the call`() = screen({ Small(speaks) }) {
        onNodeWithText("Juniper · 1:24").performTouchInput { click() }
        assertEquals(1, taps)
        onNodeWithContentDescription("End call").performTouchInput { click() }
        assertEquals(listOf<OnCall>(OnCall.HangUp), did)
    }

    @Test
    fun `one that is over is closed`() = screen({ Small(over(Why.SoundFailed, wasRunning = true)) }) {
        onNodeWithContentDescription("Close").performTouchInput { click() }
        assertEquals(listOf<OnCall>(OnCall.Close), did)
    }
}

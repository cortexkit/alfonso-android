@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.ui

import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.R
import org.junit.Assert.assertEquals
import org.junit.Test

/** What has to be held happens only after a second and a half, and never by a tap. */
class HoldTest : ScreenTest() {
    private var times = 0
    private var press by mutableStateOf<Press>(Press.Yes)

    @Composable
    private fun Shown() = Page(own("Shells"), {}, say(R.string.page_back)) { item("stop") { HoldButton(own(STOP), { times++ }, press) } }

    /** Only as much time goes by as is said here. By itself the clock would run on until nothing moves, and so to the end of each hold. */
    private fun shown(does: suspend AndroidComposeUiTest<ComponentActivity>.() -> Unit) = screen({ Shown() }) {
        mainClock.autoAdvance = false
        does()
    }

    @Test
    fun `a tap does nothing, and neither does a finger that goes too early`() = shown {
        onNodeWithText(STOP).performTouchInput { click() }
        mainClock.advanceTimeBy(3_000)
        onNodeWithText(STOP).performTouchInput { down(center) }
        mainClock.advanceTimeBy(1_300)
        onNodeWithText(STOP).performTouchInput { up() }
        mainClock.advanceTimeBy(3_000)
        assertEquals(0, times)
    }

    @Test
    fun `it happens once while the finger is still there`() = shown {
        onNodeWithText(STOP).performTouchInput { down(center) }
        mainClock.advanceTimeBy(1_700)
        assertEquals(1, times)
        mainClock.advanceTimeBy(5_000)
        onNodeWithText(STOP).performTouchInput { up() }
        mainClock.advanceTimeBy(1_000)
        assertEquals(1, times)
    }

    @Test
    fun `it doesn't happen when the finger leaves the button`() = shown {
        onNodeWithText(STOP).performTouchInput { down(center) }
        mainClock.advanceTimeBy(1_000)
        onNodeWithText(STOP).performTouchInput { moveBy(Offset(0f, 600f)) }
        mainClock.advanceTimeBy(1_000)
        assertEquals(0, times)
    }

    @Test
    fun `it doesn't happen when the button can't be pressed any more`() = shown {
        onNodeWithText(STOP).performTouchInput { down(center) }
        mainClock.advanceTimeBy(1_000)
        press = Press.UnderWay
        mainClock.advanceTimeBy(1_000)
        assertEquals(0, times)
    }

    private fun AndroidComposeUiTest<ComponentActivity>.pressedByTalkBack() {
        onNodeWithText(STOP).performSemanticsAction(SemanticsActions.OnClick)
        waitForIdle()
        mainClock.advanceTimeBy(100)
        waitForIdle()
    }

    @Test
    fun `TalkBack presses it twice, and the first time it says so`() = shown {
        pressedByTalkBack()
        assertEquals(0, times)
        onNodeWithText(AGAIN).assertExists()
        pressedByTalkBack()
        assertEquals(1, times)
        onNodeWithText(AGAIN).assertDoesNotExist()
        // Whoever has forgotten the first one doesn't do it by the next.
        pressedByTalkBack()
        mainClock.advanceTimeBy(11_000)
        waitForIdle()
        onNodeWithText(AGAIN).assertDoesNotExist()
        pressedByTalkBack()
        assertEquals(1, times)
    }

    @Test
    fun `a keyboard does it, too`() = shown {
        onNodeWithText(STOP).requestFocus()
        mainClock.advanceTimeBy(100)
        onNodeWithText(STOP).performKeyInput { pressKey(Key.Enter) }
        mainClock.advanceTimeBy(100)
        assertEquals(0, times)
        onNodeWithText(STOP).performKeyInput { pressKey(Key.Enter) }
        mainClock.advanceTimeBy(100)
        assertEquals(1, times)
    }

    private companion object {
        const val STOP = "Hold to stop"
        const val AGAIN = "Press again to confirm."
    }
}

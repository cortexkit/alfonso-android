package io.cortexkit.alfonso.calls

import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.ui.FullPage
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Said
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.own
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The border between the page of a call before Android's lock and the rest of the app. */
@OptIn(ExperimentalTestApi::class)
class OverTheAppTest : ScreenTest() {
    private var isShown by mutableStateOf(false)
    private var isLocked by mutableStateOf(false)
    private var hasSheet by mutableStateOf(false)
    private var hasWords by mutableStateOf(false)

    /** How often something of the app was made. */
    private var made = 0

    private fun app(does: suspend AndroidComposeUiTest<*>.() -> Unit) = screen({
        OverTheApp(isShown, isLocked, { isShown = false }, call = { FullPage(own("The call")) {} }) {
            var taps by rememberSaveable { mutableIntStateOf(0) }
            // Read here, so that whatever the core changes makes the page anew.
            val sheet = hasSheet
            val words = hasWords
            SideEffect { made++ }
            FullPage(own("A letter to the bank")) { MainButton(own("Tapped $taps"), { taps++ }) }
            if (sheet) Sheet({ hasSheet = false }, own("Verify it’s you"))
            if (words) Said(own("Moss says hello")) { hasWords = false }
        }
    }) { does() }

    private fun AndroidComposeUiTest<*>.nothingOfTheApp() {
        for (words in listOf("letter", "Tapped", "Verify", "Moss")) onAllNodesWithText(words, substring = true).assertCountEquals(0)
    }

    @Test
    fun `behind the lock nothing of the app is made, whatever comes`() {
        isShown = true
        isLocked = true
        app {
            onNodeWithText("The call").assertExists()
            hasSheet = true
            hasWords = true
            waitForIdle()
            nothingOfTheApp()
            // The call ends, or a tapped alert takes its page away. Android still has to come before the app.
            isShown = false
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            nothingOfTheApp()
            onAllNodesWithText("The call").assertCountEquals(0)
            assertEquals("not even for one frame", 0, made)
        }
    }

    @Test
    fun `whoever unlocks the phone finds the app as it was`() = app {
        onNodeWithText("Tapped 0").performTouchInput { click() }
        isShown = true
        mainClock.advanceTimeBy(1_000)
        waitForIdle()
        isLocked = true
        waitForIdle()
        val before = made
        nothingOfTheApp()
        isLocked = false
        isShown = false
        mainClock.advanceTimeBy(1_000)
        waitForIdle()
        assertTrue(made > before)
        onNodeWithText("Tapped 1").assertExists()
    }
}

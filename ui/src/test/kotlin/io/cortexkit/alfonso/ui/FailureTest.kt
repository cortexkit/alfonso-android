@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotDisplayed
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.onNodeWithText
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

/** What a button does to the page around it, while it's at work and when it has failed. */
class FailureTest : ScreenTest() {
    @Test
    fun `the words and the sign of a large button stay where they are when the wheel comes`() {
        val long = "Remove from this phone now"
        for (display in listOf(Display.Light, Display.Large)) {
            var press by mutableStateOf<Press>(Press.Yes)
            screen({
                FullPage(null) {
                    MainButton(own("Continue"), {}, press)
                    MainButton(own("Sign in with Google"), {}, press, ButtonLook.Plain, logo = Logo.Google)
                    MainButton(own("Installing"), {}, press, sign = Sign.Save)
                    MainButton(own(long), {}, press)
                }
            }, display) {
                fun places() = listOf("Continue", "Sign in with Google", "Installing", long).map { onNodeWithText(it, useUnmergedTree = true).getUnclippedBoundsInRoot() }
                val before = places()
                press = Press.UnderWay
                waitForIdle()
                assertEquals("$display", before, places())
                // The wheel is 16 wide and stands 20 from the end of a button that itself ends 16 from the edge.
                for (place in before) assert(place.right.value <= display.width - 16 - 20 - 16) { "$display: the words lie below the wheel, they end at ${place.right}" }
            }
        }
    }

    @Test
    fun `a failure that is out of sight is scrolled to, and one that was there before isn't`() {
        fun page(words: () -> String?): @androidx.compose.runtime.Composable () -> Unit = {
            FullPage(own("Title")) {
                repeat(20) { MainButton(own("Button $it"), {}) }
                Failure(words()?.let(::own))
            }
        }
        var words by mutableStateOf<String?>(null)
        screen(page { words }) {
            onNodeWithText("Title").assertIsDisplayed()
            words = "It didn’t work."
            waitForIdle()
            onNodeWithText("It didn’t work.").assertIsDisplayed()
        }
        screen(page { "It didn’t work." }) {
            onNodeWithText("Title").assertIsDisplayed()
            onNodeWithText("It didn’t work.").assertIsNotDisplayed()
        }
    }
}

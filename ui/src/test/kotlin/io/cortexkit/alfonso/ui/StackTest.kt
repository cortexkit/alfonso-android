@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.ui

import androidx.activity.BackEventCompat
import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class StackTest : ScreenTest() {
    @Test
    fun `a page comes over the other and goes by back, and the one below is as it was`() {
        var pages by mutableStateOf(listOf("home"))
        screen({
            PageStack(pages, { it }, { pages = pages.dropLast(1) }) { page ->
                var taps by rememberSaveable { mutableStateOf(0) }
                FullPage(own(page)) { MainButton(own("$page $taps"), { taps++ }) }
            }
        }) {
            onNodeWithText("home 0").performTouchInput { click() }
            waitForIdle()
            pages = listOf("home", "studio")
            waitForIdle()
            onNodeWithText("home 1").assertDoesNotExist()
            onNodeWithText("studio 0").performTouchInput { click() }
            waitForIdle()
            onNodeWithText("studio 1").assertExists()
            runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
            waitForIdle()
            onNodeWithText("studio 1").assertDoesNotExist()
            onNodeWithText("home 1").assertExists()
            pages = listOf("home", "studio")
            waitForIdle()
            onNodeWithText("studio 0").assertExists()
        }
    }

    /** Who hears Back twice, after going from the bell to a question and back to the bell. The home page below is made anew then, after the bell. */
    private fun heard(under: @Composable (isCovered: Boolean, pages: @Composable () -> Unit) -> Unit): List<String> {
        var pages by mutableStateOf(listOf("home", "question"))
        var isBell by mutableStateOf(false)
        val heard = ArrayList<String>()
        screen({
            under(isBell) {
                PageStack(pages, { it }, { pages = pages.dropLast(1) }) { page ->
                    FullPage(own(page)) {}
                    if (page == "home") BackHandler { heard += "home" }
                }
            }
            if (isBell) BackHandler { heard += "bell"; isBell = false }
        }) {
            pages = listOf("home")
            isBell = true
            waitForIdle()
            repeat(2) {
                runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
                waitForIdle()
            }
        }
        return heard
    }

    @Test
    fun `back closes a sheet, also when the page below it comes back later`() = assertEquals(listOf("bell", "home"), heard { isCovered, pages -> UnderSheets(isCovered, pages) })

    /** When this fails, Android asks the topmost by itself, and [UnderSheets] can go. */
    @Test
    fun `by itself the page that came last would hear it`() = assertEquals(listOf("home", "home"), heard { _, pages -> pages() })

    @Test
    fun `a gesture back that is given up leaves the page where it was`() {
        var pages by mutableStateOf(listOf("home", "studio"))
        screen({ PageStack(pages, { it }, { pages = pages.dropLast(1) }) { page -> FullPage(own(page)) { MainButton(own("$page button"), {}) } } }) {
            fun left() = onNodeWithText("studio button").fetchSemanticsNode().positionInRoot.x
            val before = left()
            val back = activity!!.onBackPressedDispatcher
            runOnUiThread {
                back.dispatchOnBackStarted(BackEventCompat(0f, 100f, 0f, BackEventCompat.EDGE_LEFT))
                back.dispatchOnBackProgressed(BackEventCompat(200f, 100f, 0.8f, BackEventCompat.EDGE_LEFT))
            }
            waitForIdle()
            assertTrue("the page follows the finger", left() > before)
            runOnUiThread { back.dispatchOnBackCancelled() }
            waitForIdle()
            assertEquals(before, left(), 0.5f)
            assertEquals(listOf("home", "studio"), pages)
        }
    }
}

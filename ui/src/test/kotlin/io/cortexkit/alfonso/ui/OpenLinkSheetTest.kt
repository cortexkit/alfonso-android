@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.ui

import androidx.activity.ComponentActivity
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class OpenLinkSheetTest : ScreenTest() {
    private val says = "ferry.harbour.example"
    private val leads = "tickets.elsewhere.example"
    private val address = "https://tickets.elsewhere.example/login?next=%2Fferry"
    private val sentence = "This link says ferry.harbour.example, but it leads to tickets.elsewhere.example."
    private val openWords = "Open tickets.elsewhere.example"
    private val displays = listOf(Display.Light, Display.Dark, Display.Large)

    @Test
    fun `the sheet in light, dark and large text`() {
        looks("open-link", displays) {
            OpenLinkSheet(says, leads, address, {}, {})
        }
    }

    @Test
    fun `nothing opens before Open, and Open opens once and closes the sheet`() {
        var shown by mutableStateOf(true)
        val opened = ArrayList<String>()
        var closed = 0
        screen({
            if (shown) OpenLinkSheet(says, leads, address, { opened += address; shown = false }, { closed++; shown = false })
        }) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Open this link?").assertExists()
            onNodeWithText(sentence).assertExists()
            onNodeWithText(openWords).assertExists()
            assertEquals(emptyList<String>(), opened)

            onNodeWithText(openWords).performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            assertEquals(listOf(address), opened)
            assertEquals(0, closed)
            onNodeWithText("Open this link?").assertDoesNotExist()
        }
    }

    @Test
    fun `Cancel, Back and a tap beside the sheet open nothing`() {
        val ways = listOf<AndroidComposeUiTest<ComponentActivity>.() -> Unit>(
            { onNodeWithText("Cancel").performTouchInput { click() } },
            { runOnUiThread { checkNotNull(activity).onBackPressedDispatcher.onBackPressed() } },
            { onRoot().performTouchInput { click(Offset(width / 2f, 100f)) } },
        )
        for ((at, way) in ways.withIndex()) {
            var shown by mutableStateOf(true)
            var opened = 0
            var closed = 0
            screen({
                if (shown) OpenLinkSheet(says, leads, address, { opened++; shown = false }, { closed++; shown = false })
            }) {
                mainClock.advanceTimeBy(1_000)
                way()
                mainClock.advanceTimeBy(1_000)
                assertEquals("way $at opens nothing", 0, opened)
                assertEquals("way $at closes", 1, closed)
                onNodeWithText("Open this link?").assertDoesNotExist()
            }
        }
    }

    @Test
    fun `a very long address wraps onto as many lines as it needs and is never shortened`() {
        val long = "https://tickets.elsewhere.example/login?next=" + "abcdef0123456789".repeat(80)
        screen({ OpenLinkSheet(says, leads, long, {}, {}) }) {
            mainClock.advanceTimeBy(1_000)
            val node = onNodeWithContentDescription(long)
            node.assertExists()
            // One line of 20sp is 60 pixels here (xxhdpi). The address must stand on many lines, never cut to one box.
            val height = node.fetchSemanticsNode().size.height
            assertTrue("the whole long address wraps in lines: height was $height px", height > 15 * 60)
            onNodeWithText(openWords).assertExists()
            onNodeWithText("Cancel").assertExists()
        }
    }
}

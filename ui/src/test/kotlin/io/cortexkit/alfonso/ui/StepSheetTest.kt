@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.R
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The sheet with one step, and the window that lies over another app. */
class StepSheetTest : ScreenTest() {
    private fun AndroidComposeUiTest<*>.sheet(): Rect = onNode(SemanticsMatcher.expectValue(SemanticsProperties.PaneTitle, "Send to")).fetchSemanticsNode().boundsInRoot

    /** Frame by frame, because each one measures the next step of the way. */
    private fun AndroidComposeUiTest<*>.frames(count: Int) = repeat(count) {
        waitForIdle()
        mainClock.advanceTimeByFrame()
    }

    @Test
    fun `it asks before it closes when somebody has written something, wherever the list stands`() {
        var isUnkept = true
        val heard = ArrayList<String>()
        screen({ StepSheet({ heard += "closed" }, own("Send to"), own("Send to"), say(R.string.cancel), null, isUnkept = { isUnkept }) { item("one") { Note(own("One")) } } }) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithContentDescription("Cancel").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            assertEquals(emptyList<String>(), heard)
            onNodeWithText("Keep editing").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            assertEquals(emptyList<String>(), heard)
            isUnkept = false
            onNodeWithContentDescription("Cancel").performTouchInput { click() }
            waitForIdle()
            assertEquals(listOf("closed"), heard)
        }
    }

    @Test
    fun `it shrinks to what came of it, step by step`() {
        var isShort by mutableStateOf(false)
        screen({
            StepSheet({}, own("Send to"), null, null, null, short = if (isShort) ({ Note(own("Sent")) }) else null) { item("one") { Note(own("One")) } }
        }) {
            mainClock.advanceTimeBy(1_000)
            val before = sheet()
            mainClock.autoAdvance = false
            isShort = true
            frames(8)
            val between = sheet()
            frames(60)
            val after = sheet()
            assertTrue("$before, $between, $after", before.top < between.top && between.top < after.top)
            assertEquals("its lower edge stays", before.bottom, after.bottom, 1f)
        }
    }

    @Test
    fun `the window over another app is gone only when the sheet has left it`() {
        var isOpen by mutableStateOf(true)
        val heard = ArrayList<String>()
        screen({ AlfonsoOver(Moments({ now }, { steady }), faces, isOpen, { heard += "gone" }) { StepSheet({}, own("Send to"), null, null, null) {} } }) {
            mainClock.advanceTimeBy(1_000)
            mainClock.autoAdvance = false
            isOpen = false
            frames(8)
            assertEquals("it's still on its way down", emptyList<String>(), heard)
            frames(60)
            assertEquals(listOf("gone"), heard)
        }
    }
}

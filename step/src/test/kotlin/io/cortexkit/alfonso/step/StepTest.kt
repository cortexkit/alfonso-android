@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.step

import androidx.compose.runtime.Composable
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.OnStep
import io.cortexkit.alfonso.bridge.OpenDocument
import io.cortexkit.alfonso.bridge.display.Opens
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.own
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** What each state of a step looks like, and what a tap on it does. */
class StepTest : ScreenTest() {
    @Composable
    private fun Shown(step: ShownStep?, around: AroundStep = AroundStep(), does: (OnStep) -> Unit = {}, goes: (ToStep) -> Unit = {}) {
        // Its button has another name than the one on the sheet, so that a test finds only that one.
        Page(own("Juniper"), {}, own("Leave")) {}
        StepScreen(step, around, does, goes)
    }

    @Test
    fun running() = looks("running", Display.all) { Shown(Samples.running) }

    @Test
    fun change() = looks("change", Display.all) { Shown(Samples.change) }

    /** The states without an approved picture. */
    @Test
    fun states() {
        for ((name, step) in States.all) looks(name) { Shown(step) }
    }

    @Test
    fun later() = looks("later", before = { mainClock.advanceTimeBy(400) }) { Shown(null) }

    /** The core has waited already when it says that something comes. */
    @Test
    fun comes() = looks("comes") { Shown(States.comes) }

    @Test
    fun `too large to copy`() = looks("too-large") { Shown(Samples.running, AroundStep(tooLarge = 2L to 4_488_944L)) }

    @Test
    fun `the page of a search, drawn by its tool`() = looks("maker-search", Display.all) { Shown(States.search) }

    @Test
    fun `the page of a worker's job, drawn by its tool`() = looks("maker-job", Display.all) { Shown(States.job) }

    @Test
    fun `every other part of a maker's page`() = looks("maker-parts", listOf(Display.Long)) { Shown(States.parts) }

    @Test
    fun `a picture that the tool's page doesn't name stands after the page, and each only once`() {
        looks("maker-picture") { Shown(States.picture) }
        screen({ Shown(States.picture) }) {
            val picture = onNodeWithContentDescription("Picture").fetchSemanticsNode().boundsInRoot
            val words = onNodeWithText("Read image attachment", substring = true).fetchSemanticsNode().boundsInRoot
            assertTrue("$picture, $words", words.bottom <= picture.top)
        }
        // One stands in the page itself, and the other one after it.
        screen({ Shown(States.pictures) }) { assertEquals(2, onAllNodesWithContentDescription("Picture").fetchSemanticsNodes().size) }
    }

    @Test
    fun `Details leads to the app's own page, and back leads to the maker's`() {
        val heard = ArrayList<Any>()
        screen({ Shown(States.search, goes = { heard += it }) }) {
            onNodeWithText("Details").performTouchInput { click() }
            onNodeWithText("pdfinfo -box handout.pdf").assertExists()
            onNodeWithContentDescription("Back").performTouchInput { click() }
            onNodeWithText("Details").assertExists()
            onNodeWithContentDescription("Close").performTouchInput { click() }
            assertEquals(listOf(ToStep.Close), heard)
        }
    }

    @Test
    fun `a thing of the app is offered only when the app has a page for it`() {
        val heard = ArrayList<Any>()
        screen({ Shown(States.job, goes = { heard += it }) }) {
            onNodeWithText("Open the work").performTouchInput { click() }
            assertEquals(listOf(ToStep.Thing(Opens.Work("a job"))), heard)
        }
        screen({ Shown(States.job, AroundStep { false }) }) { onNodeWithText("Open the work").assertDoesNotExist() }
    }

    @Test
    fun `try again, share, and a file that was given back`() {
        val heard = ArrayList<Any>()
        screen({ Shown(States.unread, does = { heard += it }) }) { onNodeWithText("Try again").performTouchInput { click() } }
        screen({ Shown(Samples.running, AroundStep(tooLarge = 2L to 4_488_944L), does = { heard += it }) }) { onNodeWithText("Share").performTouchInput { click() } }
        screen({ Shown(States.files, goes = { heard += it }) }) { onNodeWithText("harbour-plan.pdf").performTouchInput { click() } }
        assertEquals(listOf(OnStep.Again, OnStep.Share(2)), heard.take(2))
        assertEquals(States.files.step.files.first().opens, ((heard.last() as ToStep.Document).document as OpenDocument.InChat).file)
    }

    @Test
    fun `the arrows, the cross and copy`() {
        val heard = ArrayList<Any>()
        screen({ Shown(Samples.change, does = { heard += it }, goes = { heard += it }) }) {
            onNodeWithContentDescription("Next call").performTouchInput { click() }
            onNodeWithContentDescription("Previous call").performTouchInput { click() }
            onNodeWithContentDescription("Close").performTouchInput { click() }
            assertEquals(listOf(OnStep.Next, OnStep.Before, ToStep.Close), heard)
        }
        heard.clear()
        screen({ Shown(Samples.running, does = { heard += it }) }) {
            onNodeWithText("Copy").performTouchInput { click() }
            onNodeWithContentDescription("Next call").performTouchInput { click() }
            assertEquals("the last one leads nowhere", listOf(OnStep.Copy(2)), heard)
        }
    }
}

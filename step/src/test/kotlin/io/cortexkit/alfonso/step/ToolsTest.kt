@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.step

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.Span
import io.cortexkit.alfonso.bridge.chat.CallState
import io.cortexkit.alfonso.bridge.chat.Remark
import io.cortexkit.alfonso.bridge.chat.Tone as ToneOfRemark
import io.cortexkit.alfonso.bridge.display.Copies
import io.cortexkit.alfonso.bridge.display.Fact
import io.cortexkit.alfonso.bridge.display.Shows
import io.cortexkit.alfonso.bridge.display.Source
import io.cortexkit.alfonso.bridge.display.SourceKind
import io.cortexkit.alfonso.bridge.display.State
import io.cortexkit.alfonso.bridge.display.StateKind
import io.cortexkit.alfonso.bridge.display.StateRow
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.Numbered
import io.cortexkit.alfonso.bridge.words.Style
import io.cortexkit.alfonso.bridge.words.Styled
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.bridge.words.Written
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.own
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The pages of the tools whose makers have drawn none. */
class ToolsTest : ScreenTest() {
    @Composable
    private fun Shown(step: ShownStep?, goes: (ToStep) -> Unit = {}) {
        Page(own("Juniper"), {}, own("Leave")) {}
        StepScreen(step, AroundStep(pictures = PagesOfTools.pictures), {}, goes)
    }

    private fun page(name: String, tool: String) = looks("tool-$name", Display.all) { Shown(PagesOfTools.step(tool)) }

    @Test
    fun `where a value goes`() = page("callgraph", "aft_callgraph")

    @Test
    fun `a file is moved`() = page("move", "aft_move")

    @Test
    fun `a message to another Fonso`() = page("peer-send", "peer_send")

    @Test
    fun `the result of some work`() = page("submit-result", "submit_result")

    @Test
    fun board() = page("board", "board")

    @Test
    fun `a question`() = page("ask", "ask")

    @Test
    fun `a picture of a screen`() = page("computer-use", "computer_use")

    @Test
    fun `a reminder`() = page("flow", "flow")

    @Test
    fun `messages of others, of whom one can be opened`() = page("peer-inbox", "peer_inbox")

    /** The core cuts what is too long for a phone, and says how much is missing. */
    private val cut = PagesOfTools.step(
        "Read a room",
        listOf(
            Shows.Facts(listOf(Fact("Room", "#harbour", ""))),
            Shows.Rows(listOf(), 214),
            Shows.Caption("Output", listOf("2,480 lines"), Copies.Below),
            Shows.Source(Source((1..40).joinToString("\n") { "low water $it" }, written = null, SourceKind.Code(null), true, 480)),
            Shows.Caption("Posts", emptyList(), null),
            Shows.Rows(listOf(StateRow("Tally · post #801", "The west gauge is dry.\nI’ll look at it once more at noon.\n\nThe others are fine.", null, null), StateRow("quay", "", State(StateKind.Runs, "Read", false), null)), 12),
            Shows.Caption("Answer", emptyList(), Copies.Below),
            Shows.Source(Source("The gauge stands in the water, so nothing that it says about the rain can be right. ".repeat(12).trim(), written = null, SourceKind.Code(null), true, 0)),
        ).map(PagesOfTools::part),
    )

    @Test
    fun `a page that is cut`() = looks("tool-cut", listOf(Display.Light, Display.Large)) { Shown(cut) }

    /**
     * Everything that the core's own samples have, scrolled to its end. The first screen of each is written into `looked-at`. On the display that shows a whole
     * page at once the pictures of so many would take more memory than a build server gives.
     */
    @Test
    fun `every page of a tool can be read and used`() {
        val all = PagesOfTools.all
        assertTrue("only ${all.size}", all.size >= 65)
        for (display in listOf(Display.Light, Display.Large)) {
            val found = lookAt(all, { it.name.replace('/', '-') + display.suffix }, display) { StepScreen(PagesOfTools.step(it), AroundStep(pictures = PagesOfTools.pictures), {}) {} }
            assertEquals(emptyList<String>(), all.zip(found).flatMap { (one, its) -> its.wrong.map { "${one.name}: $it" } })
            for ((one, its) in all.zip(found)) assertTrue("${one.name} leads nowhere", "“Details”" in its.says)
        }
    }

    @Test
    fun `Copy gives out the text of the next part`() {
        val heard = ArrayList<ToStep>()
        screen({ Shown(PagesOfTools.step("ast_grep_replace")) { heard += it } }) {
            onNodeWithContentDescription("Copy · Pattern").performTouchInput { click() }
            onNodeWithContentDescription("Copy · Replaced by").performTouchInput { click() }
        }
        screen({ Shown(PagesOfTools.step("code_search")) { heard += it } }) { onNodeWithContentDescription("Copy · Searched for").performTouchInput { click() } }
        assertEquals(listOf("read_gauge(\$A)", "read_gauge(\$A, Zone::Local)", "wind_speed").map(ToStep::Copies), heard)
    }

    @Test
    fun `a folded text opens, and what stands above it stays`() {
        screen({ Shown(cut) }, Display.Long) {
            fun top() = onNodeWithText("low water 1").fetchSemanticsNode().boundsInRoot.top
            val before = top()
            onNodeWithText("low water 9").assertDoesNotExist()
            onAllNodesWithText("Show all")[0].performTouchInput { click() }
            waitForIdle()
            onNodeWithText("low water 40").assertExists()
            assertEquals(before, top())
        }
    }

    /** A source with these paragraphs, the way the core sends it: as it was written, and finished. */
    private fun markdown(paragraphs: List<StyledText>, folds: Boolean) = Shows.Source(
        Source(paragraphs.joinToString("\n\n") { "**${it.text}**" }, Written(paragraphs.mapIndexed { at, it -> Numbered(at + 1L, Block.Paragraph(it)) }, null), SourceKind.Markdown, folds, 0),
    )

    @Test
    fun `finished words stand there without their marks, and their links open`() {
        val heard = ArrayList<ToStep>()
        val link = StyledText("tides.example", listOf(Styled(Span(0, 13), Style.Link(Target.Web("https://tides.example"), bare = true))))
        val step = PagesOfTools.step("Look something up", listOf(Shows.Caption("Answer", emptyList(), Copies.Below), markdown(listOf(link), folds = false)).map(PagesOfTools::part))
        screen({ Shown(step) { heard += it } }) {
            onNodeWithText("*", substring = true).assertDoesNotExist()
            onNodeWithText("tides.example", substring = true).performTouchInput { click(Offset(20f, centerY)) }
            onNodeWithContentDescription("Copy · Answer").performTouchInput { click() }
            waitForIdle()
            assertEquals(listOf(ToStep.Web("https://tides.example"), ToStep.Copies("**tides.example**")), heard)
        }
    }

    @Test
    fun `long finished words are measured in pieces, and fold`() {
        val step = PagesOfTools.step("Research", listOf(PagesOfTools.part(markdown((1..60).map { StyledText("Low water number $it", emptyList()) }, folds = true))))
        screen({ Shown(step) }, Display.Long) {
            fun isThere(at: Int) = onAllNodesWithText("Low water number $at", substring = true).fetchSemanticsNodes().isNotEmpty()
            // Another thread measures them, and nothing else says when that's done.
            waitUntil(timeoutMillis = 30_000) { isThere(1) }
            assertFalse(isThere(40))
            onNodeWithText("Show all").performTouchInput { click() }
            waitUntil(timeoutMillis = 30_000) { isThere(40) }
            onNodeWithText("Show all").assertDoesNotExist()
        }
    }

    @Test
    fun `the page takes the place of the wheel`() {
        var step by mutableStateOf(States.comes)
        screen({ Shown(step) }) {
            onNodeWithText("Read a room").assertExists()
            val head = onNodeWithText("Read a room").fetchSemanticsNode().boundsInRoot
            step = cut
            waitForIdle()
            assertEquals(head, onNodeWithText("Read a room").fetchSemanticsNode().boundsInRoot)
            onNodeWithText("#harbour").assertExists()
        }
    }

    @Test
    fun `what the head says quietly isn't said in red below it`() {
        val refused = PagesOfTools.step(PagesOfTools.all.first { it.name == "more/computer-refused" }, CallState.Ended(Remark("Refused", ToneOfRemark.Quiet)))
        looks("tool-refused") { Shown(refused) }
    }

    // ---- A very long page ----

    /** So many parts and lines a page has at most. */
    private val long = PagesOfTools.step(
        "Read a long room",
        (0..<166).flatMap { nth ->
            listOf(
                Shows.Caption("Part $nth", listOf("10 lines"), Copies.Below), Shows.Source(Source((1..10).joinToString("\n") { "part $nth line $it" }, written = null, SourceKind.Code(null), false, 0)),
                Shows.Source(Source("Words of part $nth", written = null, SourceKind.Markdown, false, 0)),
            )
        }.map(PagesOfTools::part) + PagesOfTools.part(Shows.Rows((1..340).map { StateRow("row $it", "", null, null) }, 0)),
    )

    /** How many parts with lines are ready, which is what a page has to hold and to measure for them. */
    @Test
    fun `of a very long page only what is near the screen is made ready`() {
        ComingCode.counted.set(0)
        screen({ Shown(long) }) {
            // Another thread takes such a page apart first, and nothing else says when it's done.
            waitUntil(timeoutMillis = 30_000) { onAllNodesWithText("part 0 line 1").fetchSemanticsNodes().isNotEmpty() }
            waitForIdle()
            val first = ComingCode.counted.get()
            assertTrue("$first", first in 1..15)
            onNode(hasScrollToIndexAction()).performScrollToIndex(2_000)
            waitUntil(timeoutMillis = 30_000) { onAllNodesWithText("row 1", substring = true).fetchSemanticsNodes().isNotEmpty() }
            assertTrue("a leap makes nothing ready of what it has passed: ${ComingCode.counted.get()}", ComingCode.counted.get() <= 2 * 15 + 5)
        }
    }
}

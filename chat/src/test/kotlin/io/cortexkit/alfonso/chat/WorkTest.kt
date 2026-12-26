package io.cortexkit.alfonso.chat

import androidx.activity.ComponentActivity
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.OnChat
import io.cortexkit.alfonso.bridge.PictureShows
import io.cortexkit.alfonso.bridge.chat.Above
import io.cortexkit.alfonso.bridge.chat.AllOf
import io.cortexkit.alfonso.bridge.chat.Call
import io.cortexkit.alfonso.bridge.chat.CallState
import io.cortexkit.alfonso.bridge.chat.Picture
import io.cortexkit.alfonso.bridge.chat.Row
import io.cortexkit.alfonso.bridge.chat.Says
import io.cortexkit.alfonso.bridge.chat.Sign
import io.cortexkit.alfonso.bridge.chat.Stretch
import io.cortexkit.alfonso.bridge.display.Below
import io.cortexkit.alfonso.bridge.display.Form
import io.cortexkit.alfonso.bridge.documents.Opening
import io.cortexkit.alfonso.bridge.documents.Opens
import io.cortexkit.alfonso.bridge.documents.Shape
import io.cortexkit.alfonso.bridge.documents.Shows
import io.cortexkit.alfonso.bridge.documents.Small
import io.cortexkit.alfonso.bridge.documents.Source
import io.cortexkit.alfonso.bridge.documents.Stored
import io.cortexkit.alfonso.bridge.documents.Within
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.Span
import io.cortexkit.alfonso.bridge.words.Style
import io.cortexkit.alfonso.bridge.words.Styled
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.ui.Moments
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

/** How much is done when something in a chat is new. It's counted and never timed, so it's the same on every computer. */
@OptIn(ExperimentalTestApi::class)
class WorkTest : ScreenTest() {
    private val counts = Counts()

    @Before
    fun beginsAnew() = LastChat.forget()

    @After
    fun countsNothing() {
        Counts.now = null
    }

    private fun many(count: Int, first: Int = 1): List<Row> = List(count) {
        val at = first + it
        if (at % 3 == 0) me("r$at", "Question $at about the walk.") else said("r$at", "Answer $at. The upper path stays dry at every tide.")
    }

    /** @return the pieces that were composed, and the blocks that were measured, for the way from one page to the next. */
    private fun changes(from: Shown, to: Shown): Pair<Int, Int> {
        LastChat.forget()
        var page by mutableStateOf(from)
        Counts.now = counts
        var result = 0 to 0
        screen({ Chat(page) }) {
            counts.reset()
            page = to
            waitForIdle()
            result = counts.composed to counts.blocks.get()
        }
        return result
    }

    private fun call(state: CallState, took: String = "") =
        row("c1", Says.Call(Call(Sign.Terminal, "Check the page size", "", code = false, cutMiddle = false, state, failed = false, unanswered = false, dropped = false, null, took, 0, Form(Below.Nothing), null, "call_1")))

    @Test
    fun `a new message composes and measures itself, and nothing else`() {
        val rows = many(100)
        val (composed, measured) = changes(Shown(rows), Shown(rows + said("new", "One more answer.")))
        assertEquals(1, measured)
        assertTrue("$composed pieces", composed <= 1)
    }

    @Test
    fun `older messages above compose nothing that is on the screen`() {
        val rows = many(60, first = 101)
        assertEquals(0, changes(Shown(rows), Shown(many(100) + rows)).first)
    }

    @Test
    fun `a call that has ended composes one piece, and so does a picture that has come`() {
        val rows = many(30)
        assertEquals(1 to 0, changes(Shown(rows + call(CallState.Runs)), Shown(rows + call(CallState.Over, "1.2 s"))))
        val picture = row("p1", Says.Pictures(listOf(Picture("image", "ramp.jpg", null, null, 800L to 600L, null, null, null, null, null))))
        fun looks(shows: Shows) = mapOf("p1" to listOf(PictureShows(Small(Shape.Of(800, 600), shows, null), Opening(Source.Artifact(studio, "a"), null, null, null, Within.Elsewhere, null))))
        assertEquals(1 to 0, changes(Shown(rows + picture, pictures = looks(Shows.Nothing)), Shown(rows + picture, pictures = looks(Shows.Picture(Stored.Folder("a"))))))
    }

    /** One alarm for the screen rings when a time has to say something else. Nothing but that time is made anew then, and without one there's no alarm. */
    @Test
    fun `the time of a running call counts by itself, and a folded group asks for no alarm`() {
        var passed = 0L
        var asked = 0
        fun runs(rows: List<Row>, does: suspend AndroidComposeUiTest<ComponentActivity>.() -> Unit) {
            LastChat.forget()
            passed = 0
            screen({ Chat(Shown(rows)) }, moments = Moments({ asked++; now + passed }, { steady + passed }), does = does)
        }
        fun AndroidComposeUiTest<ComponentActivity>.goes(seconds: Int) = repeat(seconds) {
            passed += 1_000
            mainClock.advanceTimeBy(1_050)
            waitForIdle()
        }
        val running = Says.Call(Call(Sign.Terminal, "Check the page size", "", code = false, cutMiddle = false, CallState.Runs, failed = false, unanswered = false, dropped = false, null, "", now - 1_500, Form(Below.Nothing), null, "call_1"))
        Counts.now = counts
        runs(many(6) + row("c1", running)) {
            fun shows(time: String) = onNodeWithText(time, useUnmergedTree = true).assertExists(time)
            goes(1)
            onNodeWithText("2 s", useUnmergedTree = true).assertDoesNotExist()
            counts.reset()
            goes(1)
            shows("3 s")
            goes(9)
            shows("12 s")
            assertEquals("pieces that were composed", 0, counts.composed)
        }
        runs(many(6) + row("s1", Says.Stretch(Stretch(listOf("Ran 2 commands"), 0, "", null, null, open = false)))) {
            goes(2)
            asked = 0
            goes(10)
            assertEquals("nobody has asked for the time", 0, asked)
        }
    }

    @Test
    fun `a chat that was open a moment ago is there again without measuring anything`() {
        val page = Shown(many(50))
        screen({ Chat(page) }) {}
        Counts.now = counts
        counts.reset()
        screen({ Chat(page) }) { onNodeWithText("Answer 50.", substring = true).assertExists() }
        assertEquals("blocks measured", 0, counts.blocks.get())
        assertEquals("on the main thread", 0, counts.onMain.get())
    }

    // ---- What a finger does with the page ----

    private fun AndroidComposeUiTest<ComponentActivity>.pulls(by: Float) = onRoot().performTouchInput {
        down(Offset(centerX + 200, centerY + 100))
        repeat(10) { moveBy(Offset(by / 10, 0f)) }
    }

    @Test
    fun `a pull to the left shows when each was said`() = looks("04-times", listOf(Display.Light, Display.Dark), before = { pulls(-290f) }) { Chat(Shown(conversation)) }

    @Test
    fun `a pull to the right is left to the page beside`() {
        screen({ Chat(Shown(conversation)) }) {
            val before = onNodeWithText("Done. The first page", substring = true).fetchSemanticsNode().positionInRoot
            pulls(400f)
            waitForIdle()
            assertEquals(before, onNodeWithText("Done. The first page", substring = true).fetchSemanticsNode().positionInRoot)
        }
    }

    @Test
    fun `a stretch that is opened stays below the finger`() {
        fun line(open: Boolean) = row("s1", Says.Stretch(Stretch(listOf("Read 3 files"), 0, "", null, null, open)))
        val below = many(3, first = 200)
        val calls = List(6) { row("c$it", Says.Call(Call(Sign.FileText, "File $it", "", code = false, cutMiddle = false, CallState.Over, failed = false, unanswered = false, dropped = false, null, "", 0, Form(Below.Nothing), null, "call_$it")), if (it == 0) Above.UnderLine else Above.SameBlock, "s1") }
        var page by mutableStateOf(Shown(many(20) + line(open = false) + below))
        screen({ Chat(page, does = { if (it is OnChatPage.Chat && it.what is OnChat.Folds) page = Shown(many(20) + line(open = true) + calls + below) }) }) {
            val before = onNodeWithText("Read 3 files").fetchSemanticsNode().positionInRoot.y
            onNodeWithText("Read 3 files").performTouchInput { click() }
            waitForIdle()
            assertEquals(before, onNodeWithText("Read 3 files").fetchSemanticsNode().positionInRoot.y, 1f)
            onNodeWithText("File 0").assertExists()
        }
    }

    /** What TalkBack offers for the words of this page, by its name. Each presses the same as a tap. */
    private fun actions(page: Shown, goes: (ToChat) -> Unit, does: (Map<String, () -> Boolean>) -> Unit) {
        LastChat.forget()
        screen({ Chat(page, goes = goes) }) {
            fun all(node: SemanticsNode): List<CustomAccessibilityAction> = node.config.getOrNull(SemanticsActions.CustomActions).orEmpty() + node.children.flatMap(::all)
            val found = all(onRoot(useUnmergedTree = true).fetchSemanticsNode()).associate { it.label to it.action }
            runOnUiThread { does(found) }
            waitForIdle()
        }
    }

    @Test
    fun `a link leads to its place, and one that nobody can open is only a word`() {
        val words = "The rules are in rules.pdf and on the web."
        fun link(word: String, target: Target) = words.indexOf(word).toLong().let { Styled(Span(it, it + word.length), Style.Link(target, false)) }
        val file = Target.File("/walk/rules.pdf", null)
        val web = Target.Web("https://harbour.example", null)
        val rows = listOf(said("m1", written(Block.Paragraph(StyledText(words, listOf(link("rules.pdf", file), link("the web", web)))))))
        val heard = ArrayList<ToChat>()
        fun links(all: Map<String, () -> Boolean>) = all.filterKeys { "rules.pdf" in it || "the web" in it }
        actions(Shown(rows), { heard += it }) { all -> links(all).values.forEach { it() } }
        assertEquals("nobody has said that the file can be opened", listOf<ToChat>(ToChat.Link(web)), heard.toList())
        heard.clear()
        val opens = Opens.Document(Source.File(studio, "/walk/rules.pdf"), null, null, null)
        actions(Shown(rows, links = mapOf(file to opens)), { heard += it }) { all -> links(all).values.forEach { it() } }
        assertEquals(listOf<ToChat>(ToChat.Link(file), ToChat.Link(web)), heard.toList())
    }

    @Test
    fun `a long piece of code of which only the beginning is there opens as a whole`() {
        val code = Block.Code("text", StyledText(List(12) { "line $it" }.joinToString("\n"), emptyList()), of = 120)
        val heard = ArrayList<ToChat>()
        val offered = ArrayList<String>()
        actions(Shown(listOf(said("m1", written(code), bubble = false))), { heard += it }) { all ->
            offered += all.keys
            all.values.forEach { it() }
        }
        assertTrue("$offered: $heard", ToChat.Whole("m1", AllOf.Block(1, emptyList())) in heard)
    }
}

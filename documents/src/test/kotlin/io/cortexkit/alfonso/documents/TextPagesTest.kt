@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.documents

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeLeft
import androidx.compose.ui.test.swipeUp
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.CopyIs
import io.cortexkit.alfonso.bridge.DocumentText
import io.cortexkit.alfonso.bridge.NoteRow
import io.cortexkit.alfonso.bridge.OnDocument
import io.cortexkit.alfonso.bridge.OpenedNotes
import io.cortexkit.alfonso.bridge.Part
import io.cortexkit.alfonso.bridge.RowsFrom
import io.cortexkit.alfonso.bridge.Span
import io.cortexkit.alfonso.bridge.TextStands
import io.cortexkit.alfonso.bridge.documents.Kind
import io.cortexkit.alfonso.bridge.documents.Marked
import io.cortexkit.alfonso.bridge.documents.Piece
import io.cortexkit.alfonso.bridge.documents.Sign as OfKind
import io.cortexkit.alfonso.bridge.documents.State
import io.cortexkit.alfonso.bridge.documents.Trouble
import io.cortexkit.alfonso.bridge.notes.CannotOpen
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

private val CHANGE = listOf(
    "--- a/handout.md", "+++ b/handout.md", "@@ -5,3 +5,3 @@", " ## Two ways round", "-- The upper path follows the cliff garden.", "+- The upper path has no steps.", " ",
)

/** Texts in all their forms, and what can be pressed on them. */
class TextPagesTest : ScreenTest() {
    @Composable
    private fun Shown(paper: Paper?, notes: Notes? = null, heard: MutableList<Any> = ArrayList(), around: AroundPaper = io.cortexkit.alfonso.documents.around) =
        DocumentScreen(paper, notes, around, SampleFiles(), { heard += (it as? OnPaper.Document)?.what ?: it }, { heard += it })

    @Test
    fun code() = looks("51-code", Display.all, { comes() }) { Shown(script(line = 8)) }

    /** A long table of a post opens as a page of its own. When the post has changed meanwhile, there's nothing to open. */
    @Test
    fun `what can't be opened any more says so`() = looks("gone-before-it-came") { Shown(null, around = around.copy(isGone = true)) }

    /** A test has no window of Android's for the handles and the bar, so the words are seen without them. */
    @Test
    fun marking() = looks("65-marking", before = {
        comes(TITLE)
        onNodeWithText("A ramp of 8 m", substring = true).performTouchInput {
            down(Offset(115.dp.toPx(), 36.dp.toPx()))
            advanceEventTime(viewConfiguration.longPressTimeoutMillis + 100)
            move()
            moveTo(Offset(40.dp.toPx(), 60.dp.toPx()))
            up()
        }
    }) { Shown(markdown(), notes(listOf(railNote, stoneNote))) }

    @Test
    fun noted() = looks("source-notes", listOf(Display.Light, Display.Dark), { comes() }) {
        val text = "Entry is free, and no tickets are needed."
        val tint = listOf(Marked(Piece(3, 0), Span(0, text.length.toLong())))
        Shown(lines("notes.txt", listOf("# Tickets", "", text, "The gate opens at eight.")), notes(listOf(NoteRow(railNote.row, tint))))
    }

    @Test
    fun document() = looks("64-document", Display.all, { comes(TITLE) }) { Shown(markdown(), notes()) }

    /** What the types know besides the finished text. */
    @Test
    fun texts() {
        val name = "tide_table.py"
        looks("text-loading") { Shown(paper(page(name, State.Loading, size = 4_800_000, loaded = 1_200_000))) }
        looks("text-being-read") { Shown(paper(page(name, ready(Kind.Text)), text = DocumentText(3, TextStands.Coming, emptyList(), emptyList()))) }
        looks("text-empty") { Shown(lines("empty.txt", emptyList(), size = 0)) }
        looks("text-newer", before = { comes(TITLE) }) { Shown(markdown(newer = true)) }
        looks("text-growing", before = { comes(TITLE) }) { Shown(markdown(growing = true)) }
        looks("text-section", before = { comes() }) { Shown(lines("log.txt", List(30) { "10:${10 + it}  The gate at the old harbour was opened" }, count = 90_000, first = 40_001, section = Part(40_001, 40_031), size = 5_000_000, missing = 9_000)) }
        looks("text-change", listOf(Display.Light, Display.Dark), { comes() }) { Shown(lines("walk.diff", CHANGE, kind = Kind.Change)) }
        looks("text-table", before = { comes() }) { Shown(table()) }
        looks("text-web-source", before = { comes() }) { Shown(webSource()) }
    }

    /** Why somebody can't see it, and what can be done about that. */
    @Test
    fun others() {
        val name = "handout.docx"
        looks("52-other", Display.all) { Shown(paper(page(name, ready(Kind.Other(OfKind.Office)), 48_200))) }
        looks("other-package") { Shown(paper(page("walk.apk", ready(Kind.AppPackage), 12_400_000), offers("walk.apk", mayBeOpened = false))) }
        looks("other-large") { Shown(paper(page("harbour.tiff", State.Large(Kind.Other(OfKind.Picture), true), 96_000_000), offers = null)) }
        looks("other-large-share") { Shown(paper(page("walk.apk", State.Large(Kind.AppPackage, false), 96_000_000), offers = null)) }
        looks("other-being-written") { Shown(paper(page("harbour-morning.mp4", State.BeingWritten, null), offers = null)) }
        looks("other-link") { Shown(paper(page("Tide tables", State.Leads("https://tides.example/harbour/2026", null), null), offers = null)) }
        looks("other-gone") { Shown(paper(page(name, State.Failed(Trouble.Gone, canPass = false), null), offers = null)) }
        looks("other-away", listOf(Display.Light, Display.Large)) { Shown(paper(page(name, State.Failed(Trouble.NotReachable, canPass = true), null), offers = null)) }
        looks("other-refused") { Shown(paper(page(null, State.Failed(Trouble.Refused("later"), canPass = true), null), offers = null)) }
        looks("other-too-large") { Shown(paper(page(name, State.Failed(Trouble.TooLarge, canPass = false), 96_000_000), offers = null)) }
        looks("notes-cannot") { Shown(null, notes(emptyList(), opened = OpenedNotes.Cannot(CannotOpen.NotOnThePhone))) }
    }

    /** An artifact from the list of a Fonso. The row knows little of it, and no question and no chat stands behind it, so there's nothing about notes. */
    @Test
    fun artifacts() {
        fun without(paper: Paper) = paper.copy(news = paper.news.copy(page = paper.news.page.copy(name = null, web = null)))
        fun asPage(state: State) = page("harbour-map.html", state, 2_100).copy(web = webSource().news.page.web)
        looks("artifact-only-source", before = { comes() }) { Shown(without(webSource())) }
        looks("artifact-no-name", before = { comes() }) { Shown(webSource().let { it.copy(news = it.news.copy(page = it.news.page.copy(name = null))) }) }
        looks("artifact-no-web-view", before = { comes() }) { Shown(webSource(), around = around.copy(canShowPages = false)) }
        looks("artifact-gone") { Shown(paper(page("Harbour map", State.Failed(Trouble.Gone, canPass = false), null), offers = null)) }
        looks("artifact-gone-no-name") { Shown(paper(page(null, State.Failed(Trouble.Gone, canPass = false), null), offers = null)) }
        looks("artifact-not-offered", listOf(Display.Light, Display.Large)) { Shown(paper(page("Harbour map", State.Failed(Trouble.NotOffered, canPass = false), null), offers = null)) }
        looks("artifact-page-loading") { Shown(paper(asPage(State.Loading), offers = null)) }
        looks("artifact-page-no-source") { Shown(paper(asPage(State.Failed(Trouble.NotReachable, canPass = true)), offers = null)) }
        looks("artifact-page-versions", before = { comes() }) { Shown(webSource(), notes(listOf(railNote), versions = versions)) }
    }

    /** The computer doesn't have the file any more, and what is shown is the phone's own copy. */
    @Test
    fun `the source is gone`() {
        looks("gone-text", Display.all, { comes(TITLE) }) { Shown(markdown().withoutSource()) }
        looks("gone-code", before = { comes() }) { Shown(script().withoutSource()) }
        looks("gone-other", listOf(Display.Light, Display.Large, Display.Small)) { Shown(paper(page("handout.docx", ready(Kind.Other(OfKind.Office)), 48_200)).withoutSource()) }
    }

    @Test
    fun `a sentence that comes above the text moves nothing under the eyes, and at the beginning it comes into sight`() {
        var paper by androidx.compose.runtime.mutableStateOf(markdown(List(12) { handout() }.flatten()))
        val gone = "The file isn’t there anymore."
        screen({ Shown(paper) }) {
            comes(TITLE)
            onRoot().performTouchInput {
                down(center)
                repeat(10) { moveBy(Offset(0f, -90f)) }
                advanceEventTime(500)
                up()
            }
            waitForIdle()
            fun places() = onAllNodesWithText("Two ways round").fetchSemanticsNodes().map { it.boundsInRoot.top }
            val before = places()
            paper = paper.withoutSource()
            waitForIdle()
            assertEquals(before, places())
        }
        paper = lines("log.txt", List(200) { "line ${it + 1}" })
        screen({ Shown(paper) }) {
            comes()
            onRoot().performTouchInput { swipeUp(bottom - 100, top + 300, 400) }
            waitForIdle()
            fun first() = onAllNodesWithText("Line ", substring = true).fetchSemanticsNodes().first().let { it.config[androidx.compose.ui.semantics.SemanticsProperties.Text] to it.boundsInRoot.top }
            val before = first()
            paper = paper.withoutSource()
            waitForIdle()
            assertEquals(before, first())
        }
        for (short in listOf(markdown(), script())) {
            paper = short
            screen({ Shown(paper) }) {
                comes()
                onAllNodesWithText(gone, substring = true).assertCountEquals(0)
                paper = paper.withoutSource()
                waitForIdle()
                onNodeWithText(gone, substring = true).assertExists()
            }
        }
    }

    @Test
    fun `of a file that is gone nobody is offered a newer version`() = screen({ Shown(markdown(newer = true).withoutSource()) }) {
        comes(TITLE)
        onAllNodesWithText("Show the newer version").assertCountEquals(0)
    }

    @Test
    fun `a page of the web can be chosen while its source can't be shown, and never on a phone that shows none`() {
        val heard = ArrayList<Any>()
        val lost = paper(page("harbour-map.html", State.Failed(Trouble.NotReachable, canPass = true), null).copy(web = webSource().news.page.web), offers = null)
        screen({ Shown(lost, heard = heard) }) {
            onNodeWithText("Page").performTouchInput { click() }
            assertEquals(listOf<Any>(ToPaper.AsPage), heard)
        }
        screen({ Shown(lost, around = around.copy(canShowPages = false)) }) { onAllNodesWithText("Page").assertCountEquals(0) }
    }

    @Test
    fun `everything that can go wrong has words, and only what can pass is tried again`() {
        val again = listOf(Trouble.KeepsChanging, Trouble.Damaged, Trouble.NotStored, Trouble.NotReachable, Trouble.Refused("x"))
        val never = listOf(Trouble.Gone, Trouble.Denied, Trouble.TooLarge, Trouble.NotOffered, Trouble.Unpaired)
        for (why in again + never) {
            val heard = ArrayList<Any>()
            screen({ Shown(paper(page("walk.md", State.Failed(why, canPass = why in again), null), offers = null), heard = heard) }) {
                onAllNodesWithText("Try again").assertCountEquals(if (why in again) 1 else 0)
                if (why !in again) return@screen
                onNodeWithText("Try again").performTouchInput { click() }
                assertEquals(listOf<Any>(OnDocument.TryAgain), heard)
            }
        }
    }

    @Test
    fun `a long file asks for the lines that will be seen soon and for no others`() {
        val heard = ArrayList<Any>()
        val file = lines("log.txt", List(200) { "line ${it + 1}" }, count = 90_000, size = 5_000_000)
        screen({ Shown(file, heard = heard) }) {
            assertEquals("a screen has not yet come near the end", emptyList<Any>(), heard)
            onNodeWithText("Line 3, line 3").assertExists()
            onRoot().performTouchInput { repeat(8) { swipeUp(bottom - 100, top + 300, 40) } }
            waitForIdle()
            assertEquals(OnDocument.Rows(3, RowsFrom.At(201)), heard.first())
            assertEquals("the same ones aren't asked for twice", heard.distinct(), heard)
        }
    }

    @Test
    fun `lines go sideways together and the numbers stay`() {
        val file = lines("wide.txt", List(30) { "x".repeat(400) })
        looks("text-sideways", before = {
            comes()
            onRoot().performTouchInput { swipeLeft(right - 60, left + 60, 40) }
            comes()
        }) { Shown(file) }
    }

    @Test
    fun `a section offers what lies above and below it`() {
        val heard = ArrayList<Any>()
        screen({ Shown(lines("log.txt", List(5) { "line" }, count = 90, first = 41, section = Part(41, 46)), heard = heard) }) {
            onNodeWithText("Show more above").performTouchInput { click() }
            onNodeWithText("Show more below").performTouchInput { click() }
            assertEquals(listOf<Any>(OnDocument.MoreAbove(3), OnDocument.MoreBelow(3)), heard)
        }
    }

    @Test
    fun `the newer version is a tap away, and the page of the web, too`() {
        val heard = ArrayList<Any>()
        screen({ Shown(markdown(newer = true), heard = heard) }) {
            comes(TITLE)
            onNodeWithText("Show the newer version").performTouchInput { click() }
            assertEquals(listOf<Any>(OnDocument.ShowNewer), heard)
        }
        heard.clear()
        screen({ Shown(webSource(), heard = heard) }) {
            onNodeWithText("Page").performTouchInput { click() }
            assertEquals(listOf<Any>(ToPaper.AsPage), heard)
        }
    }

    @Test
    fun `sharing waits for the copy that the core makes and says so on the button`() {
        val heard = ArrayList<Any>()
        var paper by androidx.compose.runtime.mutableStateOf(script())
        screen({ Shown(paper, heard = heard) }) {
            onNodeWithContentDescription("Share").performTouchInput { click() }
            assertEquals(listOf<Any>(OnDocument.Copy), heard)
            paper = paper.copy(news = paper.news.copy(copy = CopyIs.There("/cache/tide_table.py")))
            waitForIdle()
            assertEquals(ToPaper.Share("/cache/tide_table.py", paper.news.offers), heard.last())
            assertEquals(2, heard.size)
        }
    }

    @Test
    fun `the cross closes it`() {
        val heard = ArrayList<Any>()
        screen({ Shown(script(), heard = heard) }) {
            onNodeWithContentDescription("Close").performTouchInput { click() }
            assertEquals(listOf<Any>(ToPaper.Close), heard)
        }
    }
}

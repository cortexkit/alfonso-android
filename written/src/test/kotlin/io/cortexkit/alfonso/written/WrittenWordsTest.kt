package io.cortexkit.alfonso.written

import android.content.ClipboardManager
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.click
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipe
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.Ink
import io.cortexkit.alfonso.bridge.words.ListItem
import io.cortexkit.alfonso.bridge.words.Misled
import io.cortexkit.alfonso.bridge.words.Numbered
import io.cortexkit.alfonso.bridge.words.Style
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.bridge.words.Written
import io.cortexkit.alfonso.diagram.Diagrams
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.robolectric.RuntimeEnvironment

private val people = PeopleOf { FaceOf("creature", 0xff7a6bb0.toInt()) }

/** One for all tests: it's slow only once. */
private val diagrams = Diagrams()

@Composable
internal fun OnPage(words: Written, look: WordsLook = WordsLook.Body, does: (OnWords) -> Unit = {}) = CompositionLocalProvider(LocalDiagrams provides { diagrams }) {
    Column(Modifier.padding(start = 16.dp, end = 16.dp, top = 40.dp)) { WrittenWords(words, look, OpensWhat.WebOnly, people, does = does) }
}

class WrittenWordsTest : ScreenTest() {
    private val counts = Counts()

    @After
    fun countsNothing() {
        Counts.now = null
    }

    private fun Written.from(first: Int, last: Int = blocks.size) = copy(blocks = blocks.subList(first, minOf(last, blocks.size)))

    // How it looks

    @Test
    fun `a table and badges`() = looks("table-and-badges", Display.all) { OnPage(Replies["192-table-and-badges"].words) }

    /** The colors are written down here, because the core brings them by a way of their own. */
    @Test
    fun `code and a callout`() = looks("code-and-callout", Display.all) {
        val words = Replies["193-code-and-callout"].words
        val colored = words.blocks.map { one ->
            val code = one.block as? Block.Code ?: return@map one
            var text = code.text
            for ((part, ink) in listOf("<section" to Ink.Keyword, "id" to Ink.Attribute, "\"times\"" to Ink.String, "<h2>" to Ink.Keyword, "</h2>" to Ink.Keyword, "<p>" to Ink.Keyword, "</section>" to Ink.Keyword)) {
                text = text.with(part, Style.Ink(ink))
            }
            Numbered(one.number, code.copy(text = text))
        }
        OnPage(words.copy(blocks = colored))
    }

    @Test
    fun `a diagram and a card for a link`() {
        // The first one takes longer than a page waits, because its library has to be loaded.
        for (isDark in listOf(false, true)) diagrams.draw((Replies["194-diagram-and-card"].words.blocks[1].block as Block.Code).text.text, 304f, isDark)
        looks("diagram-and-card", listOf(Display.Light, Display.Dark)) { OnPage(Replies["194-diagram-and-card"].words) }
    }

    @Test
    fun `lists in lists`() = looks("inside-lists", listOf(Display.Light, Display.Large)) { OnPage(Replies["inside-of-each-other"].words.from(0, 3)) }

    @Test
    fun `cards, a rule and badges`() = looks("inside-cards", listOf(Display.Light, Display.Dark)) { OnPage(Replies["inside-of-each-other"].words.from(3)) }

    @Test
    fun `from right to left`() = looks("from-right-to-left", listOf(Display.Light, Display.Small)) { OnPage(Replies["from-right-to-left"].words) }

    @Test
    fun `other scripts and long words`() = looks("other-scripts") { OnPage(Replies["other-scripts"].words) }

    @Test
    fun `the looks of words`() = looks("looks", listOf(Display.Light, Display.Dark)) {
        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
            for (look in WordsLook.entries) OnPage(Replies["195-marked-words"].words.from(0, if (look == WordsLook.Voice) 1 else 2), look)
        }
    }

    // What it does

    /** No word is missing, also not one in a list inside of a quote. A list is one stop for TalkBack, which says the bullet, too. */
    @Test
    fun `all words are there`() {
        val list = Block.List(null, listOf(ListItem(null, listOf(said("Length: 1.9 km")))))
        val written = Written(listOf(Numbered(1, said("The upper path.")), Numbered(2, Block.Rule), Numbered(5, Block.Quote(listOf(list)))), null)
        screen({ Column { WrittenWords(written) {} } }) {
            onNodeWithText("The upper path.").assertIsDisplayed()
            onNodeWithText("bullet, Length: 1.9 km").assertIsDisplayed()
        }
    }

    /** A card can be as wide as its words. What needs all of its room still gets it. */
    @Test
    fun `narrow words are as wide as their longest line`() {
        fun wide(words: Written): Float {
            var width = 0f
            screen({ Column { Column(Modifier.testTag("words")) { WrittenWords(words, opens = OpensWhat.WebOnly, isNarrow = true) {} } } }) { width = onNodeWithTag("words").fetchSemanticsNode().size.width.toFloat() }
            return width
        }
        val short = wide(written(said("Two words")))
        assertTrue("$short", short in 100f..400f)
        assertTrue(wide(written(said("Two words"), said("Two words, and three more"))) > short)
        assertEquals(1080f, wide(written(said("Two words"), Block.Rule)))
        assertEquals(1080f, wide(written(said("שלום"))))
    }

    private val linked = written(Block.Paragraph(styled("See the survey for the times", 8..13 to Style.Link(Target.Web("https://harbour.example/survey", null), false))))

    @Test
    fun `a tap on a link opens it, and a long press shows where it leads`() {
        val heard = ArrayList<OnWords>()
        screen({ OnPage(linked) { heard += it } }) {
            val words = onNodeWithText("See the survey for the times")
            words.performTouchInput { click(Offset(75.dp.toPx(), 12.dp.toPx())) }
            assertEquals(listOf(OnWords.Opens(Target.Web("https://harbour.example/survey", null))), heard)
            words.performTouchInput { click(Offset(190.dp.toPx(), 12.dp.toPx())) }
            assertEquals("a tap on words does nothing", 1, heard.size)
            words.performTouchInput { longClick(Offset(75.dp.toPx(), 12.dp.toPx())) }
            waitForIdle()
            onNodeWithContentDescription("https://harbour.example/survey").assertExists()
            onNodeWithText("Copy link").performClick()
            waitForIdle()
            assertEquals("https://harbour.example/survey", copied())
        }
    }

    @Test
    fun `a long press on a misleading link still shows the address and its Open entry hands on the whole target`() {
        val target = Target.Web(
            "https://tickets.elsewhere.example/login?next=%2Fferry",
            Misled("ferry.harbour.example", "tickets.elsewhere.example", "https://tickets.elsewhere.example/login?next=%2Fferry"),
        )
        val words = written(Block.Paragraph(styled("Ferry times", 0..9 to Style.Link(target, false))))
        val heard = ArrayList<OnWords>()
        screen({ OnPage(words) { heard += it } }) {
            val text = onNodeWithText("Ferry times")
            text.performTouchInput { click(Offset(40.dp.toPx(), 12.dp.toPx())) }
            assertEquals(listOf(OnWords.Opens(target)), heard)
            heard.clear()
            text.performTouchInput { longClick(Offset(40.dp.toPx(), 12.dp.toPx())) }
            waitForIdle()
            onNodeWithContentDescription("https://tickets.elsewhere.example/login?next=%2Fferry").assertExists()
            onNodeWithText("Open").performClick()
            waitForIdle()
            assertEquals(listOf(OnWords.Opens(target)), heard)
        }
    }

    @Test
    fun `a tap on a diagram asks for its page`() {
        val words = Replies["194-diagram-and-card"].words
        diagrams.draw((words.blocks[1].block as Block.Code).text.text, 304f, false)
        val heard = ArrayList<OnWords>()
        screen({ OnPage(words) { heard += it } }) {
            onNodeWithText("Diagram, ", substring = true).performTouchInput { click(Offset(100.dp.toPx(), 100.dp.toPx())) }
            onNodeWithText("Tide tables for the harbour", substring = true).performTouchInput { click(Offset(200.dp.toPx(), 60.dp.toPx())) }
        }
        assertEquals(listOf(OnWords.Diagram(words.blocks[1].number), OnWords.Opens(Target.Web("https://tides.example/harbour", null))), heard)
    }

    private fun copied() = RuntimeEnvironment.getApplication().getSystemService(ClipboardManager::class.java).primaryClip?.getItemAt(0)?.text.toString()

    @Test
    fun `code is copied, and moves sideways without being measured or composed`() {
        val line = "Upper path: 35 minutes, dry at every tide, and the bench is halfway"
        val code = written(Block.Code("sh", StyledText(line, emptyList()), null))
        screen({ OnPage(code) }) {
            val node = onNodeWithText("Code, sh, 1 line, $line")
            node.performTouchInput { click(Offset(right - 30.dp.toPx(), 14.dp.toPx())) }
            assertEquals(line, copied())
            Counts.now = counts
            node.performTouchInput { swipe(Offset(right - 20f, 45.dp.toPx()), Offset(60f, 45.dp.toPx())) }
            draw()
            assertEquals(0, counts.blocks.get())
            assertTrue("it was drawn", counts.pieces > 0)
        }
    }

    @Test
    fun `a post that comes back into sight isn't measured again`() {
        val words = written(said("A post in a room"))
        var isSeen by mutableStateOf(true)
        screen({ if (isSeen) OnPage(words) }) {
            isSeen = false
            waitForIdle()
            Counts.now = counts
            isSeen = true
            waitForIdle()
            onNodeWithText("A post in a room").assertIsDisplayed()
            assertEquals(0, counts.blocks.get())
        }
    }

    @Test
    fun `one more word measures one block and draws one piece`() {
        val before = List(40) { Numbered(it + 1L, said("Some words of the paragraph $it")) }
        var words by mutableStateOf(Written(before, null))
        screen({ OnPage(words) }) {
            draw()
            Counts.now = counts
            words = Written(before.dropLast(1) + Numbered(40, said("Some words of the paragraph 39 more")), null)
            waitForIdle()
            assertEquals(1, counts.blocks.get())
            assertEquals(1, counts.texts.get())
            counts.pieces = 0
            draw()
            val first = counts.pieces
            counts.pieces = 0
            draw()
            assertEquals("the others are as they were", 1, first - counts.pieces)
        }
    }
}

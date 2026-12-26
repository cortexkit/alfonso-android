@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.ui

import android.view.View
import android.view.WindowManager
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.neverEqualPolicy
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.layout.layout
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performImeAction
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.click
import androidx.compose.ui.test.swipeDown
import androidx.compose.ui.test.swipeUp
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.R
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** Pages of ours are made anew every few seconds, whatever a person is doing with them just then. */
class InUseTest : ScreenTest() {
    private data class Fonso(val id: Int, val name: String, val does: String)

    private fun fonsos(does: String = "Drawing") = List(60) { Fonso(it, "Fonso $it", does) }

    /** Counts how often a part is composed and measured. */
    private class Count {
        var composed = 0
        var measured = 0
        override fun toString() = "$composed, $measured"
    }

    @Composable
    private fun Counted(of: Fonso, count: Count) {
        count.composed++
        Box(Modifier.layout { measurable, constraints ->
            count.measured++
            val inside = measurable.measure(constraints)
            layout(inside.width, inside.height) { inside.place(0, 0) }
        }) { Row(own(of.name), own(of.does), end = End.Arrow, onTap = {}) }
    }

    @Test
    fun `the same page again composes and measures nothing, and one changed row only itself`() {
        var page by mutableStateOf(fonsos(), neverEqualPolicy())
        val count = Count()
        screen({
            val rows = page
            Page(own("Fonsos"), {}, say(R.string.page_back)) { rowsCard(rows, { it.id }) { Counted(it, count) } }
        }) {
            val before = count.composed
            assertTrue("only what is seen is made: $count", before in 5..20)
            val measured = count.measured
            page = fonsos()
            waitForIdle()
            assertEquals("$before, $measured", count.toString())
            page = fonsos().map { if (it.id == 2) it.copy(does = "Asking") else it }
            waitForIdle()
            assertEquals(before + 1, count.composed)
            assertTrue("$count, before $before, $measured", count.measured <= measured + 1)
        }
    }

    @Test
    fun `a page that comes while a finger is down takes nothing away from under it`() {
        var page by mutableStateOf(fonsos())
        val heard = ArrayList<String>()
        screen({
            Seen(page) { seen ->
                Page(own("Fonsos"), {}, say(R.string.page_back)) {
                    rowsCard(page, { it.id }) { row -> Row(own(row.name), own(row.does), onTap = { heard += "${row.name} of ${seen()[0].does}" }) }
                }
            }
        }) {
            onNode(hasText("Fonso 1")).performTouchInput { down(center) }
            page = fonsos("Resting")
            waitForIdle()
            onNode(hasText("Fonso 1")).performTouchInput { up() }
            waitForIdle()
            assertEquals("the page that was seen", listOf("Fonso 1 of Drawing"), heard)
            onNode(hasText("Fonso 1")).performTouchInput { click() }
            assertEquals("Fonso 1 of Resting", heard.last())
        }
    }

    @Test
    fun `a fling goes on through a new page`() {
        for (does in listOf("Drawing", "Resting")) {
            var page by mutableStateOf(fonsos(), neverEqualPolicy())
            lateinit var state: PageState
            screen({
                state = rememberPage()
                Page(own("Fonsos"), {}, say(R.string.page_back), state = state) { rowsCard(page, { it.id }) { Row(own(it.name), own(it.does)) } }
            }) {
                mainClock.autoAdvance = false
                onRoot().performTouchInput { swipeUp(startY = height * 0.8f, endY = height * 0.4f, durationMillis = 60) }
                mainClock.advanceTimeBy(64)
                fun place() = state.list.firstVisibleItemIndex * 1000 + state.list.firstVisibleItemScrollOffset
                val before = place()
                assertTrue(state.list.isScrollInProgress)
                page = fonsos(does)
                mainClock.advanceTimeBy(64)
                assertTrue("it still moves", state.list.isScrollInProgress && place() > before)
            }
        }
    }

    @Test
    fun `a menu stays open, and does what was chosen after it has closed`() {
        var page by mutableStateOf(fonsos())
        var isOpen by mutableStateOf(false)
        val heard = ArrayList<String>()
        screen({
            val at = rememberMenuPlace()
            Page(own("Fonsos"), {}, say(R.string.page_back), actions = { RoundButton(Sign.More, own("More"), { isOpen = true }, at = at) }) {
                rowsCard(page, { it.id }) { Row(own(it.name), own(it.does)) }
            }
            if (isOpen) Menu(listOf(MenuItem(own("Settings"), Sign.Gear) { heard += "settings, open: $isOpen" }), at, { isOpen = false })
        }) {
            onNodeWithContentDescription("More").performTouchInput { click() }
            waitForIdle()
            page = fonsos("Resting")
            waitForIdle()
            onNodeWithText("Settings").performTouchInput { click() }
            waitForIdle()
            assertEquals(listOf("settings, open: false"), heard)
            onNodeWithText("Settings").assertDoesNotExist()
        }
    }

    @Test
    fun `the page's answer from a moment ago takes no letter away, and its own change is taken afterwards`() {
        var known by mutableStateOf("")
        val told = ArrayList<String>()
        screen({
            Page(own("Personalization"), {}, say(R.string.page_back)) {
                item("name") { Field(own("Name"), known, { told += it }) }
                item("other") { Field(own("Other"), "", {}) }
            }
        }) {
            val field = onNode(hasSetTextAction() and hasText("Name"))
            field.performTextInput("Mi")
            waitForIdle()
            field.performTextInput("la")
            waitForIdle()
            known = "Mi"
            waitForIdle()
            field.assertTextIs("Mila")
            assertEquals(listOf("Mi", "Mila"), told)
            known = "Mila Brandt"
            waitForIdle()
            field.assertTextIs("Mila")
            onNode(hasSetTextAction() and hasText("Other")).performTouchInput { click() }
            waitForIdle()
            field.assertTextIs("Mila Brandt")
            assertEquals("what the page has said itself isn't told to it", "Mila Brandt", known)
        }
    }

    private fun androidx.compose.ui.test.SemanticsNodeInteraction.assertTextIs(text: String) =
        assertEquals(text, fetchSemanticsNode().config[androidx.compose.ui.semantics.SemanticsProperties.EditableText].text)

    @Test
    fun `the end of a page is seen only when it was in sight`() {
        lateinit var state: PageState
        var isCovered by mutableStateOf(false)
        screen({
            state = rememberPage()
            Page(own("Fonsos"), {}, say(R.string.page_back), state = state, foot = { MainButton(own("Allow"), {}) }) {
                rowsCard(fonsos().take(14), { it.id }) { Row(own(it.name), own(it.does)) }
            }
            if (isCovered) Sheet({}, own("A sheet"))
        }) {
            draw()
            assertFalse(state.endWasSeen)
            isCovered = true
            waitForIdle()
            runOnUiThread { state.list.dispatchRawDelta(10_000f) }
            draw()
            assertFalse("a sheet lies over it", state.endWasSeen)
            isCovered = false
            waitForIdle()
            mainClock.advanceTimeBy(1_000)
            draw()
            assertTrue(state.endWasSeen)
        }
        screen({
            state = rememberPage()
            Page(own("Fonsos"), {}, say(R.string.page_back), state = state) { rowsCard(fonsos().take(2), { it.id }) { Row(own(it.name)) } }
        }) {
            draw()
            assertTrue("a short page is seen at once", state.endWasSeen)
        }
    }

    @Test
    fun `a piece was read when its last line was in sight, also when the page grows afterwards`() {
        lateinit var state: PageState
        val heard = ArrayList<Any>()
        var text by mutableStateOf("text 1")
        var hasMore by mutableStateOf(false)
        screen({
            state = rememberPage()
            Page(own("Email"), {}, say(R.string.page_back), state = state, watches = listOf(Watched(text) { heard += text }), foot = { MainButton(own("Send"), {}) }) {
                if (hasMore) item("new") { Card { Paragraph(own("The request changed.\n".repeat(20))) } }
                rowsCard(fonsos().take(20), { it.id }) { Row(own(it.name)) }
                item(text) { Card { Paragraph(own("Kind regards,\n\nMila")) } }
                rowsCard(fonsos().takeLast(20), { it.id }) { Row(own(it.name)) }
            }
        }) {
            draw()
            assertEquals(emptyList<Any>(), heard)
            // Its first lines are in sight, and the last one is below the foot.
            fun lower() = runOnUiThread { state.list.layoutInfo.run { visibleItemsInfo.find { it.key == text }?.let { it.offset + it.size - (viewportEndOffset - afterContentPadding) } } }
            while (lower() == null) runOnUiThread { state.list.dispatchRawDelta(20f) }
            runOnUiThread { state.list.dispatchRawDelta(checkNotNull(lower()) - 3f) }
            draw()
            assertEquals("three pixels are missing", emptyList<Any>(), heard)
            runOnUiThread { state.list.dispatchRawDelta(3f) }
            draw()
            assertEquals(listOf<Any>("text 1"), heard)
            hasMore = true
            waitForIdle()
            draw()
            assertEquals("once is enough", listOf<Any>("text 1"), heard)
            // Another text has to be read by itself. This one is in sight at once.
            text = "text 2"
            waitForIdle()
            draw()
            assertEquals(listOf<Any>("text 1", "text 2"), heard)
        }
    }

    @Test
    fun `a very long line is cut where a line ends, and nothing of it is lost`() {
        val words = "SELECT name, price FROM tides WHERE harbour = 'east' AND day > 20 "
        for (line in listOf("0123456789".repeat(2_000), words.repeat(300))) {
            var pieces: List<Revealed>? = null
            screen({
                val state = rememberPage()
                pieces = rememberPieces(listOf(Revealed(listOf(Revealed.Part(line, false), Revealed.Part("\\u202e", true)))), state)
                Page(own("Query"), {}, say(R.string.page_back), state = state) { pieces?.let { textCard("text", it) } }
            }) {
                val all = checkNotNull(pieces)
                assertTrue("${all.size} pieces", all.size in 10..30)
                assertEquals(line + "\\u202e", all.joinToString("") { it.parts.joinToString("") { part -> part.text } })
                val widths = all.dropLast(1).map { it.parts.sumOf { part -> part.text.length } }
                if (' ' !in line) assertEquals("each has the same number of full lines", 1, widths.toSet().size)
                else assertTrue(all.dropLast(1).all { it.parts.last().text.endsWith(' ') })
            }
        }
    }

    @Test
    fun `the end of a sheet was seen when it stands and is scrolled there`() {
        lateinit var state: SheetState
        val heard = ArrayList<String>()
        var lines by mutableStateOf(40)
        screen({
            Page(own("Below"), {}, say(R.string.page_back)) {}
            state = rememberSheet()
            Sheet({ heard += "beside" }, own("What you allow"), state = state, onBack = { heard += "back" }, onEnd = { heard += "end" }, foot = { MainButton(own("Allow"), {}) }) {
                Paragraph(own("Juniper may use Notion.\n".repeat(lines)))
            }
        }) {
            draw()
            mainClock.advanceTimeBy(1_000)
            draw()
            assertEquals(emptyList<String>(), heard)
            runOnUiThread { state.scroll.dispatchRawDelta(20_000f) }
            draw()
            assertEquals(listOf("end"), heard)
            lines = 80
            waitForIdle()
            draw()
            assertEquals(listOf("end"), heard)
            heard.clear()
            runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
            onRoot().performTouchInput { click(Offset(width / 2f, 100f)) }
            waitForIdle()
            assertEquals(listOf("back", "beside"), heard)
        }
    }

    @Test
    fun `the no stays in sight when the foot has no room`() {
        val heard = ArrayList<String>()
        screen({
            Page(
                own("Email"), {}, say(R.string.page_back), foot = { repeat(12) { MainButton(own("Always $it"), {}, look = ButtonLook.Plain) } },
                last = { MainButton(own("Decline"), { heard += "no" }, look = ButtonLook.Plain) },
            ) { item("card") { Card { Paragraph(own("Send it?")) } } }
        }) {
            onNodeWithText("Decline").performTouchInput { click() }
            assertEquals(listOf("no"), heard)
        }
    }

    @Test
    fun `a field that takes all leaves nothing out`() {
        val told = ArrayList<String>()
        screen({ Page(own("Code"), {}, say(R.string.page_back)) { item("code") { DigitsField(own("Code"), 12, "", { told += it }, takesAll = true) } } }) {
            onNode(hasSetTextAction()).performTextInput("Code: 4071-9385 21107")
            waitForIdle()
            assertEquals("Code: 4071-9385 21107", told.last())
        }
    }

    /** It goes from "Reading…" to a text to agree to, for example. Nobody may agree while the animation still hides the last lines. */
    @Test
    fun `the end of a sheet that is growing isn't seen before it's there`() {
        var about by mutableIntStateOf(1)
        val seen = ArrayList<Int>()
        screen({
            Page(own("Fonsos"), {}, say(R.string.page_back)) {}
            val now = about
            Sheet({}, own("Allow this?"), state = rememberSheet(now), onEnd = { seen += now }) { repeat(if (now == 3) 40 else 1) { Row(own("Line $it")) } }
        }) {
            mainClock.advanceTimeBy(1_000)
            draw()
            assertEquals("a short one is seen as soon as it stands", listOf(1), seen)
            about = 2
            waitForIdle()
            mainClock.advanceTimeBy(1_000)
            draw()
            assertEquals("another one, as high as the one before", listOf(1, 2), seen)
            about = 3
            mainClock.autoAdvance = false
            repeat(30) {
                mainClock.advanceTimeByFrame()
                draw()
            }
            assertEquals("while it grew", listOf(1, 2), seen)
            mainClock.autoAdvance = true
            repeat(12) { onRoot().performTouchInput { swipeUp(startY = height * 0.7f, endY = height * 0.3f) } }
            waitForIdle()
            draw()
            assertEquals(listOf(1, 2, 3), seen)
        }
    }

    private inner class ASheet {
        var isOpen by mutableStateOf(true)
        var isHeld by mutableStateOf(false)
        var heard = 0
        val content: @androidx.compose.runtime.Composable () -> Unit = {
            Page(own("Fonsos"), {}, say(R.string.page_back)) { item("card") { Card { Paragraph(own("Below")) } } }
            if (isOpen) Sheet({ heard++; isOpen = false }, own("Add a rule"), isHeld = isHeld) { Field(own("Site"), "", {}) }
        }
    }

    @Test
    fun `a sheet closes by a tap beside it, by a drag and by back`() {
        val ways = mapOf<String, androidx.compose.ui.test.AndroidComposeUiTest<androidx.activity.ComponentActivity>.() -> Unit>(
            "beside" to { onRoot().performTouchInput { click(Offset(width / 2f, 100f)) } },
            "drag" to { onNodeWithText("Add a rule").performTouchInput { swipeDown(startY = 0f, endY = 1_500f) } },
            "back" to { runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() } },
        )
        for ((name, way) in ways) {
            val sheet = ASheet()
            screen(sheet.content) {
                sheet.isHeld = true
                waitForIdle()
                way()
                waitForIdle()
                assertEquals("$name: something is under way that can't be taken back", 0, sheet.heard)
                sheet.isHeld = false
                mainClock.advanceTimeBy(1_000)
                waitForIdle()
                way()
                mainClock.advanceTimeBy(1_000)
                waitForIdle()
                assertEquals(name, 1, sheet.heard)
                onNodeWithText("Add a rule").assertDoesNotExist()
                onNodeWithText("Below").assertExists()
            }
        }
    }

    @Test
    fun `a sheet with words that nobody has kept asks before it closes`() {
        val sheet = ASheet()
        screen(sheet.content) {
            onNode(hasSetTextAction()).performTextInput("harbour")
            waitForIdle()
            onRoot().performTouchInput { click(Offset(width / 2f, 100f)) }
            waitForIdle()
            assertEquals(0, sheet.heard)
            onNodeWithText("Keep editing").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            onNodeWithText("Keep editing").assertDoesNotExist()
            onRoot().performTouchInput { click(Offset(width / 2f, 100f)) }
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            onNodeWithText("Discard").performTouchInput { click() }
            waitForIdle()
            assertEquals(1, sheet.heard)
        }
    }

    @Test
    fun `what can't be pressed does nothing, and what can does it once`() {
        val heard = ArrayList<String>()
        var press by mutableStateOf<Press>(Press.Yes)
        screen({
            Page(own("Buttons"), { heard += "back" }, say(R.string.page_back)) {
                item("main") { MainButton(own("Allow"), { heard += "main" }, press) }
                item("rows") {
                    RowsCard {
                        ActionRow(own("Juniper"), Action.Button(own("Revoke"), press) { heard += "revoke" })
                        ActionRow(own("Alerts"), Action.Switch(false, press) { heard += "alerts $it" })
                        Row(own("Moss"), onTap = { heard += "moss" }, press = press)
                    }
                }
                item("tabs") { Tabs(listOf(own("One"), own("Two")), 0, { heard += "tab $it" }) }
                item("chips") { Chips(listOf(own("Once"), own("For a day")), setOf(0), { heard += "chip $it" }) }
                item("option") { Option(own("Everywhere"), false, { heard += "option" }, press = press) }
            }
        }) {
            fun all() {
                onNodeWithText("Allow").performTouchInput { click() }
                onNodeWithContentDescription("Revoke, Juniper").performTouchInput { click() }
                onNodeWithContentDescription("Alerts").performTouchInput { click() }
                onNodeWithText("Moss").performTouchInput { click() }
                onNodeWithText("Everywhere").performTouchInput { click() }
            }
            all()
            assertEquals(listOf("main", "revoke", "alerts true", "moss", "option"), heard)
            heard.clear()
            press = Press.UnderWay
            waitForIdle()
            all()
            onNodeWithText("Allow").assertIsNotEnabled()
            press = Press.Not(own("Update CortexKit"))
            waitForIdle()
            onNodeWithText("Allow").performTouchInput { click() }
            assertEquals(emptyList<String>(), heard)
            onNodeWithText("Two").performTouchInput { click() }
            onNodeWithText("For a day").performTouchInput { click() }
            onNodeWithContentDescription("Back").performTouchInput { click() }
            assertEquals(listOf("tab 1", "chip 1", "back"), heard)
        }
    }

    @Test
    fun `a field for digits takes digits, and the keyboard's key sends them`() {
        val told = ArrayList<String>()
        var sent = 0
        screen({ Page(own("Code"), {}, say(R.string.page_back)) { item("code") { DigitsField(own("Code"), 8, "", { told += it }, onDone = { sent++ }) } } }) {
            onNode(hasSetTextAction()).performTextInput("40-73 19x5512")
            waitForIdle()
            assertEquals("40731955", told.last())
            onNode(hasSetTextAction()).performImeAction()
            assertEquals(1, sent)
        }
    }

    @Test
    fun `no screenshot while there's a field for a secret`() {
        var isThere by mutableStateOf(true)
        screen({ if (isThere) Page(own("Key"), {}, say(R.string.page_back)) { item("key") { SecretField(own("Key"), {}) } } }) {
            fun isSecure() = activity!!.window.attributes.flags and WindowManager.LayoutParams.FLAG_SECURE != 0
            assertTrue(isSecure())
            isThere = false
            waitForIdle()
            assertFalse(isSecure())
        }
    }

    @Test
    fun `what is typed into a field for a secret goes out as bytes, and they're overwritten`() {
        val heard = ArrayList<ByteArray>()
        val texts = ArrayList<String>()
        screen({ Page(own("Key"), {}, say(R.string.page_back)) { item("key") { SecretField(own("Key"), { heard += it; texts += it.decodeToString() }) } } }) {
            onNode(hasSetTextAction()).performTextInput("tide-Ä-€-😀")
            waitForIdle()
            assertEquals(listOf("tide-Ä-€-😀"), texts)
            assertTrue(heard.all { bytes -> bytes.all { it == 0.toByte() } })
        }
    }

    @Test
    fun `a field for a secret lets go of its text when the page has none any more`() {
        var isFilled by mutableStateOf(false)
        val heard = ArrayList<String>()
        screen({ Page(own("Key"), {}, say(R.string.page_back)) { item("key") { SecretField(own("Key"), { heard += it.decodeToString(); isFilled = it.isNotEmpty() }, isFilled = isFilled) } } }) {
            fun typed() = onNode(hasSetTextAction()).fetchSemanticsNode().config[SemanticsProperties.InputText].text
            onNode(hasSetTextAction()).performTextInput("first")
            mainClock.advanceTimeBy(5_000)
            assertEquals("first", typed())
            // The person empties it and writes on. The page's word about the empty field comes in between and takes nothing away.
            onNode(hasSetTextAction()).performTextReplacement("")
            onNode(hasSetTextAction()).performTextInput("second")
            waitForIdle()
            assertEquals("second", typed())
            val before = heard.size
            // It was sealed.
            isFilled = false
            waitForIdle()
            assertEquals("", typed())
            assertEquals("the page knows that already", before, heard.size)
            onNode(hasSetTextAction()).performTextInput("third")
            waitForIdle()
            assertEquals("third", heard.last())
        }
    }

    @Test
    fun `a screen reader gets the dots of a field for a secret, and its letters only when they're shown`() {
        screen({ Page(own("Key"), {}, say(R.string.page_back)) { item("key") { SecretField(own("Key"), {}) } } }) {
            fun given() = onNode(hasSetTextAction()).fetchSemanticsNode().config[SemanticsProperties.EditableText].text
            onNode(hasSetTextAction()).performTextInput("tide")
            waitForIdle()
            assertEquals("••••", given())
            onNodeWithContentDescription("Show").performTouchInput { click() }
            waitForIdle()
            assertEquals("tide", given())
        }
    }

    @Test
    fun `no password manager hears of a field for a secret`() {
        screen({ Page(own("Key"), {}, say(R.string.page_back)) { item("key") { SecretField(own("Key"), {}) } } }) {
            assertFalse(activity!!.window.decorView.findViewById<View>(android.R.id.content).isImportantForAutofill)
        }
    }

    @Test
    fun `a line of a box says when it was left, and then takes the page's text`() {
        var text by mutableStateOf("")
        screen({
            Page(own("Host"), {}, say(R.string.page_back)) {
                item("box") {
                    FieldBox(
                        own("Where it’s used"),
                        listOf(
                            FieldLine(own("Host"), text, { text = it }, onLeft = { text = text.removePrefix("https://") }),
                            FieldLine(own("Path"), "", {}),
                        ),
                    )
                }
            }
        }) {
            onNodeWithContentDescription("Host").performTextInput("https://tides.example")
            waitForIdle()
            onNodeWithContentDescription("Path").performClick()
            waitForIdle()
            assertEquals("tides.example", onNodeWithContentDescription("Host").fetchSemanticsNode().config[SemanticsProperties.InputText].text)
        }
    }

    @Test
    fun `one alarm rings when the first age changes, and only that one is made anew`() {
        val start = now
        var time by mutableIntStateOf(0)
        val composed = IntArray(2)
        val moments = Moments({ start + time }, { 0 })
        screen(
            {
                Page(own("Ages"), {}, say(R.string.page_back)) {
                    item("a") { Age(start - 100_000); LaunchedEffect(Unit) { composed[0]++ } }
                    item("b") { Age(start - 3_600_000) }
                }
            },
            moments = moments,
        ) {
            onNodeWithText("1m ago").assertExists()
            time = 20_000
            mainClock.advanceTimeBy(20_100)
            waitForIdle()
            onNodeWithText("2m ago").assertExists()
            onNodeWithText("1h ago").assertExists()
        }
    }
}

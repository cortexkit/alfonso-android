package io.cortexkit.alfonso.written

import android.view.MotionEvent
import androidx.compose.foundation.gestures.scrollBy
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.chat.Fresh
import io.cortexkit.alfonso.bridge.words.Align
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.Numbered
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.bridge.words.TableRow
import io.cortexkit.alfonso.bridge.words.Tone
import io.cortexkit.alfonso.bridge.words.Undrawn
import io.cortexkit.alfonso.bridge.words.Written
import io.cortexkit.alfonso.ui.Number
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.checks.ScreenTest
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.robolectric.RuntimeEnvironment
import org.robolectric.shadows.ShadowLooper
import java.util.concurrent.TimeUnit

class PagesTest : ScreenTest() {
    private val counts = Counts()

    @After
    fun countsNothing() {
        Counts.now = null
    }

    @Before
    fun display() {
        // A text that is measured before its page opens needs the letters of the same display.
        RuntimeEnvironment.setQualifiers("w360dp-h820dp-port-notnight-xxhdpi")
        RuntimeEnvironment.setFontScale(1f)
    }

    private fun laid(words: Written) = Laid.of(words, Room(328 * 3, edge = 48), Letters.of(RuntimeEnvironment.getApplication()))

    /** The same picture is asked of both ways to put words on a page, so not one pixel may differ between them. */
    @Test
    fun `a text looks the same on a card and as rows of a page`() {
        for (name in listOf("192-table-and-badges", "193-code-and-callout", "195-marked-words", "from-right-to-left")) {
            val words = Replies[name].words
            fun picture(isRows: Boolean): IntArray {
                var pixels = IntArray(0)
                screen({
                    if (!isRows) Column(Modifier.padding(horizontal = 16.dp)) { WrittenWords(words, opens = OpensWhat.WebOnly) {} }
                    else {
                        val on = rememberWordsOnPage()
                        val laid = laid(words)
                        LazyColumn(Modifier.fillMaxSize()) { for (piece in laid.pieces) item(piece.key) { OnePiece(laid, piece, on) {} } }
                    }
                }) {
                    runOnUiThread {
                        val view = checkNotNull(activity).window.decorView
                        val bitmap = android.graphics.Bitmap.createBitmap(view.width, view.height, android.graphics.Bitmap.Config.ARGB_8888)
                        view.draw(android.graphics.Canvas(bitmap))
                        pixels = IntArray(bitmap.width * bitmap.height).also { bitmap.getPixels(it, 0, bitmap.width, 0, 0, bitmap.width, bitmap.height) }
                    }
                }
                return pixels
            }
            val card = picture(false)
            val rows = picture(true)
            assertTrue("something is drawn", card.toSet().size > 10)
            assertEquals("$name differs in so many pixels", 0, card.indices.count { card[it] != rows[it] })
        }
    }

    private lateinit var scope: CoroutineScope

    /**
     * So many pieces were recorded anew. In such a test Android goes through everything that is seen each time, whether it's new or not, and before that it records what
     * has changed. So the second time, when nothing has, is taken away from the first.
     */
    private inline fun drawnAnew(draw: () -> Unit): Int {
        counts.pieces = 0
        draw()
        val first = counts.pieces
        counts.pieces = 0
        draw()
        return first - counts.pieces
    }

    /** As the list of a chat does it: everything is measured before, what is far away is given back, and what comes near is measured again behind the scenes. */
    @Test
    fun `200 recorded replies, scrolled from end to end`() {
        val all = List(200) { Replies.all[it % Replies.all.size] }
        val texts = all.map { laid(it.words) }
        val pages = texts.map { WordsOnPage() }
        val heights = texts.map { it.height }
        val rows = texts.flatMapIndexed { at, laid -> laid.pieces.map { at to it } }
        val list = LazyListState()
        screen({
            scope = rememberCoroutineScope()
            LazyColumn(Modifier.fillMaxSize(), list) {
                rows.forEachIndexed { nth, (at, piece) -> item(nth, "piece") { OnePiece(texts[at], piece, pages[at]) {} } }
            }
        }) {
            Counts.now = counts
            var frames = 0
            var given = 0
            var made = 0
            val seen = HashSet<Int>()
            var most = 0
            var drawn = drawnAnew { draw() }
            seen += list.layoutInfo.visibleItemsInfo.map { it.index }
            while (list.canScrollForward) {
                runOnUiThread { scope.launch { list.scrollBy(600f) } }
                waitForIdle()
                val visible = list.layoutInfo.visibleItemsInfo.map { it.index }
                seen += visible
                val near = rows[visible.first()].first - 5..rows[visible.last()].first + 5
                for ((at, laid) in texts.withIndex()) {
                    if (at in near) for (block in laid.blocks.indices) {
                        if (laid.blocks[block].drawn != null) continue
                        laid.make(block)
                        made++
                    } else {
                        given += laid.blocks.count { it.drawn != null }
                        laid.keeps(-1, -1)
                    }
                }
                val new = drawnAnew { draw() }
                drawn += new
                most = maxOf(most, new)
                frames++
            }
            assertEquals("every row was there", rows.size, seen.size)
            assertEquals("nothing has changed its height", heights, texts.map { it.height })
            // A piece that comes into sight before the list has asked for it measures its block itself.
            assertTrue("$made and ${counts.blocks.get()} of $given: only what was given back is measured", counts.blocks.get() in made..given)
            assertEquals(0, counts.troubles.get())
            // A row that has gone out of sight and comes back isn't there twice in this scroll, so each is drawn once.
            assertTrue("$drawn", drawn <= rows.size)
            println("COUNTED: $frames frames, ${rows.size} rows, $drawn pieces drawn, at most $most in one frame, $given blocks given back, ${counts.blocks.get()} measured again")
        }
    }

    @Test
    fun `one more word changes what one block draws`() {
        val before = List(40) { Numbered(it + 1L, said("Some words of the paragraph $it")) }
        var words by mutableStateOf(laid(Written(before, null)))
        screen({
            val on = rememberWordsOnPage()
            Page(own("Page"), {}, own("Back")) { writtenWords("text", words, on) {} }
        }) {
            Counts.now = counts
            draw()
            words = words.after(Written(before.dropLast(1) + Numbered(40, said("Some words of the paragraph 39 more")), null))
            waitForIdle()
            assertEquals(1, counts.blocks.get())
            assertEquals("the last one is out of sight", 0, drawnAnew { draw() })
            val first = words.words.blocks.first()
            words = words.after(Written(listOf(Numbered(1, said("Some other words"))) + words.words.blocks.drop(1), null))
            waitForIdle()
            assertTrue(first !== words.words.blocks.first())
            assertEquals(1, drawnAnew { draw() })
        }
    }

    @Test
    fun `a word that comes to a reply of 100 and of 10,000 words draws one piece`() {
        for (count in listOf(2, 200)) {
            val text = List(50) { "word$it" }.joinToString(" ")
            val before = List(count) { Numbered(it + 1L, said(text)) }
            var words by mutableStateOf(laid(Written(before, null)))
            // Not scrolled there: the end of a long text would have been given back at the beginning, and be measured again while this counts.
            val list = LazyListState(words.pieces.lastIndex)
            screen({
                val on = rememberWordsOnPage()
                LazyColumn(Modifier.fillMaxSize(), list) { for (piece in words.pieces) item(piece.key) { OnePiece(words, piece, on) {} } }
            }) {
                draw()
                Counts.now = counts
                counts.reset()
                words = words.after(Written(before.dropLast(1) + Numbered(count.toLong(), said("$text more")), null))
                waitForIdle()
                val drawn = drawnAnew { draw() }
                println("COUNTED: one more word in ${count * 50}: ${counts.blocks.get()} block and ${counts.texts.get()} text measured, $drawn piece drawn")
                assertEquals(listOf(1, 1, 1), listOf(counts.blocks.get(), counts.texts.get(), drawn))
                Counts.now = null
            }
        }
    }

    /** What is cut short says so, a wide table goes on up to the edge of the screen, and a card in Arabic stands the other way round. */
    @Test
    fun `long things on a page`() {
        fun row(vararg cells: String) = TableRow(cells.map { StyledText(it, emptyList()) })
        val words = written(
            Block.Code("log", StyledText("12:01 the gate opens\n12:02 the gate closes", emptyList()), 1_240),
            Block.Table(
                listOf(Align.Unset, Align.Unset, Align.Right), row("Where", "What has been seen there", "How often").cells,
                listOf(row("Upper path", "Nothing but two dogs and their person", "2"), row("Stairs", "The tide", "14")), 512,
            ),
            Block.NotDrawn(Undrawn.Chart, StyledText("Visitors on each day", emptyList())),
            Block.Callout(Tone.Success, StyledText("المسار جاف", emptyList()), listOf(said("يمكن المرور الآن بعربة."))),
            Block.LinkCard("https://harbour.example/a", "harbour.example", StyledText("A title that is so long that it goes on in a second line", emptyList()), null, null),
        )
        val heard = ArrayList<OnWords>()
        looks("long-things", before = {
            onNodeWithText("Code, log, 1240 lines", substring = true).performTouchInput { click(Offset(60.dp.toPx(), bottom - 20.dp.toPx())) }
            onNodeWithText("Where: Upper path", substring = true).performTouchInput { click(Offset(60.dp.toPx(), bottom - 10.dp.toPx())) }
        }) {
            val on = rememberWordsOnPage()
            val laid = remember { laid(words) }
            Page(own("Page"), {}, own("Back")) { writtenWords("text", laid, on) { heard += it } }
        }
        assertEquals(listOf<OnWords>(OnWords.ShowsAll(1), OnWords.ShowsAll(2)), heard)
    }

    @Test
    fun `a passage with a note has its color, its number and its tap`() {
        val tapped = ArrayList<Any>()
        val tint = Tint("note 1", Spot(1, 0, 4), Spot(2, 0, 5), 0xfff2d4a3.toInt())
        looks("tints", before = {
            onNodeWithText("Another one with some words").performTouchInput { click(Offset(10.dp.toPx(), 10.dp.toPx())) }
            onNodeWithText("The upper path is dry").performTouchInput { click(Offset(8.dp.toPx(), 10.dp.toPx())) }
        }) {
            val on = rememberWordsOnPage(tints = listOf(tint), onTint = { tapped += it })
            val laid = remember { laid(written(said("The upper path is dry"), said("Another one with some words"), said("And a third"))) }
            Page(own("Page"), {}, own("Back")) { writtenWords("text", laid, on, beside = { Number(it.toString().takeLast(1).toLong()) }) {} }
        }
        assertEquals(listOf<Any>("note 1"), tapped)
    }

    /** A document of about 100 pages. Only what is near the screen stays, and nothing moves when the rest is measured again. */
    @Test
    fun `a very long text gives back what is far away`() {
        val words = Written(List(1_000) { Numbered(it + 1L, said("Paragraph $it: " + List(40) { word -> "word$word" }.joinToString(" "))) }, null)
        val text = laid(words)
        val height = text.height
        val list = LazyListState()
        screen({
            scope = rememberCoroutineScope()
            val on = rememberWordsOnPage()
            LazyColumn(Modifier.fillMaxSize(), list) { for (piece in text.pieces) item(piece.key) { OnePiece(text, piece, on) {} } }
        }) {
            for (to in listOf(0, 300, 900, 899, 5)) {
                runOnUiThread { scope.launch { list.scrollToItem(to) } }
                waitUntil(timeoutMillis = 10_000) { list.layoutInfo.visibleItemsInfo.all { text.blocks[text.pieces[it.index].at].drawn != null } }
                waitForIdle()
                val kept = text.blocks.count { it.drawn != null }
                assertTrue("$kept blocks at $to", kept <= 160)
            }
            assertEquals(height, text.height)
        }
    }

    @Test
    fun `new words fade in, and only they are drawn with less strength`() {
        val first = "The upper path is dry at every tide,"
        val words = written(said("$first and it has a ramp"))
        var fresh by mutableStateOf<Fresh?>(null)
        fun androidx.compose.ui.test.AndroidComposeUiTest<androidx.activity.ComponentActivity>.picture(): android.graphics.Bitmap {
            lateinit var bitmap: android.graphics.Bitmap
            runOnUiThread {
                val view = checkNotNull(activity).window.decorView
                bitmap = android.graphics.Bitmap.createBitmap(view.width, 300, android.graphics.Bitmap.Config.ARGB_8888)
                view.draw(android.graphics.Canvas(bitmap))
            }
            return bitmap
        }
        screen({ Column(Modifier.padding(16.dp)) { WrittenWords(words, opens = OpensWhat.WebOnly, fresh = fresh) {} } }) {
            val whole = picture()
            Counts.now = counts
            mainClock.autoAdvance = false
            fresh = Fresh(first.length.toLong(), mainClock.currentTime + 80)
            Snapshot.sendApplyNotifications()
            repeat(6) { mainClock.advanceTimeByFrame() }
            val coming = picture()
            var paler = 0
            for (x in 0 until whole.width) for (y in 0 until whole.height) if (whole.getPixel(x, y) != coming.getPixel(x, y)) paler++
            assertTrue("$paler", paler > 100)
            mainClock.advanceTimeBy(400)
            assertTrue("then they are there", whole.sameAs(picture()))
            assertEquals("and nothing was measured", 0, counts.blocks.get())
        }
    }

    /** What "Remove animations" does. Android has no public way to it. */
    private fun animations(scale: Float) {
        android.animation.ValueAnimator::class.java.getMethod("setDurationScale", Float::class.javaPrimitiveType).invoke(null, scale)
    }

    @Test
    fun `how strong new words are`() {
        assertEquals(1f / 3, Fading.strength(1_000, 1_000), 0.001f)
        assertEquals(2f / 3, Fading.strength(1_000, 1_090), 0.001f)
        assertEquals(1f, Fading.strength(1_000, 1_180), 0f)
        animations(0f)
        assertEquals("without animations they are there at once", 1f, Fading.strength(1_000, 1_000), 0f)
        animations(1f)
    }

    /** The finger holds the handle at the lower edge, and the page goes on below it. */
    @Test
    fun `dragging to the edge scrolls the page and marks what comes`() {
        val words = Written(List(60) { Numbered(it + 1L, said("Paragraph $it has some words")) }, null)
        val text = laid(words)
        screen({
            val on = rememberWordsOnPage()
            Page(own("Page"), {}, own("Back")) { writtenWords("text", text, on) {} }
        }) {
            onNodeWithText("Paragraph 1 has some words").performTouchInput {
                down(Offset(30.dp.toPx(), 10.dp.toPx()))
                advanceEventTime(viewConfiguration.longPressTimeoutMillis + 100)
                move()
                up()
            }
            waitForIdle()
            val hands = checkNotNull(MarkingOnScreen.now)
            assertEquals("Paragraph", hands.marking.words())
            val to = checkNotNull(hands.caretOf(isEnd = true))
            val lower = 805 * 3f
            runOnUiThread {
                val handle = checkNotNull(hands.handle(isEnd = true))
                handle.holds(MotionEvent.ACTION_DOWN, to.x, to.bottom + 10f)
                handle.holds(MotionEvent.ACTION_MOVE, to.x, lower)
            }
            repeat(30) {
                runOnUiThread { ShadowLooper.idleMainLooper(100, TimeUnit.MILLISECONDS) }
                waitForIdle()
            }
            val end = checkNotNull(hands.marking.to).block
            assertTrue("it has come to $end", end > 30)
            assertTrue(hands.marking.words().lines().count { it.isNotEmpty() } > 28)
            runOnUiThread { checkNotNull(hands.handle(isEnd = true)).holds(MotionEvent.ACTION_UP, to.x, lower) }
            waitForIdle()
            runOnUiThread { hands.marking.clear() }
            assertNull(MarkingOnScreen.now)
        }
    }
}

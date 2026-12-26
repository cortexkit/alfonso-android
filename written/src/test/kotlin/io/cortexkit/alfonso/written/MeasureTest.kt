package io.cortexkit.alfonso.written

import android.content.res.Configuration
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.text.Layout
import android.text.StaticLayout
import android.text.TextDirectionHeuristics
import io.cortexkit.alfonso.bridge.Span
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.Ink
import io.cortexkit.alfonso.bridge.words.ListItem
import io.cortexkit.alfonso.bridge.words.Numbered
import io.cortexkit.alfonso.bridge.words.Style
import io.cortexkit.alfonso.bridge.words.Styled
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.bridge.words.Written
import org.junit.After
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment

/** Measuring and drawing without a page around them. Work is counted, so the numbers are the same on every computer. */
@RunWith(RobolectricTestRunner::class)
class MeasureTest {
    private val counts = Counts()
    private val letters by lazy { set(1f) }

    private fun set(fontScale: Float, isDark: Boolean = false, width: Int = 360): Letters {
        RuntimeEnvironment.setQualifiers("w${width}dp-h820dp-${if (isDark) "night" else "notnight"}-xxhdpi")
        RuntimeEnvironment.setFontScale(fontScale)
        return Letters.of(RuntimeEnvironment.getApplication())
    }

    private val room = Room(328 * 3, edge = 16 * 3)

    @Before
    fun counts() {
        Counts.now = counts
    }

    @After
    fun countsNothing() {
        Counts.now = null
    }

    private fun lay(words: Written, room: Room = this.room, letters: Letters = this.letters) = Laid.of(words, room, letters)

    private fun picture(laid: Laid, around: Around = Around.Nothing, fresh: Int = Int.MAX_VALUE, strength: Float = 1f): IntArray {
        val bitmap = Bitmap.createBitmap(360 * 3, maxOf(1, laid.height), Bitmap.Config.ARGB_8888)
        bitmap.eraseColor(Color.WHITE)
        val canvas = Canvas(bitmap)
        canvas.translate(48f, 0f)
        for (block in laid.blocks) {
            canvas.save()
            canvas.translate(0f, block.top.toFloat())
            block.drawn!!.draw(canvas, block.number, 0, block.height, around, if (fresh == Int.MAX_VALUE) fresh else maxOf(0, fresh - block.starts), strength)
            canvas.restore()
        }
        return IntArray(bitmap.width * bitmap.height).also { bitmap.getPixels(it, 0, bitmap.width, 0, 0, bitmap.width, bitmap.height) }
    }

    @Test
    fun `every recorded reply is measured, in each size, and none falls back to its plain words`() {
        for (scale in listOf(1f, 2f)) for (look in WordsLook.entries) {
            val letters = set(scale)
            for (reply in Replies.all) for (width in listOf(288, 328)) {
                val laid = lay(reply.words, Room(width * 3, look), letters)
                for (block in laid.blocks) {
                    val drawn = block.drawn!!
                    assertTrue("${reply.name}: the first cut is 0 and the last one the height", drawn.cuts.first() == 0 && drawn.cuts.last() == drawn.height || drawn.height == 0)
                    assertEquals(drawn.cuts.toList(), drawn.cuts.distinct().sorted())
                    assertEquals("${reply.name}: every text is there once", block.block.texts().sumOf { it.text.length }, drawn.length)
                    for (text in drawn.texts) {
                        assertEquals(block.block.texts()[text.nth].text.substring(text.from, text.until), text.lines.cast.text.substring(0, text.lines.length))
                        assertTrue("${reply.name}: a text ends inside of its block", text.bottom <= drawn.height)
                    }
                }
            }
        }
        assertEquals(0, counts.troubles.get())
    }

    /** What is marked is laid out once more, and it would be the wrong letters if a line broke somewhere else there. */
    @Test
    fun `the layout with the places of all letters has the same lines`() {
        for (reply in Replies.all) for (block in lay(reply.words).blocks) for (text in block.drawn!!.texts) {
            val (one, other) = text.lines.layout to text.lines.letters
            assertEquals(one.lineCount, other.lineCount)
            for (line in 0 until one.lineCount) {
                assertEquals("${reply.name}: line $line of “${text.lines.cast.text}”", one.getLineEnd(line), other.getLineEnd(line))
                assertEquals(one.getLineTop(line), other.getLineTop(line))
                assertEquals("${reply.name}, line $line", one.getLineRight(line), other.getLineRight(line), 1f)
            }
        }
    }

    @Test
    fun `the words are the same as Rust gives them for copying`() {
        var count = 0
        for (reply in Replies.all) {
            assertEquals(reply.name, reply.plain, plain(reply.words.blocks.map { it.block }))
            for ((from, to, words) in reply.marked) {
                assertEquals("${reply.name} from $from to $to", words, marked(reply.words.blocks, from, to))
                count++
            }
        }
        assertTrue("$count", count > 300)
    }

    private fun words(count: Int) = (0 until count).joinToString(" ") { "word${it % 97}" }

    /** Paragraphs of 50 words. */
    private fun long(count: Int): List<Numbered> = List(count / 50) { Numbered(it + 1L, said(words(50))) }

    @Test
    fun `one more word measures one text and draws one piece, in a reply of 100 and of 10,000 words`() {
        for (count in listOf(100, 10_000)) {
            val before = long(count)
            val laid = lay(Written(before, null))
            val last = before.last()
            counts.reset()
            val after = laid.after(Written(before.dropLast(1) + Numbered(last.number, said(words(50) + " more")), null))
            assertEquals("blocks, with $count words", 1, counts.blocks.get())
            assertEquals(1, counts.texts.get())
            for (at in before.indices.toList().dropLast(1)) assertSame(laid.blocks[at].drawn, after.blocks[at].drawn)
            assertNotSame(laid.blocks.last().drawn, after.blocks.last().drawn)
        }
    }

    @Test
    fun `one more word at the end of a paragraph of 60,000 letters measures its last part`() {
        val text = words(8_500)
        assertTrue("${text.length}", text.length > 55_000)
        val laid = lay(written(said(text)))
        val parts = laid.blocks.single().drawn!!.texts.size
        assertTrue("$parts", parts > 12)
        counts.reset()
        laid.after(Written(listOf(Numbered(1, said("$text more"))), null))
        assertEquals(1, counts.texts.get())
    }

    /** A long text is laid out in parts. Nobody may see where they meet. */
    @Test
    fun `a text of 65,536 letters has the lines that it has as one layout`() {
        for (text in listOf(words(10_000).take(65_536), "מים וחול ".repeat(1_200), "潮の満ち引きによって道が変わります。".repeat(800))) {
            val drawn = lay(written(said(text))).blocks.single().drawn!!
            val type = letters.types(Letters.Kind(WordsLook.Body)).text
            val isFromRight = Lines.isFromRight(text)
            val whole = StaticLayout.Builder.obtain(text, 0, text.length, type.paint, room.width).setIncludePad(false).setLineSpacing(type.extra.toFloat(), 1f)
                .setTextDirection(if (isFromRight) TextDirectionHeuristics.RTL else TextDirectionHeuristics.LTR)
                .setBreakStrategy(Layout.BREAK_STRATEGY_SIMPLE).setHyphenationFrequency(Layout.HYPHENATION_FREQUENCY_NONE).setUseLineSpacingFromFallbacks(true).build()
            val ends = drawn.texts.flatMap { part -> (0 until part.lines.count).map { part.from + part.lines.end(it) } }
            assertEquals(List(whole.lineCount) { whole.getLineEnd(it) }, ends)
            assertEquals(whole.height + type.extra, drawn.height)
        }
    }

    @Test
    fun `one more line of long code, item of a long list and row of a long table measure only that one`() {
        fun code(lines: Int) = Block.Code("sh", StyledText((1..lines).joinToString("\n") { "echo line $it" }, emptyList()), null)
        fun list(items: Int) = Block.List(1, List(items) { ListItem(null, listOf(said("Item $it"))) })
        for (block in listOf<(Int) -> Block>(::code, ::list)) {
            val laid = lay(written(block(150)))
            counts.reset()
            laid.after(written(block(151)))
            assertEquals(1, counts.texts.get())
        }
    }

    @Test
    fun `colors that come later measure nothing and move nothing`() {
        val code = StyledText((1..200).joinToString("\n") { "let value$it = open(\"gate\");" }, emptyList())
        val plain = lay(Written(listOf(Numbered(1, said("Before")), Numbered(2, Block.Code("rust", code, null))), null))
        picture(plain)
        val line = "let value1 = open(\"gate\");".length
        val inks = code.text.lines().runningFold(0) { at, text -> at + text.length + 1 }.dropLast(1).flatMap { at ->
            listOf(
                Styled(Span(at.toLong(), at + 3L), Style.Ink(Ink.Keyword)), Styled(Span(at + 13L, at + 17L), Style.Ink(Ink.Function)),
                Styled(Span(at + 18L, at + 24L), Style.Ink(Ink.String)),
            )
        }
        assertTrue(line > 24)
        counts.reset()
        val colored = plain.after(Written(listOf(plain.words.blocks[0], Numbered(2, Block.Code("rust", code.copy(styles = inks), null))), null))
        assertEquals(0, counts.texts.get())
        assertEquals(0, counts.lay.get())
        assertEquals(plain.height, colored.height)
        assertArrayEquals(plain.blocks[1].cuts, colored.blocks[1].cuts)
        val before = picture(plain)
        val after = picture(colored)
        // What was paper stays paper, so no letter stands elsewhere.
        assertTrue(before.indices.all { (before[it] == Color.WHITE) == (after[it] == Color.WHITE) })
        assertTrue("there are colors", before.indices.any { before[it] != after[it] })
        assertArrayEquals("and the first one takes its own again", before, picture(plain))
        // Of 600 colors, a piece has only its own on its lines.
        counts.reset()
        colored.blocks[1].drawn!!.draw(Canvas(Bitmap.createBitmap(1080, 3000, Bitmap.Config.ARGB_8888)), 2, colored.blocks[1].cuts[3], colored.blocks[1].cuts[4])
        assertTrue("${counts.lines} lines and ${counts.spans} spans", counts.lines in 12..13 && counts.spans in 36..39)
    }

    @Test
    fun `a link that turns out to open measures nothing and moves nothing`() {
        val target = Target.File("/home/ada/walks.md", null)
        val laid = lay(written(Block.Paragraph(styled("See the list of walks for the times", 8..20 to Style.Link(target, false)))))
        val drawn = laid.blocks.single().drawn!!
        val opens = object : Around {
            override val opens = OpensWhat { true }
        }
        val before = picture(laid)
        val place = drawn.places.single()
        val (x, y) = (place.left + place.right) / 2 to (place.top + place.bottom) / 2
        assertTrue(drawn.at(x, y, 1) is Found.Words)
        counts.reset()
        val after = picture(laid, opens)
        assertEquals(listOf(0, 0, 0), listOf(counts.texts.get(), counts.lay.get(), counts.dressed))
        assertTrue(before.indices.any { before[it] != after[it] })
        assertEquals(Found.Link(target, "list of walks"), drawn.at(x, y, 1, opens))
        assertArrayEquals("and without it, it's only words again", before, picture(laid))
    }

    @Test
    fun `a text drawn in pieces looks as it does in one`() {
        for (reply in Replies.all.take(7)) {
            val laid = lay(reply.words)
            val whole = picture(laid)
            val bitmap = Bitmap.createBitmap(1080, laid.height, Bitmap.Config.ARGB_8888)
            bitmap.eraseColor(Color.WHITE)
            val canvas = Canvas(bitmap)
            canvas.translate(48f, 0f)
            for (piece in laid.pieces) {
                val block = laid.blocks[piece.at]
                canvas.save()
                canvas.translate(0f, block.top.toFloat())
                block.drawn!!.draw(canvas, block.number, piece.from, piece.to)
                canvas.restore()
            }
            assertEquals(laid.height, laid.pieces.sumOf { it.above + it.height })
            assertEquals(laid.pieces.size, laid.pieces.distinctBy { it.key }.size)
            val pieces = IntArray(bitmap.width * bitmap.height).also { bitmap.getPixels(it, 0, bitmap.width, 0, 0, bitmap.width, bitmap.height) }
            assertArrayEquals(reply.name, whole, pieces)
        }
    }

    /** Android gives the person's wish for bolder text only to its own views. */
    @Test
    fun `bolder text and another size make other letters, and the same setting the same ones`() {
        val app = RuntimeEnvironment.getApplication()
        val usual = set(1f)
        assertSame(usual, Letters.of(app))
        val bold = Letters.of(app.createConfigurationContext(Configuration(app.resources.configuration).apply { fontWeightAdjustment = 300 }))
        fun weight(letters: Letters) = letters.types(Letters.Kind(WordsLook.Body)).text.paint.typeface.weight
        assertEquals(400 to 700, weight(usual) to weight(bold))
        assertTrue(set(2f).types(Letters.Kind(WordsLook.Body)).text.line > usual.types(Letters.Kind(WordsLook.Body)).text.line)
    }

    @Test
    fun `a tap finds the nearest link within 48, and a code copies itself`() {
        val laid = lay(Replies["192-table-and-badges"].words)
        val block = laid.blocks.last()
        val drawn = block.drawn!!
        val link = drawn.places.first { it.what is Found.Link }
        val name = drawn.places.first { it.what is Found.Fonso }
        assertEquals(Found.Fonso("fonso-1", "@Juniper"), name.what)
        val middle = (link.left + link.right) / 2
        assertEquals(link.what, drawn.at(middle, link.top - 12, block.number))
        assertEquals(link.what, drawn.at(middle, link.bottom + 30, block.number).let { if (it == name.what) link.what else it })
        assertTrue(drawn.at(middle, link.top - 12, block.number, isExact = true) is Found.Words)
        val code = lay(Replies["193-code-and-callout"].words).blocks[1]
        val button = code.drawn!!.places.single()
        assertEquals((code.block as Block.Code).text.text, (code.drawn!!.at(button.right - 10, button.top - 10, code.number) as Found.Copies).code)
        assertNull(code.drawn!!.at(button.left - 200, button.top, code.number).takeIf { it is Found.Copies })
    }
}

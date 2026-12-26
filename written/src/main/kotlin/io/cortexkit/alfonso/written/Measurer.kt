package io.cortexkit.alfonso.written

import android.graphics.Path
import android.graphics.RectF
import android.text.Layout
import android.text.TextUtils
import android.util.Log
import io.cortexkit.alfonso.bridge.words.Align
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.ListItem
import io.cortexkit.alfonso.bridge.words.Named
import io.cortexkit.alfonso.bridge.words.Style
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.bridge.words.Tone
import io.cortexkit.alfonso.diagram.Diagram
import io.cortexkit.alfonso.diagram.DiagramPainter
import io.cortexkit.alfonso.words.ReadingWords
import io.cortexkit.alfonso.words.R as Said
import kotlin.math.roundToInt

/** Gives the drawing of a diagram, or null when there's none: then its source is shown as code. The width is in dp. */
internal fun interface Draws {
    fun diagram(source: String, width: Float, isDark: Boolean): Diagram?
}

/**
 * The room for some words, in pixels.
 *
 * @property edge how far a wide table may go on beside it, up to the edge of the screen. On a card it's 0.
 */
data class Room(val width: Int, val look: WordsLook = WordsLook.Body, val edge: Int = 0)

/**
 * Turns a block into its [Drawn]: the only place at which the words of a Fonso are measured. It keeps nothing, so several threads can use it at once, and
 * on the main thread it's only for a few words.
 */
class Measurer internal constructor(internal val letters: Letters, private val draws: Draws?) {
    /** @param letters how the phone is set. Without diagrams: [Laid.of] takes those. */
    constructor(letters: Letters) : this(letters, null)

    /**
     * @param before what was measured for this block last. Texts that are the same in it are taken over: so one more line of a long piece of code, or one
     *   more item of a long list, costs only that one, and colors cost nothing.
     */
    fun measure(block: Block, room: Room, before: Drawn? = null): Drawn {
        Counts.now?.let { it.blocks.incrementAndGet() }
        return try {
            Build(room, before).run {
                block(block, Inside(0, room.width, false, false, false), emptyList())
                done()
            }
        } catch (trouble: Exception) {
            // Whatever a phone's own typefaces or Android have against this block: its words are there all the same.
            Counts.now?.let { it.troubles.incrementAndGet() }
            Log.w("written", "a ${block.javaClass.simpleName} couldn't be measured: ${trouble.javaClass.simpleName}")
            Build(room, null).run {
                val words = StyledText(plain(listOf(block)), emptyList())
                text(words, types(Inside(0, room.width, false, false, false)).text, Inside(0, room.width, false, false, false))
                done()
            }
        }
    }

    /** What is left of the room for a block inside of others. */
    private class Inside(val left: Int, val width: Int, val isFromRight: Boolean, val isSoft: Boolean, val isOnCard: Boolean) {
        val right get() = left + width

        fun indented(by: Int, isFromRight: Boolean, isSoft: Boolean = this.isSoft) =
            Inside(if (isFromRight) left else left + by, width - by, isFromRight, isSoft, isOnCard)
    }

    private data class Known(val cast: Cast, val type: Type, val isFromRight: Boolean)

    /** Puts one block together, from top to bottom. */
    private inner class Build(private val room: Room, before: Drawn?) {
        private val known = HashMap<Known, ArrayList<Lines>>().also { all ->
            before?.texts?.forEach { all.getOrPut(Known(it.lines.cast, it.lines.type, it.lines.isFromRight)) { ArrayList(1) } += it.lines }
        }
        private val atoms = Atoms(letters)
        private val grounds = ArrayList<Thing>()
        private val texts = ArrayList<TextAt>()
        private val signs = ArrayList<Thing>()
        private val boxes = ArrayList<Box>()
        private val places = ArrayList<Place>()
        private val says = ArrayList<Say>()
        private val cuts = arrayListOf(0)

        private var y = 0

        /** So many lines since the last cut. */
        private var sinceCut = 0

        /** So many texts and letters stand above. */
        private var nth = 0
        private var length = 0
        private var hasDiagram = false

        /** Said before the next words: the number of an item, or that something is code. */
        private val first = ArrayList<() -> String>()

        fun types(inside: Inside) = letters.types(Letters.Kind(room.look, inside.isSoft, inside.isOnCard))

        fun done(): Drawn {
            // Something without words still says its sign.
            if (first.isNotEmpty()) say(0, false) { "" }
            if (cuts.last() != y) cuts += y
            return Drawn(y, cuts.toIntArray(), grounds, texts, signs, boxes, places, says, length, hasDiagram, letters.dp(48f))
        }

        private fun say(top: Int, isHeading: Boolean, words: () -> String) {
            val before = first.toList()
            first.clear()
            says += Say(top, isHeading) {
                (before.map { it() } + words()).filter { it.isNotEmpty() }.reduceOrNull { all, next -> if (all.endsWith(".")) "$all $next" else "$all, $next" }.orEmpty()
            }
        }

        private fun tone(tone: Tone) = ReadingWords.tone(tone)?.let(letters.texts::write)

        /** A line begins here, and the block may be divided above it. */
        private fun mayCut(top: Int, lines: Int = 1) {
            if (sinceCut >= LINES_IN_PIECE && top > cuts.last()) {
                cuts += top
                sinceCut = 0
            }
            sinceCut += lines
        }

        private fun scaled(value: Float) = (letters.dp(value) * letters.scale).roundToInt()

        // Blocks

        fun block(block: Block, inside: Inside, way: List<Long>) {
            when (block) {
                is Block.Paragraph -> text(block.text, types(inside).text, inside)
                is Block.Heading -> text(block.text, types(inside).run { if (block.level <= 2) large else middle }, inside, isHeading = true)
                is Block.Code -> if (!diagram(block, inside, way)) code(block, inside, way)
                is Block.List -> list(block, inside, way)
                is Block.Quote -> quote(block, inside, way)
                is Block.Table -> table(block, inside, way)
                Block.Rule -> {
                    grounds += Shape(inside.left, y, inside.right, y + letters.hair, NO_BOX, length, fill = letters.hairline)
                    y += letters.hair
                }
                is Block.Callout -> callout(block, inside, way)
                is Block.LinkCard -> linkCard(block, inside)
                is Block.NotDrawn -> {
                    block.words?.let {
                        text(it, types(inside).text, inside)
                        y += letters.dp(4f)
                    }
                    val words = letters.texts.write(ReadingWords.notDrawn(block.what))
                    beside(words, types(inside).aside, inside)
                }
                is Block.Other -> block.texts.forEachIndexed { at, text ->
                    if (at > 0) y += letters.dp(4f)
                    text(text, types(inside).text, inside)
                }
            }
        }

        private fun blocks(blocks: List<Block>, inside: Inside, way: List<Long>, gap: Int) = blocks.forEachIndexed { at, block ->
            if (at > 0) y += if (gap > 0) gap else letters.gap(blocks[at - 1])
            block(block, inside, way + at.toLong())
        }

        /** Some words of the app below others. They belong to no text, so they can't be marked. */
        private fun beside(words: String, type: Type, inside: Inside) {
            val cast = Cast(words, emptyList())
            val top = y
            for (lines in lines(cast, type, inside.width, false)) {
                signs += LinesAt(lines, inside.left, y, length)
                y += lines.height
            }
            say(top, false) { words }
        }

        // Texts

        /** A text that breaks at the edge of its room. */
        fun text(text: StyledText, type: Type, inside: Inside, isHeading: Boolean = false, isSaid: Boolean = true) {
            val isFromRight = Lines.isFromRight(text.text)
            val cast = Cast.of(text, types(inside).isAlive)
            val colors = colorsOf(text, inside)
            var from = 0
            val begins = length
            for (lines in lines(cast, type, inside.width, isFromRight)) {
                val at = TextAt(lines, colors.part(from, from + lines.length), inside.left, y, NO_BOX, nth, from, begins + from)
                put(at, text, inside)
                var said = 0
                var top = y
                for (line in 0 until lines.count) {
                    val cutsBefore = cuts.size
                    mayCut(y + lines.top(line))
                    if (cuts.size == cutsBefore || line == 0) continue
                    // Each piece says its own lines.
                    if (isSaid) sayPart(text, at.from + said, at.from + lines.start(line), top, isHeading)
                    said = lines.start(line)
                    top = y + lines.top(line)
                }
                if (isSaid) sayPart(text, at.from + said, at.until, top, isHeading)
                y += lines.height
                from += lines.length
            }
            nth++
            length = begins + text.text.length
        }

        private fun sayPart(text: StyledText, from: Int, until: Int, top: Int, isHeading: Boolean) =
            say(top, isHeading) { text.part(from, until, ::tone).trim() }

        /** Adds measured lines, with the grounds of the code in them and the places to touch. */
        private fun put(at: TextAt, text: StyledText, inside: Inside) {
            texts += at
            val lines = at.lines
            val area = RectF()
            for (one in text.styles) {
                val from = maxOf(0, one.letters.from.toInt() - at.from)
                val until = minOf(lines.length, one.letters.until.toInt() - at.from)
                if (from >= until) continue
                val style = one.style
                val leads = when {
                    style is Style.Link && types(inside).isAlive -> Found.Link(style.target, text.part(one.letters.from.toInt(), one.letters.until.toInt()))
                    style is Style.Mention && types(inside).isAlive -> (style.named as? Named.Fonso)?.let { Found.Fonso(it.id, text.part(one.letters.from.toInt(), one.letters.until.toInt())) }
                    else -> null
                }
                val isCode = style == Style.Code && at.lines.type.base.face != io.cortexkit.alfonso.design.Face.CODE
                val isStruck = style == Style.Strikethrough
                if (leads == null && !isCode && !isStruck) continue
                for (line in lines.lineOf(from)..lines.lineOf(until - 1)) {
                    val a = maxOf(from, lines.start(line))
                    val b = minOf(until, lines.end(line))
                    if (a >= b) continue
                    lines.reach(line, a, b, area)
                    area.offset(at.x.toFloat(), at.top.toFloat())
                    if (leads != null) places += Place(area.left, area.top, area.right, area.bottom, at.box, leads)
                    if (isCode) codeGround(at, line, a, b, area)
                    // Blanks at the end of a line have no line below them.
                    val right = minOf(area.right, at.x + lines.right(line))
                    val baseline = at.top + lines.baseline(line)
                    if (leads is Found.Link) {
                        val under = baseline + letters.dp(2.5f)
                        grounds += UnderAt(leads.target, area.left, right, under, under + letters.dp(1f), at.box, at.starts + a, letters.faint)
                    }
                    if (isStruck) {
                        val through = baseline - (lines.type.paint.textSize * 0.28f).roundToInt()
                        signs += Shape(area.left.roundToInt(), through, right.roundToInt(), through + letters.dp(1f), at.box, at.starts + a, fill = lines.type.paint.color)
                    }
                }
            }
        }

        /** The ground of code among words. It reaches a little over the blanks beside it, and beside any other sign it ends where the letters end. */
        private fun codeGround(at: TextAt, line: Int, from: Int, until: Int, area: RectF) {
            val lines = at.lines
            val words = lines.cast.text
            fun isBlank(letter: Int) = letter in lines.start(line) until lines.end(line) && words[letter] == ' '
            val over = letters.dp(2f)
            val isTurned = lines.layout.getParagraphDirection(line) < 0
            val before = if (isBlank(if (isTurned) until else from - 1)) over else 0
            val behind = if (isBlank(if (isTurned) from - 1 else until)) over else 0
            val baseline = at.top + lines.baseline(line)
            val type = lines.type
            grounds += Shape(
                area.left.roundToInt() - before, baseline - type.ascent, area.right.roundToInt() + behind, baseline + type.descent + letters.dp(1f), at.box, at.starts + from,
                radius = letters.dp(5f).toFloat(), fill = letters.codeGround,
            )
        }

        private fun colorsOf(text: StyledText, inside: Inside): Colors {
            val isAlive = types(inside).isAlive
            val runs = ArrayList<Int>()
            for (one in text.styles) {
                val from = one.letters.from.toInt()
                val until = one.letters.until.toInt()
                when (val style = one.style) {
                    is Style.Ink -> runs += listOf(from, until, letters.ink(style.ink))
                    is Style.Toned -> if (style.tone != Tone.Neutral && isAlive) runs += listOf(from, until, letters.tone(style.tone))
                    else -> {}
                }
            }
            return if (runs.isEmpty()) Colors.None else Colors(runs.toIntArray())
        }

        private fun find(cast: Cast, type: Type, isFromRight: Boolean, fits: (Lines) -> Boolean) = known[Known(cast, type, isFromRight)]?.firstOrNull(fits)

        /**
         * Breaks a text into lines. A very long one becomes several layouts, each of which begins where a line of the one before has ended. That gives the same lines
         * as one layout, because Android breaks them one after the other. And one more word at its end measures only the last of them.
         */
        private fun lines(cast: Cast, type: Type, width: Int, isFromRight: Boolean): List<Lines> {
            val out = ArrayList<Lines>(1)
            var from = 0
            while (true) {
                var until = minOf(cast.text.length, from + LONGEST)
                if (until < cast.text.length && cast.text[until - 1].isHighSurrogate()) until--
                val part = cast.part(from, until)
                val isLast = until == cast.text.length
                val old = find(part, type, isFromRight) { it.layout.width == width && it.layout.alignment == Layout.Alignment.ALIGN_NORMAL && (it.length == part.text.length) == isLast }
                val lines = old ?: run {
                    Counts.now?.let { it.lay.incrementAndGet() }
                    val layout = Lines.layout(Lines.precomputed(atoms.over(part, type, width), type, isFromRight), type, width, isFromRight, Layout.Alignment.ALIGN_NORMAL)
                    // The last line may go on behind the end of this part, so it's the first one of the next.
                    val count = if (isLast || layout.lineCount == 1) layout.lineCount else layout.lineCount - 1
                    Lines(part, type, isFromRight, layout, count, if (count == layout.lineCount) part.text.length else layout.getLineStart(count))
                }
                out += lines
                from += lines.length
                if (isLast && lines.length == part.text.length) return out
            }
        }

        // Lists

        private fun list(list: Block.List, inside: Inside, way: List<Long>) {
            val isFromRight = list.items.firstNotNullOfOrNull { item -> item.blocks.firstNotNullOfOrNull { it.texts().firstOrNull() } }?.let { Lines.isFromRight(it.text) } == true
            val type = types(inside).text
            val quiet = letters.types(Letters.Kind(room.look, isSoft = true, isOnCard = inside.isOnCard)).text
            val hasBoxes = list.items.firstOrNull()?.task != null
            var indent = scaled(if (hasBoxes) 25f else 18f)
            val gap = letters.dp(5f)
            // Numbers hang out to the side of their list a little, so that the words don't move when a tenth item comes. Only very long ones need more.
            val longest = list.start?.let { quiet.paint.measureText("${it + list.items.size - 1}.").up() + gap } ?: 0
            indent = maxOf(indent, longest - letters.dp(HANGS))
            // Deep inside of others there's no more room to go inwards.
            val inner = if (inside.width - indent < letters.dp(LEAST_WIDTH)) Inside(inside.left, inside.width, isFromRight, inside.isSoft, inside.isOnCard) else inside.indented(indent, isFromRight)
            list.items.forEachIndexed { at, item ->
                if (at > 0) y += letters.dp(4f)
                item(list, item, at, inner, type, quiet, gap, way + at.toLong())
            }
        }

        private fun item(list: Block.List, item: ListItem, at: Int, inner: Inside, type: Type, quiet: Type, gap: Int, way: List<Long>) {
            val top = y
            val starts = length
            val textsBefore = texts.size
            val task = item.task
            val number = list.start?.let { "${it + at}." }
            first += {
                when {
                    task != null -> letters.texts.write(ReadingWords.task(task))
                    number != null -> number
                    else -> letters.string(Said.string.written_says_bullet)
                }
            }
            if (item.blocks.isEmpty()) {
                mayCut(y)
                say(y, false) { "" }
                y += type.line
            } else {
                item.blocks.forEachIndexed { nth, block ->
                    if (nth > 0) y += letters.dp(if (block is Block.List) 4f else 8f)
                    block(block, inner, way + nth.toLong())
                }
            }
            // The sign stands on the first line of the words, however high that is.
            val words = texts.getOrNull(textsBefore)?.takeIf { item.blocks.first().let { block -> block is Block.Paragraph || block is Block.Heading } }
            val baseline = words?.let { it.top + it.lines.baseline(0) } ?: if (item.blocks.firstOrNull() is Block.Code) top + letters.dp(7f) + letters.language.baseline else top + type.baseline
            if (task != null) return box(task, inner, baseline - type.ascent * 3 / 8, starts)
            val sign = number ?: BULLET
            val width = quiet.paint.measureText(sign)
            val apart = if (number == null) letters.dp(8f) else gap
            val x = if (inner.isFromRight) (inner.right + apart).toFloat() else inner.left - apart - width
            signs += LabelAt(sign, quiet, x, baseline - quiet.baseline, NO_BOX, starts)
        }

        /** The box of a task. It says how it stands and can't be pressed. */
        private fun box(isDone: Boolean, inner: Inside, middle: Int, starts: Int) {
            val size = scaled(16f)
            val left = if (inner.isFromRight) inner.right + scaled(8f) else inner.left - scaled(8f) - size
            val top = middle - size / 2
            val radius = scaled(4.5f).toFloat()
            if (isDone) {
                signs += Shape(left, top, left + size, top + size, NO_BOX, starts, radius, fill = letters.soft)
                signs += SignAt(letters.tick, left.toFloat(), top, size.toFloat(), letters.paper, starts)
            } else {
                signs += Shape(left, top, left + size, top + size, NO_BOX, starts, radius, stroke = letters.faint, width = 1.5f * letters.density)
            }
        }

        private fun quote(quote: Block.Quote, inside: Inside, way: List<Long>) {
            val isFromRight = quote.blocks.firstNotNullOfOrNull { it.texts().firstOrNull() }?.let { Lines.isFromRight(it.text) } == true
            val top = y
            val bar = letters.dp(2f)
            val starts = length
            val place = grounds.size
            blocks(quote.blocks, inside.indented(bar + letters.dp(12f), isFromRight, isSoft = true), way, 0)
            val left = if (isFromRight) inside.right - bar else inside.left
            grounds.add(place, Shape(left, top, left + bar, y, NO_BOX, starts, fill = letters.faint))
        }

        // Code

        private fun code(code: Block.Code, inside: Inside, way: List<Long>) {
            val top = y
            val pad = letters.dp(12f)
            val starts = length
            val ground = grounds.size
            mayCut(top, 2)
            y += letters.dp(7f)
            val label = letters.language
            signs += CopyAt(letters, way, inside.right - pad, y, starts)
            val copy = maxOf(letters.copy.width, letters.copied.width) + letters.dp(5f) + scaled(15f)
            places += Place((inside.right - pad - copy).toFloat(), y.toFloat(), (inside.right - pad).toFloat(), (y + label.line).toFloat(), NO_BOX, Found.Copies(way, code.text.text))
            if (code.language.isNotEmpty()) {
                val room = (inside.width - 2 * pad - copy - letters.dp(12f)).toFloat()
                val name = TextUtils.ellipsize(code.language, label.paint, maxOf(0f, room), TextUtils.TruncateAt.END).toString()
                signs += LabelAt(name, label, (inside.left + pad).toFloat(), y, NO_BOX, starts)
            }
            first += {
                val lines = code.of ?: (code.text.text.count { it == '\n' } + 1L)
                listOfNotNull(letters.string(Said.string.written_says_code), code.language.ifEmpty { null }, letters.texts.write(ReadingWords.lines(lines))).joinToString(", ")
            }
            y += label.line + letters.dp(6f)
            val inBox = y
            val type = types(inside).code
            val text = code.text
            val colors = colorsOf(text, inside)
            val box = boxes.size
            var widest = 0f
            var from = 0
            // A layout for each dozen of lines. So a line of a long piece is drawn as quickly as one of a short piece, however many colors it has.
            while (from <= text.text.length) {
                var end = from
                var count = 0
                while (true) {
                    val next = text.text.indexOf('\n', end).let { if (it < 0) text.text.length else it }
                    count++
                    end = next
                    if (count == LINES_IN_PIECE || next == text.text.length) break
                    end = next + 1
                }
                val lines = straight(Cast(text.text.substring(from, end), emptyList()), type)
                widest = maxOf(widest, lines.widest())
                mayCut(y, count)
                val at = TextAt(lines, colors.part(from, end), inside.left + pad, y, box, nth, from, starts + from)
                texts += at
                say(y, false) { at.lines.cast.text }
                y += lines.height
                from = end + 1
                if (end == text.text.length) break
            }
            nth++
            length += text.text.length
            y += pad
            boxes += Box(inside.left, inBox, inside.right, y, maxOf(0, widest.up() + 2 * pad - inside.width), false)
            code.of?.let { showsAll(letters.texts.write(ReadingWords.allLines(it)), way, inside.left + pad, inside.width - 2 * pad, letters.dp(2f), letters.dp(12f)) }
            grounds.add(ground, Shape(inside.left, top, inside.right, y, NO_BOX, starts, letters.dp(10f).toFloat(), letters.codeGround))
        }

        /** Lines of code: they never break, and run from left to right, so that columns stay columns. */
        private fun straight(code: Cast, type: Type): Lines {
            find(code, type, false) { true }?.let { return it }
            // Android's own stops for tabs are narrower than one letter.
            val tabs = ArrayList<Widened>()
            var column = 0
            var longest = 0
            code.text.forEachIndexed { at, letter ->
                if (letter == '\t') {
                    val width = TAB - column % TAB
                    tabs += Widened(at, at + 1, Wide.ATab(width))
                    column += width
                } else if (letter == '\n') column = 0 else column++
                longest = maxOf(longest, column)
            }
            Counts.now?.let { it.lay.incrementAndGet() }
            // No letter is wider than this, so there's room for the longest line.
            val room = ((longest + 2) * type.paint.textSize * 1.5f).up()
            val layout = Lines.layout(Lines.precomputed(atoms.over(Cast(code.text, tabs), type, room), type, false), type, room, false, Layout.Alignment.ALIGN_NORMAL)
            return Lines(code, type, false, layout, layout.lineCount, code.text.length)
        }

        private fun showsAll(words: String, way: List<Long>, left: Int, width: Int, above: Int, below: Int) {
            y += above
            // The block isn't divided here: these words belong to the last lines. A piece with nothing to read out has no actions for TalkBack, either.
            val type = letters.more
            val shown = TextUtils.ellipsize(words, type.paint, width.toFloat(), TextUtils.TruncateAt.END).toString()
            signs += LabelAt(shown, type, left.toFloat(), y, NO_BOX, length)
            places += Place(left.toFloat(), y.toFloat(), left + type.paint.measureText(shown), (y + type.line).toFloat(), NO_BOX, Found.ShowsAll(way, words))
            y += type.line + below
        }

        private fun diagram(code: Block.Code, inside: Inside, way: List<Long>): Boolean {
            if (draws == null || !code.isDiagram || room.look == WordsLook.Stopped) return false
            val pad = letters.dp(12f)
            val width = inside.width - 2 * pad
            val large = letters.density * letters.scale
            val diagram = draws.diagram(code.text.text, width / large, letters.isDark) ?: return false
            if (diagram.width <= 0f || diagram.height <= 0f) return false
            // One that is still wider than its room is made smaller here. Alone on its page it can be moved.
            val drawn = minOf(width.toFloat(), diagram.width * large)
            val height = (diagram.height * drawn / diagram.width).up()
            val top = y
            mayCut(top, LINES_IN_PIECE)
            y += 2 * pad + height
            grounds += Shape(inside.left, top, inside.right, y, NO_BOX, length, letters.dp(12f).toFloat(), letters.reply)
            grounds += PictureAt(DiagramPainter(diagram), inside.left + ((inside.width - drawn) / 2).roundToInt(), top + pad, drawn.roundToInt(), y - pad, length)
            places += Place(inside.left.toFloat(), top.toFloat(), inside.right.toFloat(), y.toFloat(), NO_BOX, Found.ADiagram(way))
            first += { letters.string(Said.string.written_says_diagram) }
            say(top, false) { diagram.words.joinToString(", ") }
            // Its source is one text that nobody sees, so the texts behind it keep their numbers.
            nth++
            length += code.text.text.length
            hasDiagram = true
            return true
        }

        // Tables

        private inner class Cell(val text: StyledText, val type: Type, inside: Inside, private val isTurned: Boolean) {
            val cast = Cast.of(text, types(inside).isAlive)
            val isFromRight = Lines.isFromRight(text.text)
            private val most = letters.dp(WIDEST_COLUMN)
            private val old = find(cast, type, isFromRight) { true }
            private val new = if (old != null) null else fresh(most, Layout.Alignment.ALIGN_NORMAL)

            /** How wide it wants to be, and at most as wide as a column gets. */
            val natural = (old ?: new!!).natural

            private fun fresh(width: Int, align: Layout.Alignment, natural: Int? = null): Lines {
                Counts.now?.let { it.lay.incrementAndGet() }
                val layout = Lines.layout(Lines.precomputed(atoms.over(cast, type, minOf(width, most)), type, isFromRight), type, width, isFromRight, align)
                val lines = Lines(cast, type, isFromRight, layout, layout.lineCount, cast.text.length)
                val isBroken = layout.lineCount > cast.text.count { it == '\n' } + 1
                return Lines(cast, type, isFromRight, layout, layout.lineCount, cast.text.length, natural ?: if (isBroken) most else lines.widest().up())
            }

            fun lines(width: Int, align: Align): Lines {
                val how = when (align) {
                    Align.Center -> Layout.Alignment.ALIGN_CENTER
                    Align.Right -> if (isFromRight) Layout.Alignment.ALIGN_NORMAL else Layout.Alignment.ALIGN_OPPOSITE
                    Align.Left -> if (isFromRight) Layout.Alignment.ALIGN_OPPOSITE else Layout.Alignment.ALIGN_NORMAL
                    // Where its column begins, also when the words themselves run the other way.
                    Align.Unset -> if (isFromRight == isTurned) Layout.Alignment.ALIGN_NORMAL else Layout.Alignment.ALIGN_OPPOSITE
                }
                fun fits(lines: Lines): Boolean {
                    if (lines.layout.alignment != how) return false
                    if (lines.layout.width == width) return true
                    // Words that stand at the left and fit look the same in any width.
                    return how == Layout.Alignment.ALIGN_NORMAL && !isFromRight && natural < most && natural <= width && natural <= lines.layout.width
                }
                new?.let { if (fits(it)) return it }
                find(cast, type, isFromRight, ::fits)?.let { return it }
                return fresh(width, how, natural)
            }
        }

        private fun table(table: Block.Table, inside: Inside, way: List<Long>) {
            val starts = length
            val count = maxOf(table.columns.size, table.head.size)
            if (count == 0) return
            val types = types(inside)
            // In Arabic or Hebrew the first column stands at the right.
            val isFromRight = table.head.firstOrNull { it.text.isNotBlank() }?.let { Lines.isFromRight(it.text) } == true
            val rows = (listOf(table.head) + table.rows.map { it.cells }).mapIndexed { row, cells ->
                cells.take(count).map { Cell(it, if (row == 0) types.head else types.cell, inside, isFromRight) }
            }
            val between = letters.dp(16f)
            val widths = IntArray(count) { column ->
                val widest = rows.maxOf { it.getOrNull(column)?.natural ?: 0 }
                widest.coerceIn(letters.dp(LEAST_COLUMN), letters.dp(WIDEST_COLUMN)) + if (column < count - 1) between else 0
            }
            val wanted = widths.sum()
            val isWide = wanted > inside.width
            if (!isWide) {
                // What is left over goes to the columns in the proportion of what they need.
                var given = 0
                var needed = 0L
                for (column in 0 until count) {
                    needed += widths[column]
                    val end = (needed * inside.width / wanted).toInt()
                    widths[column] = end - given
                    given = end
                }
            }
            val content = widths.sum()
            val box = if (isWide) boxes.size else NO_BOX
            val lefts = IntArray(count)
            var x = 0
            for (column in 0 until count) {
                lefts[column] = inside.left + if (isFromRight) content - x - widths[column] + (if (column < count - 1) between else 0) else x
                x += widths[column]
            }
            val top = y
            rows.forEachIndexed { row, cells ->
                val above = letters.dp(if (row == 0) 8f else 11f)
                val lines = cells.mapIndexed { column, cell -> cell.lines(widths[column] - if (column < count - 1) between else 0, table.columns.getOrElse(column) { Align.Unset }) }
                mayCut(y, maxOf(1, lines.maxOfOrNull { it.count } ?: 1))
                if (row > 0) grounds += Shape(inside.left, y, inside.left + content, y + letters.hair, box, length, fill = letters.hairline)
                if (row > 0 || rows.size == 1) sayRow(table, cells, row)
                cells.forEachIndexed { column, cell ->
                    val at = TextAt(lines[column], colorsOf(cell.text, inside), lefts[column], y + above, box, nth, 0, length)
                    put(at, cell.text, inside)
                    nth++
                    length += cell.text.text.length
                }
                // Cells that the table has no column for aren't seen, but they keep their numbers.
                val all = if (row == 0) table.head else table.rows[row - 1].cells
                for (hidden in all.drop(count)) {
                    nth++
                    length += hidden.text.length
                }
                y += 2 * above + maxOf(lines.maxOfOrNull { it.height } ?: 0, types.cell.line)
            }
            if (isWide) {
                // It goes on up to the edge of the screen, and at its end the last column stands where the words do.
                val left = if (inside.left == 0) -room.edge else inside.left
                val right = if (inside.right == room.width) room.width + room.edge else inside.right
                boxes += Box(left, top, right, y, content - inside.width, isFromRight)
            }
            table.of?.let { showsAll(letters.texts.write(ReadingWords.allRows(it)), way, inside.left, inside.width, letters.dp(6f), 0) }
            check(length >= starts)
        }

        private fun sayRow(table: Block.Table, cells: List<Cell>, row: Int) = say(y, false) {
            cells.mapIndexed { column, cell ->
                val name = if (row == 0) "" else table.head.getOrNull(column)?.part(tone = ::tone).orEmpty()
                val words = cell.text.part(tone = ::tone)
                if (name.isBlank()) words else "$name: $words"
            }.joinToString(", ")
        }

        // Cards

        private fun callout(callout: Block.Callout, inside: Inside, way: List<Long>) {
            val top = y
            val starts = length
            val pad = letters.dp(12f)
            val size = letters.dp(18f) * minOf(letters.scale, 1.5f)
            val edge = letters.dp(15f)
            val beside = edge + size.roundToInt() + letters.dp(10f)
            val isFromRight = callout.texts().firstOrNull { it.text.isNotBlank() }?.let { Lines.isFromRight(it.text) } == true
            val place = grounds.size
            y += pad
            val inner = Inside(inside.left + if (isFromRight) pad else beside, inside.width - beside - pad, isFromRight, inside.isSoft, true)
            val color = letters.tone(callout.tone)
            val line = callout.title?.let { letters.title.line } ?: types(inner).text.line
            val x = if (isFromRight) inside.right - edge - size else (inside.left + edge).toFloat()
            signs += SignAt(letters.sign(callout.tone), x, y + ((line - size) / 2).roundToInt(), size, color, starts)
            tone(callout.tone)?.let { first += { it } }
            callout.title?.let {
                text(it, letters.title, inner)
                if (callout.blocks.isNotEmpty()) y += letters.dp(3f)
            }
            blocks(callout.blocks, inner, way, letters.dp(8f))
            y = maxOf(y, top + pad + size.roundToInt()) + pad
            grounds.add(place, card(inside, top, starts))
            grounds.add(place + 1, stripe(inside, top, starts, color, isFromRight))
        }

        /**
         * Straight, at the edge where a line begins, and cut off by the round corners of the card: the same as on the card of an approval (`ApprovalCard` in `ui/`),
         * which is drawn by Compose and only as a whole.
         */
        private fun stripe(inside: Inside, top: Int, starts: Int, color: Int, isFromRight: Boolean): AreaAt {
            val wide = letters.dp(4f)
            val radius = letters.dp(CARD_CORNER).toFloat()
            val card = Path().apply { addRoundRect(inside.left.toFloat(), top.toFloat(), inside.right.toFloat(), y.toFloat(), radius, radius, Path.Direction.CW) }
            val from = if (isFromRight) inside.right - wide else inside.left
            card.op(Path().apply { addRect(from.toFloat(), top.toFloat(), (from + wide).toFloat(), y.toFloat(), Path.Direction.CW) }, Path.Op.INTERSECT)
            return AreaAt(card, color, top, y, starts)
        }

        private fun card(inside: Inside, top: Int, starts: Int) =
            Shape(inside.left, top, inside.right, y, NO_BOX, starts, letters.dp(CARD_CORNER).toFloat(), letters.card, letters.hairline, 0.75f * letters.density)

        private fun linkCard(card: Block.LinkCard, inside: Inside) {
            val top = y
            val starts = length
            val pad = letters.dp(14f)
            val place = grounds.size
            // It's never divided, so its lines count as one piece.
            mayCut(top)
            val inner = Inside(inside.left + pad, inside.width - 2 * pad, false, inside.isSoft, true)
            y += letters.dp(12f)
            whole {
                text(card.title, letters.title, inner, isSaid = false)
                card.about?.let {
                    y += letters.dp(2f)
                    text(it, letters.about, inner, isSaid = false)
                }
            }
            y += letters.dp(5f)
            val type = letters.small
            val size = scaled(13f).toFloat()
            signs += SignAt(letters.chain, inner.left.toFloat(), y + ((type.line - size) / 2).roundToInt(), size, letters.soft, starts)
            val x = inner.left + size + letters.dp(4f)
            val host = TextUtils.ellipsize(card.host, type.paint, maxOf(0f, inner.right - x), TextUtils.TruncateAt.START).toString()
            signs += LabelAt(host, type, x, y, NO_BOX, starts)
            y += type.line + letters.dp(12f)
            grounds.add(place, card(inside, top, starts))
            val words = card.title.part()
            if (types(inside).isAlive) places += Place(inside.left.toFloat(), top.toFloat(), inside.right.toFloat(), y.toFloat(), NO_BOX, Found.Link(Target.Web(card.address, card.misled), words))
            say(top, false) { listOfNotNull(words, card.about?.part(), card.host).joinToString(", ") }
        }

        /** Nothing that is put here is divided. */
        private inline fun whole(puts: () -> Unit) {
            val before = sinceCut
            sinceCut = -1_000_000
            puts()
            sinceCut = before + (sinceCut + 1_000_000)
        }
    }

    internal companion object {
        /** A piece with this many lines takes a small part of a frame to draw, and a screen has only a few of them. */
        const val LINES_IN_PIECE = 12

        /** So many letters go into one layout. */
        const val LONGEST = 4_000
        private const val TAB = 4
        private const val BULLET = "•"

        // In dp

        /** How far a number may stand out of its list. The room beside the words is wider than that, on a page and on a card. */
        private const val HANGS = 12f
        private const val CARD_CORNER = 12f
        private const val LEAST_WIDTH = 120f
        private const val LEAST_COLUMN = 56f
        private const val WIDEST_COLUMN = 240f
    }
}

/** The app's own words below something, over several lines. */
internal class LinesAt(val lines: Lines, val x: Int, top: Int, starts: Int) : Thing(top, top + lines.height, NO_BOX, starts)

internal val Block.Code.isDiagram get() = language.equals("mermaid", ignoreCase = true) && of == null && text.text.isNotBlank()

/** What stands between a block and the next one. A heading belongs to what follows it. */
internal fun Letters.gap(above: Block): Int = dp(if (above is Block.Heading) 8f else 12f)

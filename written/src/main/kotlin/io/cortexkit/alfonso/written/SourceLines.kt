package io.cortexkit.alfonso.written

import android.graphics.RectF
import android.text.Layout
import android.text.TextPaint
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.referentialEqualityPolicy
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.words.Style
import io.cortexkit.alfonso.bridge.words.Styled
import java.util.concurrent.FutureTask
import java.util.concurrent.TimeUnit
import java.util.concurrent.TimeoutException
import kotlin.math.ceil
import kotlin.math.roundToInt
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.asExecutor
import kotlinx.coroutines.withContext

// Lines of a file: each is a row of a list. A file can have ninety thousand of them, so they are measured only near those that are seen, away from the
// main thread, and given back behind it.

/**
 * One line as it comes from the core.
 *
 * @property styles its colors, which can come later than the line. Only [Style.Ink] counts here.
 * @property missing so many bytes of it are left out at its end.
 */
class SourceLine(val text: String, val styles: List<Styled> = emptyList(), val missing: Long = 0) {
    fun with(styles: List<Styled>) = SourceLine(text, styles, missing)
}

/** One line that was measured. Height, drawing and places of letters come from it. */
internal class MeasuredLine(val of: SourceLine, val lines: Lines, private val colors: Colors, val isFor: LineRoom) {
    val height get() = lines.height

    /** How wide its letters are. */
    val width = ceil(lines.widest()).toInt()

    /** The line as a block of its own, for the parts that mark and tint words. Its number is that of the block. */
    val drawn = Drawn(
        lines.height, intArrayOf(0, lines.height), emptyList(), listOf(TextAt(lines, colors, 0, 0, NO_BOX, 0, 0, 0)), emptyList(), emptyList(), emptyList(), emptyList(), lines.length, false, 0,
    )

    /** The same letters in other colors. Nothing is measured for that. */
    fun with(line: SourceLine) = MeasuredLine(line, lines, colorsOf(line, isFor.letters), isFor)

    /** Where these letters stand in each line that they reach over. The areas count from the upper left corner. */
    fun areas(from: Int, until: Int, does: (RectF) -> Unit) {
        val area = RectF()
        val end = minOf(until, lines.length)
        if (from >= end) return
        for (line in lines.lineOf(from)..lines.lineOf(end - 1)) {
            val a = maxOf(from, lines.start(line))
            val b = minOf(end, lines.end(line))
            if (a >= b) continue
            lines.reach(line, a, b, area)
            does(area)
        }
    }

    companion object {
        fun of(line: SourceLine, room: LineRoom): MeasuredLine {
            val letters = room.letters
            val type = letters.types(KIND).code
            val cast = Cast(line.text, tabsOf(line.text))
            // Without a width it's one line, and no letter is wider than this.
            val width = room.width ?: ((lengthOf(line.text) + 2) * type.paint.textSize * 1.5f).up()
            Counts.now?.let { it.lay.incrementAndGet() }
            val layout = Lines.layout(Lines.precomputed(Atoms(letters).over(cast, type, width), type, false), type, width, false, Layout.Alignment.ALIGN_NORMAL)
            return MeasuredLine(line, Lines(cast, type, false, layout, layout.lineCount, line.text.length), colorsOf(line, letters), room)
        }

        /** Code is set in smaller letters than on a page of words, so that more of a line can be seen. */
        internal val KIND = Letters.Kind(WordsLook.Small)

        private fun colorsOf(line: SourceLine, letters: Letters): Colors {
            val runs = ArrayList<Int>()
            for (one in line.styles) (one.style as? Style.Ink)?.let { runs += listOf(one.letters.from.toInt(), one.letters.until.toInt(), letters.ink(it.ink)) }
            return if (runs.isEmpty()) Colors.None else Colors(runs.toIntArray())
        }

        /** Android's own stops for tabs are narrower than one letter. */
        private fun tabsOf(text: String): List<Widened> {
            if ('\t' !in text) return emptyList()
            val tabs = ArrayList<Widened>()
            var column = 0
            text.forEachIndexed { at, letter ->
                if (letter == '\t') {
                    val width = TAB - column % TAB
                    tabs += Widened(at, at + 1, Wide.ATab(width))
                    column += width
                } else column++
            }
            return tabs
        }

        private fun lengthOf(text: String) = text.length + text.count { it == '\t' } * (TAB - 1)
        private const val TAB = 4
    }
}

/** @property width where a line breaks. Null when each stays on one line, and the page moves sideways. */
internal data class LineRoom(val letters: Letters, val width: Int?)

/**
 * The lines of one text that have come so far, by their numbers, and the measured ones near the place where the person is.
 *
 * For the main thread. Each line has a state of its own, so one that comes or gets its colors draws only its own row.
 */
@Stable
class SourceLines : Markable {
    private val lines = HashMap<Long, SourceLine>()
    private val shown = HashMap<Long, MutableState<MeasuredLine?>>()

    /** Another number each time when lines have come. */
    var came by mutableLongStateOf(0L)
        private set

    /** The width of the widest line that was measured, in pixels. */
    internal var widest by mutableIntStateOf(0)
        private set
    private var room: LineRoom? = null

    /** Lines of the text that was here before, see [goesOnFrom]. */
    private val borrowed = HashSet<Long>()

    /** The first lines, when they weren't ready in time. */
    private var coming: FutureTask<List<Pair<Long, MeasuredLine>>>? = null

    override fun text(block: Long, text: Int): String? = if (text == 0) lines[block]?.text else null
    override fun drawn(block: Long): Drawn? = shown[block]?.value?.drawn
    override fun first(): Spot? = lines.keys.minOrNull()?.let { Spot(it, 0, 0) }
    override fun last(): Spot? = lines.keys.maxOrNull()?.let { Spot(it, 0, lines.getValue(it).text.length) }

    /** Lines that haven't come aren't in it: somebody can only mark what they have seen, and "Select all" means what is there. */
    override fun words(from: Spot, to: Spot): String = (from.block..to.block).mapNotNull { number ->
        val text = lines[number]?.text ?: return@mapNotNull null
        text.substring(if (number == from.block) minOf(from.letter, text.length) else 0, if (number == to.block) minOf(to.letter, text.length) else text.length)
    }.joinToString("\n")

    fun has(number: Long) = number in lines && number !in borrowed
    fun line(number: Long): SourceLine? = lines[number]
    val isEmpty get() = lines.isEmpty()

    /** Takes over lines that are new or have other colors, by their numbers. */
    fun put(new: List<Pair<Long, SourceLine>>) {
        if (new.isEmpty()) return
        for ((number, line) in new) {
            lines[number] = line
            borrowed -= number
            val state = shown[number] ?: continue
            val before = state.value ?: continue
            // A line that goes on, as the last one of a running command does, stays as it was until its new letters are measured. Otherwise it would blink.
            if (before.of.text == line.text) state.value = before.with(line)
        }
        came++
    }

    fun color(new: List<Pair<Long, List<Styled>>>) = put(new.mapNotNull { (number, styles) -> lines[number]?.let { number to it.with(styles) } })

    /**
     * This text takes the place of another one in which the same lines have other numbers: line `n` there is line `n + shift` here. Those are shown until its
     * own ones have come, so nothing blinks and nothing is measured twice.
     */
    fun goesOnFrom(other: SourceLines, shift: Long, within: LongRange) {
        for ((number, line) in other.lines) {
            val here = number + shift
            if (here !in within || here in lines) continue
            lines[here] = line
            borrowed += here
            other.shown[number]?.value?.let { stateOf(here).value = it }
        }
        widest = maxOf(widest, other.widest)
        came++
    }

    /** Lets go of all lines but these, for a text that goes on for as long as a command runs. */
    fun keeps(isKept: (Long) -> Boolean) {
        if (lines.keys.all(isKept)) return
        lines.keys.retainAll(isKept)
        borrowed.retainAll(isKept)
        for (number in shown.keys.filterNot(isKept)) shown.remove(number)?.value = null
    }

    /** The text is another one now. */
    fun beginsAnew() {
        lines.clear()
        borrowed.clear()
        shown.values.forEach { it.value = null }
        shown.clear()
        widest = 0
        came++
    }

    internal fun shown(number: Long): MeasuredLine? = stateOf(number).value

    private fun stateOf(number: Long) = shown.getOrPut(number) { mutableStateOf(null, referentialEqualityPolicy()) }

    /** The same, measured here and now if nobody has done it before: for a row whose height has to be known. */
    internal fun now(number: Long, room: LineRoom): MeasuredLine? {
        val state = stateOf(number)
        state.value?.takeIf { it.isFor == room && it.of.text == lines[number]?.text }?.let { return it }
        return lines[number]?.let { MeasuredLine.of(it, room) }?.also { takes(listOf(number to it)) }
    }

    private fun takes(new: List<Pair<Long, MeasuredLine>>) {
        for ((number, measured) in new) {
            // While it was measured, its colors can have come.
            val line = lines[number]?.takeIf { it.text == measured.of.text } ?: continue
            stateOf(number).value = if (measured.of === line) measured else measured.with(line)
        }
        val wide = new.maxOfOrNull { it.second.width } ?: 0
        if (wide > widest) widest = wide
    }

    /** With other letters or another width everything is measured anew. What is seen stays until then. */
    private fun wants(range: LongRange, room: LineRoom): List<Pair<Long, SourceLine>> {
        if (this.room != room) {
            this.room = room
            widest = 0
        }
        return range.mapNotNull { number -> lines[number]?.takeIf { line -> shown[number]?.value.let { it?.isFor != room || it.of.text != line.text } }?.let { number to it } }
    }

    /**
     * Measures those of these lines that aren't yet, on other threads, and gives back what is far from them: the measured lines are most of the memory that a
     * long file takes.
     */
    internal suspend fun measures(range: LongRange, room: LineRoom) {
        // What a page has stopped waiting for isn't measured twice.
        coming?.let { late -> takes(withContext(Dispatchers.Default) { late.get() }) }
        coming = null
        for (part in wants(range, room).chunked(AT_ONCE)) takes(withContext(Dispatchers.Default) { part.map { (number, line) -> number to MeasuredLine.of(line, room) } })
        if (shown.size > KEEPS) {
            val near = range.first - KEEPS / 3..range.last + KEEPS / 3
            val far = shown.keys.filter { it !in near }
            for (number in far) shown.remove(number)?.value = null
        }
    }

    /**
     * The same for the first lines that anybody sees. The page waits for them a moment, so that it doesn't begin empty: other threads do the work, and
     * after [WAITS] it goes on without them.
     */
    internal fun begins(range: LongRange, room: LineRoom) {
        val new = wants(range, room)
        if (new.isEmpty()) return
        val work = FutureTask { new.map { (number, line) -> number to MeasuredLine.of(line, room) } }
        Dispatchers.Default.asExecutor().execute(work)
        try {
            takes(work.get(WAITS, TimeUnit.MILLISECONDS))
        } catch (_: TimeoutException) {
            coming = work
        }
    }

    /** For the tests: so many measured lines are held. */
    internal val held get() = shown.values.count { it.value != null }

    private companion object {
        /** So many are measured before the first of them are shown. */
        const val AT_ONCE = 60

        /** So many measured lines are held at least: ten screens and more. */
        const val KEEPS = 900
        const val WAITS = 100L
    }
}

/** The letters of the numbers beside the lines: a little smaller than the code, and pale. */
internal fun numbersOf(letters: Letters): Type {
    val code = letters.types(MeasuredLine.KIND).code
    return Type(TextPaint(code.paint).apply { textSize *= 0.92f; color = letters.faint }, code.line, code.base)
}

/** How high each row is where no line breaks, and how wide the numbers are. All in pixels. */
internal class LineSizes(letters: Letters, last: Long, hasNotes: Boolean) {
    val numbers = numbersOf(letters)
    val line = letters.types(MeasuredLine.KIND).code.line
    private val gutter = if (hasNotes) letters.dp(26f) else 0

    /** Where the numbers end. */
    val numbersEnd = gutter + maxOf(letters.dp(38f), letters.dp(12f) + (numbers.paint.measureText("0") * last.toString().length).roundToInt())

    /** Where the text begins. */
    val text = numbersEnd + letters.dp(14f)
    val end = letters.dp(16f)
}

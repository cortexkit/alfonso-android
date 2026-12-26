package io.cortexkit.alfonso.written

import android.graphics.Canvas
import android.graphics.Path
import android.graphics.RectF
import android.graphics.text.LineBreaker
import android.text.Layout
import android.text.PrecomputedText
import android.text.SpannableString
import android.text.Spanned
import android.text.StaticLayout
import android.text.TextDirectionHeuristics
import android.text.TextPaint
import android.text.style.CharacterStyle
import androidx.core.graphics.withClip
import androidx.core.graphics.withTranslation
import java.text.Bidi
import kotlin.math.ceil

/**
 * One text, or a part of a long one, broken into lines.
 *
 * It's the one object from which the height, the drawing, the touch and the marked area of these words come. Nothing in it changes but the colors, and
 * those only on the main thread, while it's drawn.
 *
 * @property count so many of its lines count. A part of a long text ends where a line ends, and what Android has laid out behind that belongs to the
 *   next part.
 * @property length so many letters stand in those lines.
 * @property natural how wide its longest line would be if none had to break, as far as somebody has asked for that.
 */
internal class Lines(val cast: Cast, val type: Type, val isFromRight: Boolean, val layout: StaticLayout, val count: Int, val length: Int, val natural: Int = 0) {
    private val text = layout.text as PrecomputedText

    /** Something in it is written from right to left, so letters that follow each other can stand anywhere in the line. */
    private val isMixed = isFromRight || Bidi.requiresBidi(cast.text.toCharArray(), 0, cast.text.length)

    /**
     * The same lines once more, in which the place of each letter can be found. [PrecomputedText] keeps only how wide whole words are, and answers with
     * the end of the word. It takes as long as measuring, so it's only made for what a person marks and for places in mixed directions.
     */
    val letters: StaticLayout by lazy { builder(SpannableString(text), layout.paint, layout.width, isFromRight, layout.alignment, type).build() }

    val height = if (count == layout.lineCount) layout.height + type.extra else layout.getLineTop(count)

    fun top(line: Int) = layout.getLineTop(line)
    fun bottom(line: Int) = if (line == count - 1) height else layout.getLineTop(line + 1)
    fun start(line: Int) = layout.getLineStart(line)
    fun end(line: Int) = minOf(length, layout.getLineEnd(line))
    fun left(line: Int) = layout.getLineLeft(line)
    fun right(line: Int) = layout.getLineRight(line)
    fun baseline(line: Int) = type.lead + layout.getLineBaseline(line)

    fun lineOf(letter: Int) = layout.getLineForOffset(letter.coerceIn(0, length)).coerceAtMost(count - 1)
    fun lineAt(y: Int) = layout.getLineForVertical(y).coerceAtMost(count - 1)

    /** How wide the letters of the widest line really are. */
    fun widest(): Float {
        var most = 0f
        for (line in 0 until count) most = maxOf(most, layout.getLineMax(line))
        return most
    }

    /** Where the gap before this letter lies in its line, from the left edge of the layout. */
    fun x(line: Int, letter: Int): Float = when {
        letter <= start(line) && !isMixed -> left(line)
        // The place behind the last letter of a line is the beginning of the next one for Android.
        letter >= layout.getLineEnd(line) && line < layout.lineCount - 1 ->
            if (layout.getParagraphDirection(line) == Layout.DIR_LEFT_TO_RIGHT) right(line) else left(line)
        isMixed -> letters.getPrimaryHorizontal(letter)
        else -> left(line) + text.getWidth(start(line), letter)
    }

    /** From where to where these letters reach in their line. In mixed directions something else can stand between them. */
    fun reach(line: Int, from: Int, until: Int, into: RectF) {
        if (!isMixed) {
            into.set(x(line, from), top(line).toFloat(), x(line, until), bottom(line).toFloat())
            return
        }
        val path = Path()
        letters.getSelectionPath(from, until, path)
        path.computeBounds(into, true)
        // When the letters go up to the end of the line, Android marks the rest of the room, too.
        into.set(maxOf(into.left, left(line)), top(line).toFloat(), minOf(into.right, right(line)), bottom(line).toFloat())
    }

    /** Lets only these letters be drawn from now on, and with [isRest] only the other ones. The canvas begins where the lines do. */
    fun clip(canvas: Canvas, from: Int, isRest: Boolean) {
        val line = lineOf(from)
        val area = Path()
        area.addRect(-FAR, (if (isRest) 0 else bottom(line)).toFloat(), FAR, (if (isRest) top(line) else height).toFloat(), Path.Direction.CW)
        val start = start(line)
        val end = end(line)
        val (first, last) = if (isRest) start to from else from to end
        if (first < last || !isRest) {
            val its = RectF()
            reach(line, first, last, its)
            // Slanted letters hang over their own width a little, so the open side of the line stays open.
            if (!isMixed) if (isRest) its.left = -FAR else its.right = FAR
            area.addRect(its, Path.Direction.CW)
        }
        canvas.clipPath(area)
    }

    /** The area of these letters in each of their lines. The canvas begins where the lines do. */
    fun drawMark(canvas: Canvas, from: Int, until: Int, seen: IntRange, paint: android.graphics.Paint) {
        val path = Path()
        for (line in maxOf(lineOf(from), seen.first)..minOf(lineOf(maxOf(from, until - 1)), seen.last)) {
            val a = maxOf(from, start(line))
            val b = minOf(until, end(line))
            if (a >= b) continue
            if (!isMixed) {
                // Blanks at the end of a line aren't seen, and neither is their mark.
                canvas.drawRect(x(line, a), top(line).toFloat(), minOf(x(line, b), right(line)), bottom(line).toFloat(), paint)
                continue
            }
            path.rewind()
            letters.getSelectionPath(a, b, path)
            canvas.withClip(left(line), top(line).toFloat(), right(line), bottom(line).toFloat()) {
                // Android leaves out the room between two lines, and with it a mark over several lines would have gaps.
                scale(1f, 4f, 0f, top(line).toFloat())
                drawPath(path, paint)
            }
        }
    }

    /** A line below these letters, in each of their lines. */
    fun drawUnder(canvas: Canvas, from: Int, until: Int, color: Int) {
        if (from >= until) return
        val area = RectF()
        val high = maxOf(1f, type.paint.density * 1.5f)
        Pens.fill.color = color
        for (line in lineOf(from)..lineOf(until - 1)) {
            val a = maxOf(from, start(line))
            val b = minOf(until, end(line))
            if (a >= b) continue
            reach(line, a, b, area)
            // Blanks at the end of a line have no line below them.
            val right = minOf(area.right, right(line))
            canvas.drawRect(area.left, area.bottom - high, right, area.bottom, Pens.fill)
        }
    }

    // The colors

    private var worn: Colors? = null
    private var spans: Array<CharacterStyle> = emptyArray()

    /** Puts these colors over the words. The same ones again cost nothing. Only on the main thread. */
    private fun wears(colors: Colors) {
        if (worn === colors) return
        val same = worn?.isLike(colors) ?: colors.isNone
        worn = colors
        if (same) return
        for (span in spans) text.removeSpan(span)
        val new = ArrayList<CharacterStyle>()
        colors.each { from, until, color ->
            if (from >= until || from >= cast.text.length) return@each
            val pen = Pen(color)
            text.setSpan(pen, from, minOf(until, cast.text.length), Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
            new += pen
        }
        spans = new.toTypedArray()
        Counts.now?.let { it.dressed++ }
    }

    /** Draws the lines that the canvas shows. It begins at the upper left corner of the first one. */
    fun draw(canvas: Canvas, colors: Colors, around: Around) {
        wears(colors)
        Atoms.around = around
        canvas.withTranslation(0f, type.lead.toFloat()) {
            if (count < layout.lineCount) clipRect(-FAR, -FAR, FAR, height.toFloat() - type.lead)
            layout.draw(this)
        }
    }

    /** How many different spans lie over these lines. Each of them is one more piece of text for Android to draw. */
    fun spansIn(lines: IntRange): Int = text.getSpans(start(lines.first), end(lines.last), Any::class.java).size

    companion object {
        /** Further than any screen is wide. */
        const val FAR = 1_000_000f

        private const val BREAKS = LineBreaker.BREAK_STRATEGY_SIMPLE
        private const val HYPHENS = Layout.HYPHENATION_FREQUENCY_NONE

        private fun direction(isFromRight: Boolean) = if (isFromRight) TextDirectionHeuristics.RTL else TextDirectionHeuristics.LTR

        /** How wide each word is. This is what takes the time. */
        fun precomputed(text: CharSequence, type: Type, isFromRight: Boolean): PrecomputedText {
            Counts.now?.let { it.texts.incrementAndGet() }
            val how = PrecomputedText.Params.Builder(type.paint).setBreakStrategy(BREAKS).setHyphenationFrequency(HYPHENS).setTextDirection(direction(isFromRight)).build()
            return PrecomputedText.create(text, how)
        }

        fun layout(text: PrecomputedText, type: Type, width: Int, isFromRight: Boolean, align: Layout.Alignment): StaticLayout =
            builder(text, type.paint, width, isFromRight, align, type).build()

        private fun builder(text: CharSequence, paint: TextPaint, width: Int, isFromRight: Boolean, align: Layout.Alignment, type: Type) =
            StaticLayout.Builder.obtain(text, 0, text.length, paint, maxOf(1, width))
                .setTextDirection(direction(isFromRight)).setAlignment(align)
                // Line by line. Any other way moves words that are there already when more of them come.
                .setBreakStrategy(BREAKS).setHyphenationFrequency(HYPHENS)
                .setIncludePad(false).setUseLineSpacingFromFallbacks(true).setLineSpacing(type.extra.toFloat(), 1f)

        /** The first letter that has a direction decides for the whole text, also when it has several lines. */
        fun isFromRight(text: String) = TextDirectionHeuristics.FIRSTSTRONG_LTR.isRtl(text, 0, text.length)
    }
}

/**
 * A color for some letters. **Lines under or through the words are no spans:** over a [PrecomputedText] Android asks for the place of a letter inside of a
 * word, gets the end of the word for both ends of the line, and draws nothing. So they are drawn like the ground of code.
 */
private class Pen(private val color: Int) : CharacterStyle() {
    override fun updateDrawState(paint: TextPaint) {
        paint.color = color
    }
}

/**
 * What lies over a text without changing the width of a letter. It's put there after the text was measured, so it can come later, or be another one,
 * and nothing moves.
 *
 * @property runs three numbers each: from where, up to where, and the color.
 */
internal class Colors(private val runs: IntArray) {
    val isNone get() = runs.isEmpty()

    inline fun each(does: (from: Int, until: Int, color: Int) -> Unit) {
        for (at in runs.indices step 3) does(runs[at], runs[at + 1], runs[at + 2])
    }

    fun isLike(other: Colors) = runs.contentEquals(other.runs)

    /** What of it lies over these letters, counted from the first of them. */
    fun part(from: Int, until: Int): Colors {
        if (runs.isEmpty()) return this
        val its = ArrayList<Int>()
        each { a, b, color -> if (a < until && b > from) its += listOf(maxOf(a, from) - from, minOf(b, until) - from, color) }
        return Colors(its.toIntArray())
    }

    companion object {
        val None = Colors(IntArray(0))
    }
}

/** Rounds up, so that the longest line never breaks for a part of a pixel. */
internal fun Float.up() = ceil(this).toInt()

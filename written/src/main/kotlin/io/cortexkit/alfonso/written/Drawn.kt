package io.cortexkit.alfonso.written

import android.graphics.Canvas
import android.graphics.Path
import android.graphics.RectF
import androidx.core.graphics.withSave
import androidx.core.graphics.withTranslation
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.diagram.DiagramPainter
import kotlin.math.roundToInt

/** What lies at a place among written words. */
sealed interface Found {
    /** A link, or the card of a page on the web. */
    data class Link(val target: Target, val words: String) : Found
    data class Fonso(val id: String, val name: String) : Found

    /** The button on a piece of code. */
    data class Copies(val within: List<Long>, val code: String) : Found
    data class ShowsAll(val within: List<Long>, val words: String) : Found
    data class ADiagram(val within: List<Long>) : Found

    /**
     * Only words: the nearest place between two letters.
     *
     * @property text which of the block's texts, in reading order.
     * @property letter so many units of UTF-16 of it stand before the place.
     */
    data class Words(val text: Int, val letter: Int) : Found
}

/** Something that is drawn. All places count from the upper left corner of the block. */
internal sealed class Thing(val top: Int, val bottom: Int, val box: Int, val starts: Int)

/** @param starts so many letters of the block stand before it. So it comes in together with the words that it belongs to. */
internal class Shape(
    val left: Int, top: Int, val right: Int, bottom: Int, box: Int, starts: Int,
    val radius: Float = 0f, val fill: Int = 0, val stroke: Int = 0, val width: Float = 0f,
) : Thing(top, bottom, box, starts)

internal class SignAt(val sign: Path, val x: Float, top: Int, val size: Float, val color: Int, starts: Int) : Thing(top, top + size.roundToInt(), NO_BOX, starts)

/** @property y the line on which the letters stand. */
internal class LabelAt(val text: String, val type: Type, val x: Float, top: Int, box: Int, starts: Int) : Thing(top, top + type.line, box, starts) {
    val y = (top + type.baseline).toFloat()
}

/** An area that is no rectangle, such as the stripe of a card between its round corners. */
internal class AreaAt(val area: Path, val color: Int, top: Int, bottom: Int, starts: Int) : Thing(top, bottom, NO_BOX, starts)

/** The quiet line below the words of a link. It's only there while the link leads somewhere. */
internal class UnderAt(val target: Target, val left: Float, val right: Float, top: Int, bottom: Int, box: Int, starts: Int, val color: Int) : Thing(top, bottom, box, starts)

/** "Copy", or "Copied" for a moment. @property right where it ends. */
internal class CopyAt(val letters: Letters, val within: List<Long>, val right: Int, top: Int, starts: Int) : Thing(top, top + letters.language.line, NO_BOX, starts)

internal class PictureAt(val painter: DiagramPainter, val left: Int, top: Int, val width: Int, bottom: Int, starts: Int) : Thing(top, bottom, NO_BOX, starts)

/** @property from which letter of its text these lines begin with. */
internal class TextAt(val lines: Lines, val colors: Colors, val x: Int, top: Int, box: Int, val nth: Int, val from: Int, starts: Int) :
    Thing(top, top + lines.height, box, starts) {
    val until = from + lines.length

    /** The letters of these lines that lie between two places, counted from the first of them. */
    fun partOf(block: Long, first: Spot, last: Spot): IntRange? {
        if (block < first.block || block > last.block || block == first.block && nth < first.text || block == last.block && nth > last.text) return null
        val start = if (block == first.block && nth == first.text) maxOf(0, first.letter - from) else 0
        val end = if (block == last.block && nth == last.text) minOf(lines.length, last.letter - from) else lines.length
        return if (start < end) start until end else null
    }
}

/** Something that is wider than its room and moves sideways inside of it. @property most how far. */
internal class Box(val left: Int, val top: Int, val right: Int, val bottom: Int, val most: Int, val beginsAtEnd: Boolean)

/** Something that can be touched. One link over two lines has two of them. */
internal class Place(val left: Float, val top: Float, val right: Float, val bottom: Float, val box: Int, val what: Found)

/** What TalkBack says of a part of the block. */
internal class Say(val top: Int, val isHeading: Boolean, val words: () -> String)

internal const val NO_BOX = -1

/** Where a handle or a cursor stands: between two letters. */
internal class Caret(val x: Float, val top: Int, val bottom: Int, val isSeen: Boolean, val isFromRight: Boolean)

/**
 * One measured block. Height, drawing, touch, marks and what is read aloud all come from the same lines, so none of them can be off by a word.
 *
 * It's made on any thread and used on the main thread. It never changes.
 *
 * @property cuts where it may be divided, from 0 to [height]: between two lines, about every twelve of them. When words are added behind it, the places
 *   that were there stay.
 */
class Drawn internal constructor(
    val height: Int,
    val cuts: IntArray,
    private val grounds: List<Thing>,
    internal val texts: List<TextAt>,
    private val signs: List<Thing>,
    internal val boxes: List<Box>,
    internal val places: List<Place>,
    internal val says: List<Say>,
    internal val length: Int,
    /** A drawing that takes long to be made again. Whoever gives measured blocks back keeps this one. */
    internal val hasDiagram: Boolean,
    private val reach: Int,
) {
    /**
     * How far it reaches to the right. Words from right to left stand at the right edge of their room, so they need all of it. So does everything that
     * is drawn on a colored box as wide as the room, such as code, and what can be scrolled sideways.
     */
    internal val widest: Int get() = when {
        boxes.isNotEmpty() || hasDiagram || texts.any { it.lines.isFromRight } -> Int.MAX_VALUE
        else -> maxOf(
            texts.maxOfOrNull { it.x + it.lines.widest().up() } ?: 0,
            (grounds + signs).maxOfOrNull {
                when (it) {
                    is Shape -> it.right
                    is UnderAt -> it.right.up()
                    is SignAt -> (it.x + it.size).up()
                    is LabelAt -> it.x.up() + (it.type.paint.measureText(it.text)).up()
                    is LinesAt -> it.x + it.lines.widest().up()
                    is TextAt, is CopyAt, is PictureAt -> Int.MAX_VALUE
                    else -> 0
                }
            } ?: 0,
        )
    }

    /**
     * Draws what lies between these two heights. The canvas begins at the upper left corner of the block.
     *
     * @param block the number of the block, by which the page knows what is marked in it and how far something has been moved.
     * @param fresh the letters from this one on are new, and drawn only so strong as [strength] says. Nothing is measured for that.
     */
    fun draw(canvas: Canvas, block: Long, from: Int = 0, to: Int = height, around: Around = Around.Nothing, fresh: Int = Int.MAX_VALUE, strength: Float = 1f) {
        canvas.withSave {
            if (from > 0 || to < height) clipRect(-Lines.FAR, from.toFloat(), Lines.FAR, to.toFloat())
            if (fresh >= length || strength >= 1f) {
                draw(this, block, from, to, around, 0, isNew = true)
            } else {
                draw(this, block, from, to, around, fresh, isNew = false)
                val top = topOf(fresh, from, to)
                if (top < to) {
                    val seen = clipBounds
                    // `withSave` ends this layer, too, and then it's laid over the older words.
                    saveLayerAlpha(RectF(seen.left.toFloat(), top.toFloat(), seen.right.toFloat(), to.toFloat()), (strength * 255).roundToInt())
                    draw(this, block, from, to, around, fresh, isNew = true)
                }
            }
        }
        Counts.now?.let { count(it, from, to) }
    }

    /** A line had to end because the room did, and not because somebody has begun a new one. */
    internal val isBroken: Boolean get() = texts.any { text -> text.lines.count > 1 + text.lines.cast.text.count { it == '\n' } }

    private fun count(counts: Counts, from: Int, to: Int) {
        counts.pieces++
        for (text in texts) {
            if (text.bottom <= from || text.top >= to) continue
            val lines = text.lines.lineAt(from - text.top)..text.lines.lineAt(minOf(to, text.bottom) - text.top - 1)
            counts.lines += lines.count()
            counts.spans += text.lines.spansIn(lines)
        }
    }

    /** How far down the first new thing begins. */
    private fun topOf(fresh: Int, from: Int, to: Int): Int {
        var top = to
        for (thing in grounds) if (thing.starts >= fresh) top = minOf(top, thing.top)
        for (thing in signs) if (thing.starts >= fresh) top = minOf(top, thing.top)
        for (text in texts) {
            if (text.starts + text.lines.length <= fresh) continue
            top = minOf(top, text.top + if (text.starts >= fresh) 0 else text.lines.top(text.lines.lineOf(fresh - text.starts)))
        }
        return maxOf(from, top)
    }

    /** @param isNew draws what comes from the letter [edge] on, and otherwise what stands before it. */
    private fun draw(canvas: Canvas, block: Long, from: Int, to: Int, around: Around, edge: Int, isNew: Boolean) {
        fun isWanted(thing: Thing) = thing.bottom > from && thing.top < to && (thing.starts >= edge) == isNew
        for (thing in grounds) if (isWanted(thing)) inBox(canvas, thing.box, block, around) { drawn(canvas, thing, block, around) }
        val marking = around.marking?.takeIf { it.isThere }
        for (text in texts) {
            if (text.bottom <= from || text.top >= to) continue
            val end = text.starts + text.lines.length
            // An empty text has nothing to draw.
            if (if (isNew) end <= edge else text.starts >= edge) continue
            val isSplit = text.starts < edge && end > edge
            inBox(canvas, text.box, block, around) {
                canvas.translate(text.x.toFloat(), text.top.toFloat())
                if (isSplit) text.lines.clip(canvas, edge - text.starts, isRest = !isNew)
                fun behind(first: Spot?, last: Spot?, color: Int) {
                    val part = text.partOf(block, first ?: return, last ?: return) ?: return
                    Pens.mark.color = color
                    text.lines.drawMark(canvas, part.first, part.last + 1, text.lines.lineAt(from - text.top)..text.lines.lineAt(to - text.top), Pens.mark)
                }
                for (tint in around.tints) {
                    behind(tint.from, tint.to, tint.color)
                    if (tint.under != 0) text.partOf(block, tint.from, tint.to)?.let { text.lines.drawUnder(canvas, it.first, it.last + 1, tint.under) }
                }
                if (marking != null) behind(marking.from, marking.to, marking.color)
                text.lines.draw(canvas, text.colors, around)
            }
        }
        for (thing in signs) if (isWanted(thing)) inBox(canvas, thing.box, block, around) { drawn(canvas, thing, block, around) }
    }

    private inline fun inBox(canvas: Canvas, box: Int, block: Long, around: Around, draw: () -> Unit) {
        canvas.withSave {
            if (box != NO_BOX) {
                val its = boxes[box]
                clipRect(its.left, its.top, its.right, its.bottom)
                translate(-moved(box, block, around).toFloat(), 0f)
            }
            draw()
        }
    }

    internal fun moved(box: Int, block: Long, around: Around): Int {
        if (box == NO_BOX) return 0
        val its = boxes[box]
        return (around.sideways(block, box) ?: if (its.beginsAtEnd) its.most else 0).coerceIn(0, its.most)
    }

    private fun drawn(canvas: Canvas, thing: Thing, block: Long, around: Around) = when (thing) {
        is Shape -> {
            if (thing.fill != 0) {
                Pens.fill.color = thing.fill
                canvas.drawRoundRect(thing.left.toFloat(), thing.top.toFloat(), thing.right.toFloat(), thing.bottom.toFloat(), thing.radius, thing.radius, Pens.fill)
            }
            if (thing.stroke != 0) {
                val half = thing.width / 2
                Pens.line.color = thing.stroke
                Pens.line.strokeWidth = thing.width
                val radius = maxOf(0f, thing.radius - half)
                canvas.drawRoundRect(thing.left + half, thing.top + half, thing.right - half, thing.bottom - half, radius, radius, Pens.line)
            }
            Unit
        }
        is UnderAt -> if (around.opens.opens(thing.target)) {
            Pens.fill.color = thing.color
            canvas.drawRect(thing.left, thing.top.toFloat(), thing.right, thing.bottom.toFloat(), Pens.fill)
        } else Unit
        is AreaAt -> {
            Pens.fill.color = thing.color
            canvas.drawPath(thing.area, Pens.fill)
        }
        is SignAt -> sign(canvas, thing.sign, thing.x, thing.top.toFloat(), thing.size, thing.color)
        is LabelAt -> canvas.drawText(thing.text, thing.x, thing.y, thing.type.paint)
        is CopyAt -> {
            val letters = thing.letters
            val label = if (around.isCopied(block, thing.within)) letters.copied else letters.copy
            val x = thing.right - label.width
            canvas.drawText(label.text, x.toFloat(), (thing.top + label.type.baseline).toFloat(), label.type.paint)
            val size = letters.dp(15f) * letters.scale
            val sign = if (label === letters.copied) letters.tick else letters.sheets
            sign(canvas, sign, x - letters.dp(5f) - size, thing.top + (label.type.line - size) / 2, size, letters.soft)
        }
        is PictureAt -> {
            canvas.translate(thing.left.toFloat(), thing.top.toFloat())
            thing.painter.draw(canvas, thing.width.toFloat())
        }
        is LinesAt -> {
            canvas.translate(thing.x.toFloat(), thing.top.toFloat())
            thing.lines.draw(canvas, Colors.None, around)
        }
        is TextAt -> error("texts have a list of their own")
    }

    private fun sign(canvas: Canvas, sign: Path, x: Float, y: Float, size: Float, color: Int) {
        Pens.sign.color = color
        canvas.withTranslation(x, y) {
            scale(size / 24, size / 24)
            drawPath(sign, Pens.sign)
        }
    }

    /**
     * What lies at a place. Something to touch counts within a reach of 48 around its middle, and of two the nearer one: a word is lower than a finger is
     * wide.
     *
     * @param isExact counts only what is really below the finger, for a long press, which marks words everywhere else.
     */
    fun at(x: Float, y: Float, block: Long, around: Around = Around.Nothing, isExact: Boolean = false): Found? {
        var best: Found? = null
        var least = Float.MAX_VALUE
        for (place in places) {
            if (place.what is Found.Link && !around.opens.opens(place.what.target)) continue
            var left = place.left
            var right = place.right
            if (place.box != NO_BOX) {
                val box = boxes[place.box]
                val by = moved(place.box, block, around)
                // What has been moved out of sight isn't there.
                left = maxOf(left - by, box.left.toFloat())
                right = minOf(right - by, box.right.toFloat())
                if (left >= right) continue
            }
            val beside = maxOf(left - x, x - right, 0f)
            val apart = maxOf(place.top - y, y - place.bottom, 0f)
            val farthestBeside = if (isExact) 0f else maxOf(0f, (reach - (right - left)) / 2)
            val farthestApart = if (isExact) 0f else maxOf(0f, (reach - (place.bottom - place.top)) / 2)
            if (beside > farthestBeside || apart > farthestApart) continue
            val far = beside * beside + apart * apart
            if (far < least) {
                least = far
                best = place.what
            }
        }
        return best ?: letterAt(x, y, block, around)
    }

    /** The nearest place between two letters. Null when the block has no words. */
    internal fun letterAt(x: Float, y: Float, block: Long, around: Around): Found.Words? {
        val text = texts.minByOrNull { text ->
            val left = text.x - moved(text.box, block, around)
            // A line above or below is a worse guess than a place beside the line.
            maxOf(text.top - y, y - text.bottom, 0f) * FAR_IN_HEIGHT + maxOf(left - x, x - left - text.lines.layout.width, 0f)
        } ?: return null
        val lines = text.lines
        val line = lines.lineAt((y - text.top).roundToInt())
        val letter = lines.letters.getOffsetForHorizontal(line, x - text.x + moved(text.box, block, around)).coerceIn(lines.start(line), lines.end(line))
        return Found.Words(text.nth, text.from + letter)
    }

    /**
     * Where the gap before this letter is.
     *
     * @param isEnd the gap ends some marked words. Then it stands behind the last one of them, and not before the first of the next line.
     */
    internal fun caret(nth: Int, letter: Int, isEnd: Boolean, block: Long, around: Around): Caret? {
        val its = texts.filter { it.nth == nth }
        val text = (if (isEnd) its.firstOrNull { letter > it.from && letter <= it.until } else its.lastOrNull { letter >= it.from && letter < it.until })
            ?: its.minByOrNull { maxOf(it.from - letter, letter - it.until) } ?: return null
        val lines = text.lines
        val at = (letter - text.from).coerceIn(0, lines.length)
        val line = lines.lineOf(if (isEnd) maxOf(0, at - 1) else at)
        val x = text.x - moved(text.box, block, around) + when {
            isEnd && at >= lines.end(line) -> if (lines.layout.getParagraphDirection(line) > 0) lines.right(line) else lines.left(line)
            else -> lines.x(line, at)
        }
        val isSeen = text.box == NO_BOX || x >= boxes[text.box].left && x <= boxes[text.box].right
        return Caret(x, text.top + lines.top(line), text.top + lines.bottom(line), isSeen, lines.layout.isRtlCharAt(if (isEnd) maxOf(0, at - 1) else at))
    }

    /** What TalkBack says of the block between these two heights. */
    fun reads(from: Int = 0, to: Int = height): String = says.filter { it.top in from until to }.joinToString("\n") { it.words() }

    val isHeading: Boolean get() = says.firstOrNull()?.isHeading == true

    /** What can be done with something between these two heights, each once. */
    fun touches(from: Int = 0, to: Int = height): List<Found> = places.filter { it.top >= from && it.top < to }.map { it.what }.distinct()

    private companion object {
        const val FAR_IN_HEIGHT = 1_000f
    }
}

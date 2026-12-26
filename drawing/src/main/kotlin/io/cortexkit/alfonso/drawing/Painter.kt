package io.cortexkit.alfonso.drawing

import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Path
import android.graphics.Typeface
import android.text.Layout
import android.text.StaticLayout
import android.text.TextPaint
import androidx.core.graphics.withTranslation
import io.cortexkit.alfonso.design.Face
import kotlin.math.ceil
import kotlin.math.floor
import kotlin.math.roundToInt

/** The weight of the letters on a photo. */
internal const val LETTERS = 600

/**
 * Draws marks, on the screen as well as into the file, so that the two can't differ. How large the paper is there says the [View].
 *
 * One belongs to one thread, because it keeps its brush and the texts that it has laid out.
 */
internal class Painter : Letters {
    private val line = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeCap = Paint.Cap.ROUND
        strokeJoin = Paint.Join.ROUND
    }

    // Without soft edges, see [cover].
    private val cover = Paint().apply { isAntiAlias = false }
    private val path = Path()
    private val texts = object : LinkedHashMap<Triple<String, Width, Int>, StaticLayout>(16, 0.75f, true) {
        override fun removeEldestEntry(eldest: Map.Entry<Triple<String, Width, Int>, StaticLayout>) = size > MOST_TEXTS
    }

    fun draw(canvas: Canvas, mark: Mark, view: View) = when (mark) {
        is Mark.Line -> LinePath().let { path ->
            path.follows(mark.points.size, mark.points::x, mark.points::y, view)
            line(canvas, path, mark.ink, mark.lineWidth, mark.isMarker, view)
        }
        is Mark.Arrow -> {
            path.rewind()
            path.moveTo(view.x(mark.from.x.toFloat()), view.y(mark.from.y.toFloat()))
            path.lineTo(view.x(mark.to.x.toFloat()), view.y(mark.to.y.toFloat()))
            val (one, other) = mark.head
            path.moveTo(view.x(one.x.toFloat()), view.y(one.y.toFloat()))
            path.lineTo(view.x(mark.to.x.toFloat()), view.y(mark.to.y.toFloat()))
            path.lineTo(view.x(other.x.toFloat()), view.y(other.y.toFloat()))
            canvas.drawPath(path, brush(mark.ink, mark.width.line, view))
        }
        is Mark.Box -> {
            val area = Area.of(mark.from, mark.to)
            if (mark.isCover) cover(canvas, area, mark.ink, view)
            else canvas.drawRect(view.x(area.left), view.y(area.top), view.x(area.right), view.y(area.bottom), brush(mark.ink, mark.width.line, view))
        }
        is Mark.Writing -> {
            val text = laidOut(mark)
            text.paint.color = mark.ink.color
            canvas.withTranslation(view.x(mark.at.x.toFloat()), view.y(mark.at.y.toFloat())) {
                val scale = mark.width.letters * view.scale / LAID_OUT
                scale(scale, scale)
                text.draw(this)
            }
        }
    }

    /** A line that is there already or is just being drawn. As one path, so that the marker doesn't get darker where it crosses itself. */
    fun line(canvas: Canvas, path: LinePath, ink: Ink, width: Float, isMarker: Boolean, view: View) {
        val brush = brush(ink, width, view)
        if (isMarker) brush.alpha = SEES_THROUGH
        canvas.drawPath(path.whole(), brush)
    }

    private fun brush(ink: Ink, width: Float, view: View) = line.apply {
        color = ink.color
        strokeWidth = width * view.scale
    }

    /**
     * Whole pixels, and each of them gets exactly the color. A soft edge would mix it with what lies below, and leave there a last trace of
     * something that nobody should read.
     */
    private fun cover(canvas: Canvas, area: Area, ink: Ink, view: View) {
        cover.color = ink.color
        canvas.drawRect(floor(view.x(area.left)), floor(view.y(area.top)), ceil(view.x(area.right)), ceil(view.y(area.bottom)), cover)
    }

    override fun sizeOf(writing: Mark.Writing): Pair<Float, Float> {
        val text = laidOut(writing)
        val scale = writing.width.letters / LAID_OUT
        return (0 until text.lineCount).maxOf(text::getLineWidth) * scale to text.height * scale
    }

    /**
     * Every text is laid out once in one size, and drawn larger or smaller. So its lines break at the same words on every photo, on the screen
     * and in the file.
     */
    private fun laidOut(writing: Mark.Writing) = texts.getOrPut(Triple(writing.text, writing.width, writing.room)) {
        val paint = TextPaint(Paint.ANTI_ALIAS_FLAG or Paint.SUBPIXEL_TEXT_FLAG or Paint.LINEAR_TEXT_FLAG).apply {
            typeface = Typeface.create(Typeface.DEFAULT, Face.PHONE.weightFor(LETTERS), false)
            textSize = LAID_OUT
            hinting = Paint.HINTING_OFF
        }
        val most = (writing.room / writing.width.letters * LAID_OUT).roundToInt().coerceAtLeast(1)
        // As wide as its longest line, so that a text from the right to the left also stands where the finger was.
        val width = minOf(most, ceil(Layout.getDesiredWidth(writing.text, paint)).toInt().coerceAtLeast(1))
        StaticLayout.Builder.obtain(writing.text, 0, writing.text.length, paint, width).setIncludePad(false).build()
    }

    private companion object {
        const val LAID_OUT = 100f
        const val MOST_TEXTS = 50

        /** 40 %. */
        const val SEES_THROUGH = 102
    }
}

/** The way of one line in pixels. It gets longer with each point, and the work for that is the same however long it is already. */
internal class LinePath : Way {
    private val settled = Path()
    private val whole = Path()
    private var count = 0
    private var endX = 0f
    private var endY = 0f

    /** Goes on to the last one of these points. The [view] has to stay the same as long as the line grows. */
    fun follows(size: Int, x: (Int) -> Int, y: (Int) -> Int, view: View) {
        if (size == count) return
        follows(count, size, { view.x(x(it).toFloat()) }, { view.y(y(it).toFloat()) })
        count = size
        endX = view.x(x(size - 1).toFloat())
        endY = view.y(y(size - 1).toFloat())
    }

    /** With its end, which isn't settled yet: the next point can still bend it. A line of one point is a dot. */
    fun whole(): Path {
        whole.set(settled)
        whole.lineTo(endX, endY)
        return whole
    }

    override fun begins(x: Float, y: Float) = settled.moveTo(x, y)
    override fun straight(x: Float, y: Float) = settled.lineTo(x, y)
    override fun bends(overX: Float, overY: Float, x: Float, y: Float) = settled.quadTo(overX, overY, x, y)
}

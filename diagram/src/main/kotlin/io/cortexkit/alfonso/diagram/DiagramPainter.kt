package io.cortexkit.alfonso.diagram

import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Path

/**
 * Draws a [Diagram] at any size. It paints no background.
 *
 * Making one goes through all shapes, so nobody does it on the main thread. Drawing then makes nothing new. Only one thread
 * may draw with it at a time.
 */
class DiagramPainter(private val diagram: Diagram) {
    private val steps: List<Step>

    init {
        val letters = HashMap<Pair<Face, Int>, Paint>()
        steps = diagram.items.flatMap { item ->
            when (item) {
                is Item.Shape -> listOf(shape(item))
                is Item.Line -> item.pieces.map { piece ->
                    val paint = letters.getOrPut(piece.face to item.color) { paintOf(piece.face).apply { color = item.color } }
                    Letters(piece.text, item.x + piece.x * item.scale, item.y, item.scale, paint)
                }
            }
        }
    }

    /**
     * Draws it from the upper left corner of [canvas] on, so many pixels wide. Its height follows from that.
     */
    fun draw(canvas: Canvas, width: Float) {
        val before = canvas.save()
        val scale = width / diagram.width
        canvas.scale(scale, scale)
        canvas.clipRect(0f, 0f, diagram.width, diagram.height)
        for (step in steps) step.draw(canvas)
        canvas.restoreToCount(before)
    }

    private fun interface Step {
        fun draw(canvas: Canvas)
    }

    private fun shape(shape: Item.Shape): Step {
        val path = Path()
        for (contour in shape.contours) {
            val points = contour.points
            path.moveTo(points[0], points[1])
            for (at in 2 until points.size step 2) path.lineTo(points[at], points[at + 1])
            if (contour.isClosed) path.close()
        }
        val fill = shape.fill.takeIf { it != 0 }?.let { fill ->
            Paint(Paint.ANTI_ALIAS_FLAG).apply { color = fill }
        }
        val line = shape.color.takeIf { it != 0 && shape.width > 0 }?.let { line ->
            Paint(Paint.ANTI_ALIAS_FLAG).apply {
                color = line
                style = Paint.Style.STROKE
                strokeWidth = shape.width
                strokeCap = when (shape.ends) {
                    Ends.PLAIN -> Paint.Cap.BUTT
                    Ends.ROUND -> Paint.Cap.ROUND
                    Ends.SQUARE -> Paint.Cap.SQUARE
                }
                strokeJoin = when (shape.corners) {
                    Ends.PLAIN -> Paint.Join.MITER
                    Ends.ROUND -> Paint.Join.ROUND
                    Ends.SQUARE -> Paint.Join.BEVEL
                }
                strokeMiter = SHARPEST_CORNER
            }
        }
        return Step { canvas ->
            fill?.let { canvas.drawPath(path, it) }
            line?.let { canvas.drawPath(path, it) }
        }
    }

    private class Letters(val text: String, val x: Float, val y: Float, val scale: Float, val paint: Paint) : Step {
        override fun draw(canvas: Canvas) {
            val before = canvas.save()
            canvas.translate(x, y)
            canvas.scale(scale, scale)
            canvas.drawText(text, 0f, 0f, paint)
            canvas.restoreToCount(before)
        }
    }

    private companion object {
        /** A corner that is longer than so many widths of its line is cut off. Drawings of the web have this number. */
        const val SHARPEST_CORNER = 4f
    }
}

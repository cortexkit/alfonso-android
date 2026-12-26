package io.cortexkit.alfonso.flows

import android.graphics.Canvas
import android.graphics.DashPathEffect
import android.graphics.Paint
import android.graphics.Path
import android.graphics.Rect
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.toArgb
import androidx.core.graphics.withTranslation
import io.cortexkit.alfonso.bridge.run.Rect as Place
import io.cortexkit.alfonso.bridge.run.State
import io.cortexkit.alfonso.ui.CardBack
import io.cortexkit.alfonso.ui.Colors
import io.cortexkit.alfonso.ui.forWords

/**
 * Draws the steps of a run, their lines and their grounds. It knows no view and no page: it gets a canvas on which the picture's left upper
 * corner is 0, 0 and 1 dp of the picture is one of the screen.
 *
 * @param own the color of the Fonso that has started the run. Without one that is known, it's the color of what is at work anywhere.
 */
internal class RunInk(private val colors: Colors, own: Color?, private val back: CardBack, private val density: Float) {
    private val tint = own ?: colors.moss
    private val ownWords = colors.forWords(tint).toArgb()
    private val fill = Paint(Paint.ANTI_ALIAS_FLAG)
    private val line = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.STROKE }
    private val dashes = DashPathEffect(floatArrayOf(4 * density, 4 * density), 0f)
    private val smallDashes = DashPathEffect(floatArrayOf(2f, 2f), 0f)
    private val area = Rect()
    private val ground = lerp(colors.paper, colors.chosen, 0.75f).toArgb()
    private val way = lerp(colors.paper, colors.faint, 0.55f).toArgb()
    private val tick = Path().apply {
        moveTo(4.2f, 7.2f)
        lineTo(6.2f, 9.2f)
        lineTo(9.9f, 5.2f)
    }

    /**
     * @param sees the part that is drawn, in dp of the picture.
     * @param isFar so small that nobody could read a word. Then each card is its color and its sign.
     * @param aside how far each card is still away from its place, while a new picture takes the place of another one.
     */
    fun draw(canvas: Canvas, run: LaidRun, sees: androidx.compose.ui.geometry.Rect, isFar: Boolean, aside: (Int) -> Offset, isMoving: Boolean) {
        Counts.now?.let { it.pictures++ }
        val picture = run.picture
        picture.grounds.forEachIndexed { at, one -> if (one.place.meets(sees)) ground(canvas, one.place, run.grounds[at], run.letters, isFar) }
        picture.lines.forEachIndexed { at, one ->
            val from = one.points.first()
            val to = one.points.last()
            // Between two frames of a new picture the ends hang on cards that are still on their way.
            val isSeen = isMoving || maxOf(from.x, to.x) >= sees.left && minOf(from.x, to.x) <= sees.right && maxOf(from.y, to.y) >= sees.top && minOf(from.y, to.y) <= sees.bottom
            if (!isSeen) return@forEachIndexed
            line.color = way
            line.strokeWidth = 1.5f * density
            line.pathEffect = if (one.isDashed) dashes else null
            val path = if (!isMoving) run.lines[at] else run.letters.path { point ->
                val its = aside((if (point < 2) one.from else one.to).toInt())
                one.points[point].x + its.x to one.points[point].y + its.y
            }
            canvas.drawPath(path, line)
        }
        line.pathEffect = null
        run.cards.forEachIndexed { at, one ->
            val its = if (isMoving) aside(at) else Offset.Zero
            if (one.card.place.meets(sees, its)) card(canvas, one, run.letters, isFar, its)
        }
    }

    private fun Place.meets(sees: androidx.compose.ui.geometry.Rect, aside: Offset = Offset.Zero) =
        left + aside.x <= sees.right && left + width + aside.x >= sees.left && top + aside.y <= sees.bottom && top + height + aside.y >= sees.top

    private fun ground(canvas: Canvas, place: Place, name: String, letters: RunLetters, isFar: Boolean) {
        fill.color = ground
        val corner = 18 * density
        canvas.drawRoundRect(place.left * density, place.top * density, (place.left + place.width) * density, (place.top + place.height) * density, corner, corner, fill)
        if (isFar) return
        val type = letters.status
        type.paint.color = colors.soft.toArgb()
        canvas.drawText(name, (place.left + LaidRun.INSIDE) * density, place.top * density + 5 * density * letters.scale + type.baseline, type.paint)
    }

    private fun card(canvas: Canvas, one: LaidCard, letters: RunLetters, isFar: Boolean, aside: Offset) {
        Counts.now?.let { it.cards++ }
        val place = one.card.place
        val state = one.card.state
        val left = (place.left + aside.x) * density
        val top = (place.top + aside.y) * density
        val right = left + place.width * density
        val bottom = top + place.height * density
        if (state.isPale) canvas.saveLayerAlpha(left - density, top - density, right + density, bottom + density, PALE)
        area.set(left.toInt(), top.toInt(), right.toInt(), bottom.toInt())
        if (isFar) {
            fill.color = colors.card.toArgb()
            canvas.drawRoundRect(left, top, right, bottom, CORNER * density, CORNER * density, fill)
        } else back.draw(canvas, area)
        edgeOf(state)?.let { (color, width) ->
            line.color = color
            line.strokeWidth = width * density
            val half = line.strokeWidth / 2
            canvas.drawRoundRect(left + half, top + half, right - half, bottom - half, CORNER * density - half, CORNER * density - half, line)
        }
        if (isFar) sign(canvas, state, (left + right) / 2, (top + bottom) / 2, place.height * density * 0.5f / LaidRun.SIGN)
        else words(canvas, one, letters, left, top, bottom)
        if (state.isPale) canvas.restore()
    }

    private fun words(canvas: Canvas, one: LaidCard, letters: RunLetters, left: Float, top: Float, bottom: Float) {
        val x = left + LaidRun.INSIDE * density
        var y = top + LaidRun.ABOVE * density
        letters.name.paint.color = colors.ink.toArgb()
        val two = one.name
        if (two == null) {
            canvas.drawText(one.oneLine, x, y + letters.name.baseline, letters.name.paint)
            y += letters.name.line
        } else {
            canvas.withTranslation(x, y) { two.draw(this) }
            y += letters.name.line * two.lineCount
        }
        if (one.model != null) {
            letters.model.paint.color = colors.soft.toArgb()
            canvas.drawText(one.model, x, y + letters.model.baseline, letters.model.paint)
        }
        // It stands at the lower edge, so that it's at one height on all cards of a row.
        val last = bottom - LaidRun.ABOVE * density - letters.status.line
        val size = LaidRun.SIGN * density * letters.scale
        sign(canvas, one.card.state, x + size / 2, last + letters.status.line / 2, density * letters.scale)
        letters.status.paint.color = wordsOf(one.card.state)
        canvas.drawText(one.status, x + size + 6 * density, last + letters.status.baseline, letters.status.paint)
    }

    private fun edgeOf(state: State): Pair<Int, Float>? = when (state) {
        State.Running -> tint.toArgb() to 1.75f
        State.WaitsForAnswer -> colors.amber.toArgb() to 1.75f
        State.Failed -> colors.brick.toArgb() to 1f
        else -> null
    }

    private fun wordsOf(state: State): Int = when (state) {
        State.Running -> ownWords
        State.WaitsForAnswer -> colors.amber.toArgb()
        State.Failed -> colors.brick.toArgb()
        State.NotStarted, State.Unknown -> colors.faint.toArgb()
        State.Done, State.Waiting, State.Paused, State.WaitsForReview, State.Cancelled, State.Skipped -> colors.soft.toArgb()
    }

    /** The sign of a state in a square of 14, around this point. The words beside it say the same. */
    private fun sign(canvas: Canvas, state: State, x: Float, y: Float, scale: Float) {
        canvas.withTranslation(x - 7 * scale, y - 7 * scale) {
            scale(scale, scale)
            when (state) {
                State.Done -> {
                    disc(canvas, tint, 6f)
                    canvas.drawPath(tick, stroke(colors.onBadge, 1.5f))
                }
                State.Running -> {
                    ring(canvas, tint, 1.5f)
                    disc(canvas, tint, 2.8f)
                }
                State.WaitsForAnswer -> disc(canvas, colors.amber, 5.5f)
                State.Waiting -> disc(canvas, colors.soft, 4f)
                State.WaitsForReview -> disc(canvas, lerp(colors.card, colors.faint, 0.55f), 5.5f)
                State.Paused -> {
                    val bars = stroke(colors.soft, 2.2f)
                    canvas.drawLine(4.8f, 3.2f, 4.8f, 10.8f, bars)
                    canvas.drawLine(9.2f, 3.2f, 9.2f, 10.8f, bars)
                }
                State.NotStarted -> ring(canvas, colors.faint, 1.3f)
                State.Unknown -> {
                    line.pathEffect = smallDashes
                    ring(canvas, colors.faint, 1.3f)
                    line.pathEffect = null
                }
                State.Failed -> {
                    disc(canvas, colors.brick, 6f)
                    val cross = stroke(colors.onBadge, 1.5f)
                    canvas.drawLine(4.7f, 4.7f, 9.3f, 9.3f, cross)
                    canvas.drawLine(9.3f, 4.7f, 4.7f, 9.3f, cross)
                }
                State.Cancelled, State.Skipped -> {
                    ring(canvas, colors.faint, 1.3f)
                    canvas.drawLine(4.5f, 7f, 9.5f, 7f, stroke(colors.faint, 1.3f))
                }
            }
        }
    }

    private fun disc(canvas: Canvas, color: Color, radius: Float) {
        fill.color = color.toArgb()
        canvas.drawCircle(7f, 7f, radius, fill)
    }

    private fun ring(canvas: Canvas, color: Color, width: Float) = canvas.drawCircle(7f, 7f, 5.5f, stroke(color, width))

    private fun stroke(color: Color, width: Float) = line.apply {
        this.color = color.toArgb()
        strokeWidth = width
    }

    companion object {
        const val CORNER = 14f

        /** Out of 255. */
        private const val PALE = 153
    }
}

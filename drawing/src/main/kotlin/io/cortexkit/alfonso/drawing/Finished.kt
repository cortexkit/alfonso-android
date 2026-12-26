package io.cortexkit.alfonso.drawing

import android.graphics.Bitmap
import android.graphics.BlendMode
import android.graphics.Canvas
import android.graphics.Color
import androidx.core.graphics.createBitmap
import androidx.core.graphics.withClip
import kotlin.math.ceil
import kotlin.math.floor

/**
 * The finished marks as one picture, so that a hundred lines cost no more than one when the next line is drawn.
 *
 * @param view how the paper lies on the page, and [room] which part of the page the picture is for.
 */
internal class Finished(val view: View, val room: Room, private val painter: Painter) {
    val bitmap: Bitmap = createBitmap(maxOf(1, room.width), maxOf(1, room.height))
    private val canvas = Canvas(bitmap)
    private val here = View(view.scale, view.x - room.left, view.y - room.top)

    /** How often a mark was drawn. For the tests: a new line must not draw the old ones again. */
    var drawn = 0
        private set

    fun add(mark: Mark) {
        painter.draw(canvas, mark, here)
        drawn++
    }

    /**
     * Draws a part anew, and leaves the rest as it is.
     *
     * @param marks everything that belongs on the picture, the lowest first.
     */
    fun again(marks: List<Mark>, area: Area) {
        // A letter can reach a little beyond the room that it takes.
        val whole = area.larger(BEYOND)
        val left = floor(here.x(whole.left)) - 1
        val top = floor(here.y(whole.top)) - 1
        val right = ceil(here.x(whole.right)) + 1
        val bottom = ceil(here.y(whole.bottom)) + 1
        if (right <= 0 || bottom <= 0 || left >= bitmap.width || top >= bitmap.height) return
        canvas.withClip(left, top, right, bottom) {
            drawColor(Color.TRANSPARENT, BlendMode.CLEAR)
            val nearly = whole.larger(BEYOND + 2 / here.scale)
            for (mark in marks) if (mark.area(painter).touches(nearly)) add(mark)
        }
    }

    private companion object {
        const val BEYOND = ONE / 100f
    }
}

/** The part of the page that the paper covers, in whole pixels. */
internal fun View.roomOf(paper: Paper, width: Int, height: Int): Room {
    val left = maxOf(0, floor(x).toInt())
    val top = maxOf(0, floor(y).toInt())
    return Room(left, top, maxOf(left, minOf(width, ceil(x(paper.wide.toFloat())).toInt())), maxOf(top, minOf(height, ceil(y(paper.high.toFloat())).toInt())))
}

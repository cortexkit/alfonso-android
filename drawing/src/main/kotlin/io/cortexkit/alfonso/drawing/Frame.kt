package io.cortexkit.alfonso.drawing

import androidx.compose.runtime.Immutable

/**
 * How the paper lies on the screen.
 *
 * @property scale so many pixels of the screen for one unit of a [Spot].
 * @property x where the paper's upper left corner is, in pixels.
 */
@Immutable
internal data class View(val scale: Float, val x: Float, val y: Float) {
    fun spot(atX: Float, atY: Float) = Spot(Math.round((atX - x) / scale), Math.round((atY - y) / scale))
    fun x(of: Float) = of * scale + x
    fun y(of: Float) = of * scale + y
}

/** A rectangle on the screen, in pixels. */
@Immutable
internal data class Room(val left: Int, val top: Int, val right: Int, val bottom: Int) {
    val width get() = right - left
    val height get() = bottom - top
}

/**
 * Where a paper can lie: as large as possible between the bars at first, up to [LARGEST] times that, and never away from the screen.
 */
@Immutable
internal data class Frame(val paper: Paper, val room: Room) {
    /** The whole paper. */
    val fit: View = run {
        val scale = minOf(room.width / paper.wide.toFloat(), room.height / paper.high.toFloat()).coerceAtLeast(0.000_001f)
        // On whole pixels, so that a photo in its own size stays sharp.
        View(scale, room.left + Math.round((room.width - paper.wide * scale) / 2).toFloat(), room.top + Math.round((room.height - paper.high * scale) / 2).toFloat())
    }

    /** Moved and made larger around a place on the screen, as far as that's possible. */
    fun moved(from: View, byX: Float, byY: Float, larger: Float, aroundX: Float, aroundY: Float): View {
        val scale = (from.scale * larger).coerceIn(fit.scale, fit.scale * LARGEST)
        if (scale == fit.scale) return fit
        val really = scale / from.scale
        // What was below the fingers before they moved is below them afterwards.
        val x = aroundX - (aroundX - byX - from.x) * really
        val y = aroundY - (aroundY - byY - from.y) * really
        return View(scale, within(x, paper.wide * scale, room.left, room.right), within(y, paper.high * scale, room.top, room.bottom))
    }

    /** The same part of the paper in another room, when the phone was turned. */
    fun like(before: Frame, view: View): View {
        val larger = view.scale / before.fit.scale
        if (larger <= 1f) return fit
        val x = (before.room.left + before.room.width / 2f - view.x) / view.scale
        val y = (before.room.top + before.room.height / 2f - view.y) / view.scale
        val scale = fit.scale * larger
        val centered = View(scale, room.left + room.width / 2f - x * scale, room.top + room.height / 2f - y * scale)
        return moved(centered, 0f, 0f, 1f, 0f, 0f)
    }

    /** A side that is longer than the room fills it. A shorter one stands in its middle. */
    private fun within(at: Float, length: Float, from: Int, to: Int): Float {
        if (length <= to - from) return from + (to - from - length) / 2
        return at.coerceIn(to - length, from.toFloat())
    }

    companion object {
        const val LARGEST = 8f
    }
}

package io.cortexkit.alfonso.drawing

import androidx.compose.runtime.Immutable
import kotlin.math.atan2
import kotlin.math.cos
import kotlin.math.hypot
import kotlin.math.sin

// What can be drawn, without anything of Android.

/**
 * The shorter side of every photo, in the unit of all places and widths. So a drawing knows nothing of pixels and looks the same on a small
 * photo and on one of 12 megapixels. Whole numbers, because a drawing that was saved and read again has to be exactly the same one.
 */
internal const val ONE = 32_768

/** What is drawn on: a photo or an empty sheet, in pixels. */
@Immutable
internal data class Paper(val width: Int, val height: Int) {
    val shorter get() = minOf(width, height)

    /** Its width and height in the unit of a [Spot]. */
    val wide get() = (width.toLong() * ONE / shorter).toInt()
    val high get() = (height.toLong() * ONE / shorter).toInt()
    val area get() = Area(0f, 0f, wide.toFloat(), high.toFloat())
}

/** A place on the paper, from its upper left corner. [ONE] is as far as the paper's shorter side is long. */
@Immutable
internal data class Spot(val x: Int, val y: Int) {
    fun to(other: Spot) = hypot((other.x - x).toFloat(), (other.y - y).toFloat())
}

/** A part of the paper, in the same unit. */
@Immutable
internal data class Area(val left: Float, val top: Float, val right: Float, val bottom: Float) {
    fun larger(by: Float) = Area(left - by, top - by, right + by, bottom + by)
    fun touches(other: Area) = left < other.right && other.left < right && top < other.bottom && other.top < bottom
    fun with(other: Area) = Area(minOf(left, other.left), minOf(top, other.top), maxOf(right, other.right), maxOf(bottom, other.bottom))
    operator fun contains(spot: Spot) = spot.x >= left && spot.x <= right && spot.y >= top && spot.y <= bottom

    companion object {
        fun of(one: Spot, other: Spot) =
            Area(minOf(one.x, other.x).toFloat(), minOf(one.y, other.y).toFloat(), maxOf(one.x, other.x).toFloat(), maxOf(one.y, other.y).toFloat())
    }
}

/** The six colors. They are the same in the light and the dark look, because they belong to the photo and not to the app. */
internal enum class Ink(val color: Int) {
    Black(0xff1c1b19.toInt()),
    White(0xffffffff.toInt()),
    Red(0xffb3402a.toInt()),
    Amber(0xffe08a1e.toInt()),
    Green(0xff6f8a50.toInt()),
    Blue(0xff2f6fb0.toInt()),
}

/** How wide a line is, and how large letters are, as a part of the paper's shorter side. */
internal enum class Width(line: Int, letters: Int) {
    Thin(150, 27),
    Medium(78, 18),
    Thick(40, 12),
    ;

    val line = ONE / line.toFloat()
    val letters = ONE / letters.toFloat()
}

/** The points of a line, x and y one after the other. */
@Immutable
internal class Points(private val numbers: IntArray) {
    val size get() = numbers.size / 2
    fun x(at: Int) = numbers[2 * at]
    fun y(at: Int) = numbers[2 * at + 1]
    override fun equals(other: Any?) = other is Points && numbers.contentEquals(other.numbers)
    override fun hashCode() = numbers.contentHashCode()
}

/** One thing that was drawn. */
@Immutable
internal sealed interface Mark {
    val ink: Ink
    val width: Width

    /** Drawn by hand. The marker is four times as wide as the pen and lets the photo through. */
    data class Line(override val ink: Ink, override val width: Width, val isMarker: Boolean, val points: Points) : Mark

    data class Arrow(override val ink: Ink, override val width: Width, val from: Spot, val to: Spot) : Mark {
        /**
         * The two ends of its head. They grow with the width of the line, and on a short arrow they are at most half as long as the arrow, so
         * that it's still one.
         */
        val head: Pair<Spot, Spot> get() {
            val long = minOf(HEAD * width.line, from.to(to) / 2)
            val back = atan2((from.y - to.y).toDouble(), (from.x - to.x).toDouble())
            fun end(turned: Double) = Spot((to.x + long * cos(back + turned)).toInt(), (to.y + long * sin(back + turned)).toInt())
            return end(-HALF_ANGLE) to end(HALF_ANGLE)
        }

        private companion object {
            const val HEAD = 4.8f
            const val HALF_ANGLE = 0.61
        }
    }

    /** With an outline, or as a cover: then nothing of what lies below it is left. */
    data class Box(override val ink: Ink, override val width: Width, val from: Spot, val to: Spot, val isCover: Boolean) : Mark

    /**
     * Words on the photo.
     *
     * @property at the upper left corner.
     * @property room the longest that a line of it can be. It stays the same when the words are moved, so their lines don't break anew.
     */
    data class Writing(override val ink: Ink, override val width: Width, val at: Spot, val room: Int, val text: String) : Mark
}

internal val Mark.Line.lineWidth get() = lineWidthOf(width, isMarker)

internal fun lineWidthOf(width: Width, isMarker: Boolean) = if (isMarker) 4 * width.line else width.line

/** Says how much room a text takes. Only Android knows that, because it has the letters. */
internal fun interface Letters {
    /** Width and height, in the unit of a [Spot]. */
    fun sizeOf(writing: Mark.Writing): Pair<Float, Float>
}

/** Everything that a mark covers or colors, with half of its line's width around it. */
internal fun Mark.area(letters: Letters): Area = when (this) {
    is Mark.Line -> points.area().larger(lineWidth / 2)
    is Mark.Arrow -> head.let { (one, other) -> Area.of(from, to).with(Area.of(one, other)) }.larger(width.line / 2)
    is Mark.Box -> Area.of(from, to).let { if (isCover) it else it.larger(width.line / 2) }
    is Mark.Writing -> letters.sizeOf(this).let { (wide, high) -> Area(at.x.toFloat(), at.y.toFloat(), at.x + wide, at.y + high) }
}

private fun Points.area(): Area {
    var area = Area(x(0).toFloat(), y(0).toFloat(), x(0).toFloat(), y(0).toFloat())
    for (at in 1 until size) area = area.with(Area(x(at).toFloat(), y(at).toFloat(), x(at).toFloat(), y(at).toFloat()))
    return area
}

/** The points of a line that is still being drawn. */
internal class GrowingPoints {
    private var numbers = IntArray(256)
    var size = 0
        private set

    /** What they cover, without the line's width. */
    var area: Area? = null
        private set

    fun x(at: Int) = numbers[2 * at]
    fun y(at: Int) = numbers[2 * at + 1]

    /** False when it's the place where the line already ends. */
    fun add(spot: Spot): Boolean {
        if (size > 0 && x(size - 1) == spot.x && y(size - 1) == spot.y) return false
        if (2 * size == numbers.size) numbers = numbers.copyOf(2 * numbers.size)
        numbers[2 * size] = spot.x
        numbers[2 * size + 1] = spot.y
        size++
        val here = Area.of(spot, spot)
        area = area?.with(here) ?: here
        return true
    }

    fun finished() = Points(numbers.copyOf(2 * size))
}

/** Where a pencil goes. */
internal interface Way {
    fun begins(x: Float, y: Float)
    fun straight(x: Float, y: Float)
    fun bends(overX: Float, overY: Float, x: Float, y: Float)
}

/**
 * Makes a smooth line of the points that a finger has touched: it goes from the middle between two points to the middle between the next two,
 * and the point between them bends it. So it has no corners, and never leaves the points by more than half of the way between them.
 *
 * It can go on where it has stopped, so that a long line needs no more work for its next point than a short one.
 *
 * @param from so many points it has already gone through.
 * @param x gives the place of a point where it's drawn.
 */
internal inline fun Way.follows(from: Int, size: Int, x: (Int) -> Float, y: (Int) -> Float) {
    for (at in from until size) when (at) {
        0 -> begins(x(0), y(0))
        1 -> straight((x(0) + x(1)) / 2, (y(0) + y(1)) / 2)
        else -> bends(x(at - 1), y(at - 1), (x(at - 1) + x(at)) / 2, (y(at - 1) + y(at)) / 2)
    }
}

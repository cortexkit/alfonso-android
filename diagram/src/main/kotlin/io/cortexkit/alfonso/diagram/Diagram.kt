package io.cortexkit.alfonso.diagram

/**
 * A finished diagram: what to draw, one after the other. [DiagramPainter] draws it. Its places count from the upper left
 * corner, and one unit is a dp when it's shown at its own size.
 */
class Diagram internal constructor(
    val width: Float,
    val height: Float,
    internal val items: List<Item>,
) {
    /** What stands in it, in the order of the source, for a person who hears it. A label of several lines is one text. */
    val words: List<String> = buildList {
        for (item in items) {
            if (item !is Item.Line) continue
            val text = item.pieces.joinToString("") { it.text }
            if (item.goesOn && isNotEmpty()) add("${removeAt(lastIndex)} $text") else add(text)
        }
    }
}

/** One thing in a [Diagram]. Colors are as Android writes them, and 0 is none. */
internal sealed interface Item {
    /** Lines, filled or drawn or both. */
    class Shape(
        val fill: Int,
        val color: Int,
        /** 0 if no line is drawn. */
        val width: Float,
        val ends: Ends,
        val corners: Ends,
        val contours: List<Contour>,
    ) : Item

    /** A line of text. It's measured in the size of its pieces and then drawn smaller by [scale]. */
    class Line(
        val x: Float,
        /** The line that the letters stand on. */
        val y: Float,
        val scale: Float,
        val color: Int,
        /** It belongs to the same label as the line before it. */
        val goesOn: Boolean,
        val pieces: List<Piece>,
    ) : Item
}

/** @property points x and y in turn. */
internal class Contour(val points: FloatArray, val isClosed: Boolean)

/** How a line ends, or how two parts of it meet. In the order of `Ends` in Rust. */
internal enum class Ends { PLAIN, ROUND, SQUARE }

/** Letters that are written in one way. @property x how far from the beginning of its line, before that is made smaller. */
internal class Piece(val x: Float, val face: Face, val text: String)

/** How letters are written. */
internal data class Face(val size: Float, val weight: Int, val isSlanted: Boolean, val isCode: Boolean)

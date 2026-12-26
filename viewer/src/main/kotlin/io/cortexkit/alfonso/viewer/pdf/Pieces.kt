package io.cortexkit.alfonso.viewer.pdf

import kotlin.math.abs
import kotlin.math.ceil
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt
import kotlin.math.sqrt

/** One picture of a part of a page. The page is drawn [pageWidth] points wide and cut into columns and rows. */
internal data class Piece(val page: Int, val pageWidth: Int, val column: Int, val row: Int)

/**
 * In which sizes pages are drawn for a view of this size, with at most [bytes] of pictures.
 *
 * Usually there is one point of a picture for each point of the screen. On a screen with very many points, what can be
 * seen at once would already take more memory than that, and the pictures are a little coarser: for a screen of 1080 by
 * 2400, one tenth, and only when the page is enlarged.
 */
internal class Sizes(width: Int, height: Int, bytes: Int) {
    private val points = bytes.toDouble() / BYTES_PER_POINT

    /** The width of a page that isn't enlarged. At its upper and lower end a picture can reach out of the view. */
    val base = scaled(width, (points - 2 * MOST_POINTS) / (width.toDouble() * height))

    /** The width from which an enlarged page is counted. Its pieces reach out of the view on all four sides. */
    private val unit = scaled(width, points / ((width + 2 * width * PIECE_WIDTH) * (height + 2 * width * PIECE_HEIGHT)))

    val pieceWidth = ceil(unit * PIECE_WIDTH).toInt()
    val pieceHeight = ceil(unit * PIECE_HEIGHT).toInt()

    /** The width in which a page is drawn that is enlarged so far. 0 when the usual pictures are sharp enough. */
    fun sharp(zoom: Float): Int = (unit * zoom).roundToInt().let { if (zoom > 1f && it > base) it else 0 }

    fun cut(pageWidth: Int, ratio: Float) = Cut(pageWidth, ratio, if (pageWidth == base) pageWidth else pieceWidth, if (pageWidth == base) Int.MAX_VALUE else pieceHeight)

    private fun scaled(width: Int, square: Double) = max(1, (width * sqrt(square.coerceIn(0.0625, 1.0))).toInt())

    private companion object {
        const val PIECE_WIDTH = 1 / 3.0
        const val PIECE_HEIGHT = 0.4
    }
}

/**
 * How a page is cut. A page as wide as the screen has one column, and usually one row. An enlarged one is cut into small
 * pieces, because only a small part of it is on the screen, and a picture of all of it would take 70 MB.
 */
internal class Cut(val pageWidth: Int, ratio: Float, mostWidth: Int, mostHeight: Int) {
    val pageHeight = max(1.0, Math.rint(pageWidth.toDouble() * ratio)).toInt()
    val columns = divideUp(pageWidth, mostWidth)
    val rows = divideUp(pageHeight, min(mostHeight, max(1, MOST_POINTS / divideUp(pageWidth, columns))))

    fun left(column: Int) = edge(pageWidth, column, columns)
    fun top(row: Int) = edge(pageHeight, row, rows)
    fun width(column: Int) = left(column + 1) - left(column)
    fun height(row: Int) = top(row + 1) - top(row)
    fun bytes(piece: Piece) = width(piece.column) * height(piece.row) * BYTES_PER_POINT

    // Two neighbours share the same number for their common edge, so there is never a line between them.
    private fun edge(whole: Int, index: Int, parts: Int) = (whole.toLong() * index / parts).toInt()
    private fun divideUp(whole: Int, by: Int) = ((whole.toLong() + by - 1) / by).toInt()
}

/** The pieces that should be there now, the most important ones first, and the page that has to be measured first. */
internal class Plan(
    /** What the person sees, in the size in which they see it. */
    val visible: List<Piece>,
    /** The same pages in the size of the screen, when they're enlarged. They stand in while the view moves on. */
    val behind: List<Piece>,
    /** What comes next above and below. */
    val beside: List<Piece>,
    val unmeasured: Int,
    /** The visible pages and one on each side. Nothing of any other page is ever held. */
    val pages: IntRange,
)

/** Decides which pieces are needed. [sharp] is the width of an enlarged page, or 0. */
internal fun plan(layout: PdfLayout, sizes: Sizes, sharp: Int): Plan {
    val base = sizes.base
    val first = layout.firstVisible
    val last = layout.lastVisible
    val pages = max(0, first - 1)..min(layout.count - 1, last + 1)
    var unmeasured = -1

    fun cut(page: Int, width: Int) = sizes.cut(width, layout.ratio(page))

    /** The rows of a page that are between two lines of the view, or an empty range. */
    fun rows(page: Int, cut: Cut, from: Long, to: Long): IntRange {
        val top = layout.pageTop(page)
        val height = layout.pageHeight(page)
        if (top >= to || top + height <= from) return IntRange.EMPTY
        fun row(line: Long) = (line * cut.rows / height).toInt().coerceIn(0, cut.rows - 1)
        var start = row(max(0, from - top))
        var end = row(min(height, to - top) - 1)
        // The edges of the pieces are rounded, so the row beside the one found by dividing can be the right one.
        fun edge(row: Int) = top + cut.top(row) * height / cut.pageHeight
        while (start > 0 && edge(start) > from) start--
        while (end < cut.rows - 1 && edge(end + 1) < to) end++
        return start..end
    }

    fun columns(cut: Cut): IntRange {
        val width = layout.pageWidth().toLong()
        fun column(line: Long) = (line * cut.columns / width).toInt().coerceIn(0, cut.columns - 1)
        return column(max(0L, -layout.pageLeft().toLong()))..column(max(0L, layout.viewWidth - layout.pageLeft().toLong() - 1))
    }

    fun pieces(range: IntRange, width: Int, from: Long, to: Long): List<Piece> = range.flatMap { page ->
        if (!layout.isMeasured(page)) {
            if (unmeasured < 0) unmeasured = page
            return@flatMap emptyList()
        }
        if (layout.isUnreadable(page)) return@flatMap emptyList()
        val cut = cut(page, width)
        rows(page, cut, from, to).flatMap { row -> columns(cut).map { Piece(page, width, it, row) } }
    }

    val height = layout.viewHeight.toLong()
    val visible = pieces(first..last, if (sharp > 0) sharp else base, 0, height)
        // From the middle to the edges, where a person looks last.
        .sortedBy { piece ->
            val cut = cut(piece.page, piece.pageWidth)
            val middle = layout.pageTop(piece.page) + (cut.top(piece.row) + cut.height(piece.row) / 2).toLong() * layout.pageHeight(piece.page) / cut.pageHeight
            abs(middle - height / 2)
        }
    val behind = if (sharp > 0) pieces(first..last, base, 0, height) else emptyList()
    // As far as one view, so that a page that is as long as a street isn't drawn to its end.
    val below = pieces(last..pages.last, base, height, 2 * height)
    val above = pieces(pages.first..first, base, -height, 0).asReversed()
    val already = (visible + behind).toHashSet()
    val beside = (0 until max(below.size, above.size)).flatMap { listOfNotNull(below.getOrNull(it), above.getOrNull(it)) }
        .filter { it !in already }
    return Plan(visible, behind, beside, unmeasured, pages)
}

/** The pictures that are held. Never more than [most] bytes, and never one of a page that is far away. */
internal class Shelf<T : Any>(private val most: () -> Int, private val release: (T) -> Unit) {
    class Held<T>(val piece: Piece, val cut: Cut, val picture: T) {
        val bytes = cut.bytes(piece)
    }

    private val all = ArrayList<Held<T>>()
    val held: List<Held<T>> get() = all
    var bytes = 0
        private set

    operator fun contains(piece: Piece) = all.any { it.piece == piece }

    fun add(piece: Piece, cut: Cut, picture: T) {
        val new = Held(piece, cut, picture)
        all += new
        bytes += new.bytes
    }

    fun clear() = drop { true }

    private inline fun drop(which: (Held<T>) -> Boolean) {
        for (index in all.indices.reversed()) if (which(all[index])) drop(index)
    }

    private fun drop(index: Int) {
        val gone = all.removeAt(index)
        bytes -= gone.bytes
        release(gone.picture)
    }

    /**
     * Lets go of what nobody needs any more, and returns the piece that should be drawn next, or null when everything
     * is there. There is room for it then.
     */
    fun next(plan: Plan, cut: (Piece) -> Cut): Piece? {
        drop { it.piece.page !in plan.pages }
        val ready = plan.visible.all { it in this }
        if (ready) {
            // Now the stretched pictures of the size before are covered.
            val sizes = setOfNotNull(plan.visible.firstOrNull()?.pageWidth, (plan.behind.firstOrNull() ?: plan.beside.firstOrNull())?.pageWidth)
            if (sizes.isNotEmpty()) drop { it.piece.pageWidth !in sizes }
        }

        // The most important ones, as many as there is room for. The rest isn't drawn at all, or it would push these out.
        val keep = LinkedHashSet<Piece>()
        var needed = 0
        for (piece in plan.visible + plan.behind + plan.beside) {
            val size = cut(piece).bytes(piece)
            if (needed + size > most()) break
            needed += size
            keep += piece
        }
        val missing = keep.filter { it !in this }
        // A page without any picture first gets a coarse one, which is quicker than several sharp ones.
        val next = missing.firstOrNull { piece -> piece in plan.behind && all.none { it.piece.page == piece.page } }
            ?: missing.firstOrNull()
        // Without a next one, there can still be too much: the page around may have taken memory away.
        val around = next ?: keep.firstOrNull() ?: return null
        makeRoom(keep, around, cut(around), if (next == null) 0 else cut(next).bytes(next))
        return next
    }

    /** The first visible piece that is missing, when nothing has to go for it. */
    fun nextIfThereIsRoom(plan: Plan, cut: (Piece) -> Cut): Piece? =
        plan.visible.firstOrNull { it !in this && bytes + cut(it).bytes(it) <= most() }

    private fun makeRoom(keep: Set<Piece>, around: Piece, cut: Cut, size: Int) {
        val middle = middle(around, cut)
        while (bytes + size > most()) {
            // First what is farthest from the new one. What lies right below it goes last, or a hole would be seen.
            val gone = all.indices.filter { all[it].piece !in keep }.maxByOrNull { abs(middle(all[it].piece, all[it].cut) - middle) } ?: return
            drop(gone)
        }
    }

    private fun middle(piece: Piece, cut: Cut): Float = piece.page + (cut.top(piece.row) + cut.height(piece.row) / 2f) / cut.pageHeight
}

package io.cortexkit.alfonso.viewer.pdf

import kotlin.math.max
import kotlin.math.roundToInt

internal const val MOST_ZOOM = 5f

/** The height of A4 for a width of 1. The first page counts as this until it's measured. */
private const val USUAL_RATIO = 1.4142f

/**
 * Where each page is on the screen: one below the other, each as wide as the view, and all of it enlarged together.
 * Knows nothing of Android, and one piece of work here never looks at more than the numbers of all pages.
 *
 * Distances are in points of the screen. They are doubles because a PDF may be 10,000 pages long and a page 200 metres,
 * and a float has no room for a single point there.
 */
internal class PdfLayout(val count: Int, private val gap: Float, place: PdfPlace) {
    /** Height for a width of 1. */
    private val ratios = FloatArray(count) { USUAL_RATIO }
    private val measured = BooleanArray(count)
    private val unreadablePages = BooleanArray(count)

    /** The upper edge of each page when nothing is enlarged. One more at the end: where the next page would be. */
    private val tops = DoubleArray(count + 1)

    var width = 0
        private set
    private var height = 0
    private var left = 0
    private var top = 0
    private var bottom = 0

    var zoom = 1f
        private set

    /** How far the view is moved over the enlarged pages. */
    private var x = 0.0
    private var y = 0.0

    /**
     * The place as the person has left it. It changes only by their hand. Turning the phone and measuring pages start
     * from here each time, so turning it twice leads back to exactly the same line, also at the end of the PDF, where a
     * view that is lower or higher can't show the place itself.
     */
    var place = inside(place)
        private set

    var unreadable = 0
        private set

    val isEnlarged get() = zoom > 1f

    /** The size of the view and how much of it at each edge is covered by something else. */
    fun resize(width: Int, height: Int, left: Int = 0, top: Int = 0, right: Int = 0, bottom: Int = 0) {
        this.width = max(1, width - left - right)
        this.height = height
        this.left = left
        this.top = top
        this.bottom = bottom
        arrange()
    }

    fun isMeasured(page: Int) = measured[page]
    fun isUnreadable(page: Int) = unreadablePages[page]
    fun ratio(page: Int) = ratios[page]

    /**
     * Takes in the sizes of the pages from [from] on. Until a page is measured, it counts as large as the last measured
     * one before it, because the pages of most PDFs are alike.
     */
    fun measured(from: Int, sizes: IntArray) {
        var changed = false
        var ratio = ratios[from]
        var page = from
        while (page < count && 2 * (page - from) + 1 < sizes.size) {
            if (measured[page]) {
                ratio = ratios[page++]
                continue
            }
            measured[page] = true
            val wide = sizes[2 * (page - from)]
            val high = sizes[2 * (page - from) + 1]
            if (wide > 0 && high > 0) ratio = high.toFloat() / wide else markUnreadable(page)
            if (ratios[page] != ratio) {
                ratios[page] = ratio
                changed = true
            }
            page++
        }
        // Once for the whole answer, not for each page in it: the numbers come from the other process, and with sizes that
        // change from page to page it could otherwise keep this thread busy for as long as it likes.
        while (page < count && !measured[page] && ratios[page] != ratio) {
            ratios[page++] = ratio
            changed = true
        }
        if (changed) arrange()
    }

    fun markUnreadable(page: Int) {
        if (!unreadablePages[page]) unreadable++
        unreadablePages[page] = true
    }

    /** The first page from [page] on that isn't measured, then from the start on. -1 when all are. */
    fun nextUnmeasured(page: Int): Int {
        for (other in page until count) if (!measured[other]) return other
        for (other in 0 until page) if (!measured[other]) return other
        return -1
    }

    private fun arrange() {
        for (page in 0 until count) tops[page + 1] = tops[page] + width.toDouble() * ratios[page] + gap
        zoom = place.zoom
        x = place.across.toDouble() * width * zoom - width / 2.0
        y = (tops[place.page] + place.down * width.toDouble() * ratios[place.page]) * zoom
        stayInside()
    }

    private val insideHeight get() = height - top - bottom
    private val wholeHeight get() = (tops[count] - gap) * zoom
    private val lowest get() = max(0.0, wholeHeight - insideHeight)
    private val farthest get() = max(0.0, width * zoom.toDouble() - width)

    /** A PDF that is lower than the view stands in its middle. */
    private val above get() = max(0.0, (insideHeight - wholeHeight) / 2)

    private fun stayInside() {
        x = x.coerceIn(0.0, farthest)
        y = y.coerceIn(0.0, lowest)
    }

    /** Moves the view over the pages, as far as they go. Returns how much of the sideways movement was left over. */
    fun moveBy(dx: Float, dy: Float): Float {
        val wanted = x + dx
        x = wanted
        y += dy
        stayInside()
        remember()
        return (wanted - x).toFloat()
    }

    /** Enlarges to [new]. What is at this point of the view stays there, as far as the edges allow. */
    fun zoomTo(new: Float, atX: Float, atY: Float) {
        val to = new.coerceIn(1f, MOST_ZOOM)
        val factor = to.toDouble() / zoom
        val fromLeft = atX - left
        val fromTop = atY - top
        val before = above
        zoom = to
        x = (x + fromLeft) * factor - fromLeft
        y = (y + fromTop - before) * factor - (fromTop - above)
        stayInside()
        remember()
    }

    /** Goes to a place that the page around has written down. */
    fun goTo(new: PdfPlace) {
        place = inside(new)
        arrange()
    }

    /** What was written down may be from another PDF, or from another version of it. */
    private fun inside(place: PdfPlace) = PdfPlace(
        place.page.coerceIn(0, count - 1),
        place.down.coerceIn(0f, 2f),
        place.across.coerceIn(0f, 1f),
        place.zoom.coerceIn(1f, MOST_ZOOM),
    )

    private fun remember() {
        val page = pageAt(y / zoom)
        place = PdfPlace(
            page,
            ((y / zoom - tops[page]) / (width.toDouble() * ratios[page])).toFloat(),
            ((x + width / 2.0) / (width * zoom.toDouble())).toFloat(),
            zoom,
        )
    }

    /** Whether there is more on this side: -1 is left or up, 1 is right or down. */
    fun canMoveSideways(direction: Int) = if (direction < 0) x > 0.5 else x < farthest - 0.5
    fun canMoveUpOrDown(direction: Int) = if (direction < 0) y > 0.5 else y < lowest - 0.5

    /** How far it can still go: to the left, up, to the right, down. All at or above 0. */
    fun room(): DoubleArray = doubleArrayOf(x, y, farthest - x, lowest - y)

    /** The page that has this line, or the space below it. */
    private fun pageAt(line: Double): Int {
        var low = 0
        var high = count - 1
        while (low < high) {
            val middle = (low + high + 1) / 2
            if (tops[middle] <= line) low = middle else high = middle - 1
        }
        return low
    }

    val firstVisible get() = pageAt((y - top - above) / zoom)
    val lastVisible get() = pageAt((y - top - above + height) / zoom)

    /** The page in the middle of the view. */
    val middle get() = pageAt((y + insideHeight / 2.0 - above) / zoom)

    // Whole points of the screen, so that a picture in the right size is copied point by point and stays sharp.
    fun pageLeft() = left - x.roundToInt()
    fun pageTop(page: Int): Long = Math.round(top + above + tops[page] * zoom - y)
    fun pageWidth() = (width * zoom).roundToInt()
    fun pageHeight(page: Int): Long = max(1L, Math.round(width.toDouble() * zoom * ratios[page]))
    val viewWidth get() = left + width
    val viewHeight get() = height
}

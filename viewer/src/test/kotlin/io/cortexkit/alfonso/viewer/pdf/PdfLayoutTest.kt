package io.cortexkit.alfonso.viewer.pdf

import java.util.Random
import kotlin.math.abs
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

private const val WIDTH = 720
private const val HEIGHT = 1500
private const val GAP = 32f

class PdfLayoutTest {
    private fun layout(count: Int, place: PdfPlace = PdfPlace(), width: Int = 595, height: Int = 842) = PdfLayout(count, GAP, place).apply {
        resize(WIDTH, HEIGHT)
        measured(0, IntArray(2 * count) { if (it % 2 == 0) width else height })
    }

    @Test
    fun pagesStandBelowEachOtherAsWideAsTheView() {
        val layout = layout(10)
        assertEquals(0, layout.pageLeft())
        assertEquals(WIDTH, layout.pageWidth())
        assertEquals(0L, layout.pageTop(0))
        assertEquals(1019L, layout.pageHeight(0))
        assertEquals(1019L + 32, layout.pageTop(1))
        assertEquals(0 to 1, layout.firstVisible to layout.lastVisible)
    }

    @Test
    fun aShortPdfStandsInTheMiddle() {
        val layout = layout(1, width = 842, height = 595)
        val above = layout.pageTop(0)
        assertEquals((HEIGHT - layout.pageHeight(0)) / 2.0, above.toDouble(), 1.0)
        assertFalse(layout.canMoveUpOrDown(1) || layout.canMoveUpOrDown(-1))
    }

    /** Also with pages that can't be read, and with some in between that were measured before. */
    @Test
    fun oneAnswerForManyPagesIsLikeOneForEach() {
        val random = Random(7)
        repeat(200) {
            val sizes = IntArray(2 * 20) { random.nextInt(4) * 100 }
            val before = random.nextInt(30)
            val (atOnce, oneByOne) = List(2) { PdfLayout(30, GAP, PdfPlace()).apply { resize(WIDTH, HEIGHT) } }
            for (layout in listOf(atOnce, oneByOne)) layout.measured(before, intArrayOf(300, 700))
            atOnce.measured(4, sizes)
            for (page in 0 until 20) oneByOne.measured(4 + page, sizes.copyOfRange(2 * page, 2 * page + 2))
            for (page in 0 until 30) {
                assertEquals("page $page", oneByOne.ratio(page), atOnce.ratio(page))
                assertEquals("page $page", oneByOne.pageTop(page), atOnce.pageTop(page))
            }
            assertEquals(oneByOne.unreadable, atOnce.unreadable)
        }
    }

    @Test
    fun whatIsUnderTheFingersStaysThere() {
        val random = Random(1)
        repeat(200) {
            val layout = layout(50, PdfPlace(20, 0.3f, 0.5f, 2f))
            val x = random.nextInt(WIDTH).toFloat()
            val y = random.nextInt(HEIGHT).toFloat()
            fun under(): Pair<Double, Double> {
                val page = 20
                return (x - layout.pageLeft()) / layout.pageWidth().toDouble() to (y - layout.pageTop(page)) / layout.pageHeight(page).toDouble()
            }
            val before = under()
            // Never below 2, where the edge of the page would come into the view and stop it.
            layout.zoomTo(2f + 3 * random.nextFloat(), x, y)
            val after = under()
            assertEquals(before.first, after.first, 0.002)
            // The space between two pages grows too, so the distance to page 20 stays exact also from the page after it.
            assertEquals(before.second, after.second, 0.002)
        }
    }

    @Test
    fun zoomStaysBetweenOneAndFive() {
        val layout = layout(3)
        layout.zoomTo(9f, 0f, 0f)
        assertEquals(5f, layout.zoom)
        layout.zoomTo(0.1f, 0f, 0f)
        assertEquals(1f, layout.zoom)
        assertEquals(0, layout.pageLeft())
    }

    @Test
    fun turningTwiceLeadsBackToTheSameLine() {
        val random = Random(2)
        repeat(200) {
            val layout = layout(30)
            layout.zoomTo(1f + random.nextInt(5), 100f, 100f)
            layout.moveBy(random.nextInt(3000).toFloat(), random.nextInt(200_000).toFloat())
            val place = layout.place
            val tops = (0 until 30).map(layout::pageTop)
            layout.resize(1600, 700)
            assertEquals("turned, it's the same place", place, layout.place)
            layout.resize(WIDTH, HEIGHT)
            assertEquals(tops, (0 until 30).map(layout::pageTop))
        }
    }

    @Test
    fun aPlaceMeansTheSameHoweverManyPagesAreMeasured() {
        val sizes = IntArray(200) { if (it % 2 == 0) 600 else 300 + 7 * it }
        val all = PdfLayout(100, GAP, PdfPlace()).apply {
            resize(WIDTH, HEIGHT)
            measured(0, sizes)
            moveBy(0f, 40_123f)
        }
        val place = PdfPlace.read(all.place.written())!!
        val few = PdfLayout(100, GAP, place).apply {
            resize(WIDTH, HEIGHT)
            measured(place.page, sizes.copyOfRange(2 * place.page, 2 * place.page + 6))
        }
        fun PdfLayout.seen() = (firstVisible..lastVisible).map { it to pageTop(it) }
        assertEquals(all.seen(), few.seen())
        // And the page that is read never moves while the ones before it are measured.
        few.measured(0, sizes.copyOfRange(0, 40))
        few.measured(20, sizes.copyOfRange(40, 200))
        assertEquals(all.seen(), few.seen())
        assertEquals(place, few.place)
    }

    @Test
    fun anUnmeasuredPageCountsLikeTheLastMeasuredOneBeforeIt() {
        val layout = PdfLayout(10, GAP, PdfPlace()).apply { resize(WIDTH, HEIGHT) }
        layout.measured(0, intArrayOf(100, 200))
        assertEquals(2f, layout.ratio(9))
        layout.measured(5, intArrayOf(200, 100))
        assertEquals(listOf(2f, 2f, 2f, 2f, 2f, 0.5f, 0.5f, 0.5f, 0.5f, 0.5f), (0..9).map(layout::ratio))
        assertEquals(6, layout.nextUnmeasured(5))
        assertEquals(1, layout.nextUnmeasured(1))
        layout.measured(6, IntArray(8) { 1 })
        assertEquals("then the ones before", 1, layout.nextUnmeasured(5))
    }

    @Test
    fun aPageThatCannotBeReadIsCountedOnce() {
        val layout = layout(3)
        layout.markUnreadable(1)
        layout.markUnreadable(1)
        assertEquals(1, layout.unreadable)
        val other = PdfLayout(3, GAP, PdfPlace()).apply { measured(0, intArrayOf(0, 0, 595, 842, 595, -1)) }
        assertEquals(2, other.unreadable)
        assertTrue(other.isUnreadable(0) && other.isMeasured(0))
    }

    @Test
    fun nothingLeavesTheEdges() {
        val random = Random(3)
        val layout = layout(20)
        repeat(5_000) {
            if (random.nextInt(4) == 0) layout.zoomTo(layout.zoom * (0.7f + random.nextFloat()), random.nextFloat() * WIDTH, random.nextFloat() * HEIGHT)
            else layout.moveBy(random.nextFloat() * 2000 - 1000, random.nextFloat() * 8000 - 4000)
            assertTrue(layout.pageLeft() <= 0 && layout.pageLeft() + layout.pageWidth() >= WIDTH)
            assertTrue(layout.pageTop(0) <= 0)
            assertTrue(layout.pageTop(19) + layout.pageHeight(19) >= HEIGHT - 1)
            assertTrue(layout.room().all { it >= 0 })
        }
    }

    @Test
    fun whatIsLeftOverAtTheEdgeIsTold() {
        val layout = layout(2)
        layout.zoomTo(2f, 0f, 0f)
        assertEquals(0f, layout.moveBy(700f, 0f))
        assertEquals(30f, layout.moveBy(50f, 0f))
        assertFalse(layout.canMoveSideways(1))
        assertTrue(layout.canMoveSideways(-1))
        assertEquals(-10f, layout.moveBy(-730f, 0f))
    }

    @Test
    fun coveredEdgesCanBeLeft() {
        val layout = PdfLayout(5, GAP, PdfPlace()).apply {
            resize(WIDTH, HEIGHT, top = 100, bottom = 60)
            measured(0, IntArray(10) { if (it % 2 == 0) 595 else 842 })
        }
        assertEquals(100L, layout.pageTop(0))
        layout.moveBy(0f, 1e6f)
        assertEquals(HEIGHT - 60L, layout.pageTop(4) + layout.pageHeight(4))
    }

    @Test
    fun aPageAsLongAsAStreetIsExactToThePoint() {
        val layout = layout(10_000, height = 566_929)
        layout.zoomTo(5f, 0f, 0f)
        layout.moveBy(0f, 1_000_000_000f)
        val page = layout.firstVisible
        val before = layout.pageTop(page)
        layout.moveBy(0f, 1f)
        assertEquals(1L, before - layout.pageTop(page))
    }

    @Test
    fun aPlaceIsReadAsItWasWritten() {
        val place = PdfPlace(299, 0.123456f, 0.7f, 4.99f)
        assertEquals(place, PdfPlace.read(place.written()))
        for (wrong in listOf(null, "", "1 2 3", "-1 0 0 1", "1 NaN 0 1", "x 0 0 1", "1 0 0 1 5")) assertEquals(null, PdfPlace.read(wrong))
        // From another PDF.
        val inside = layout(3, PdfPlace(500, 900f, -4f, 80f)).place
        assertEquals(PdfPlace(2, 2f, 0f, 5f), inside)
        assertTrue(abs(inside.zoom) <= MOST_ZOOM)
    }
}

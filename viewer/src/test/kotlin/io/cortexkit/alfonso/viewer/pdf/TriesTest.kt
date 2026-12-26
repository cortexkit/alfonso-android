package io.cortexkit.alfonso.viewer.pdf

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class TriesTest {
    private val tries = Tries()
    private fun draw(page: Int) = PdfWork.Draw(Piece(page, 720, 0, 0))

    @Test
    fun oneNewTryAndNotMore() {
        assertTrue(tries.mayTryAgain(PdfWork.Open))
        assertFalse(tries.mayTryAgain(PdfWork.Open))
    }

    @Test
    fun anotherPageDoesNotBringTheTryBack() {
        assertTrue(tries.mayTryAgain(draw(5)))
        tries.done(PdfWork.Open)
        tries.done(draw(4))
        assertFalse(tries.mayTryAgain(draw(5)))
    }

    @Test
    fun theSamePageDoes() {
        repeat(3) {
            assertTrue(tries.mayTryAgain(draw(5)))
            tries.done(PdfWork.Open)
            tries.done(draw(5))
        }
        assertTrue(tries.mayTryAgain(draw(6)))
        assertFalse("other work fails before it", tries.mayTryAgain(draw(7)))
    }

    @Test
    fun measuringAheadCostsNoTryButHappensNoMore() {
        assertTrue(tries.mayMeasureAhead)
        assertTrue(tries.mayTryAgain(PdfWork.Measure(80, isAhead = true)))
        assertFalse(tries.mayMeasureAhead)
        assertTrue(tries.mayTryAgain(PdfWork.Measure(3, isAhead = false)))
        assertFalse(tries.mayTryAgain(draw(3)))
    }
}

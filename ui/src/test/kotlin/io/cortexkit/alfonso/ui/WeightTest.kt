package io.cortexkit.alfonso.ui

import android.graphics.Paint
import io.cortexkit.alfonso.design.Face
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.robolectric.RuntimeEnvironment

class WeightTest : ScreenTest() {
    private fun width(weight: Int) = Paint().run {
        textSize = 1_000f
        typeface = Face.PHONE.typeface(RuntimeEnvironment.getApplication(), weight)
        measureText("Hire Harbour-letters")
    }

    /** The phone of these tests has no 600, as many real ones don't. */
    @Test
    fun `a title never looks like the words around it`() {
        assertTrue("${width(600)} and ${width(500)}", width(600) > width(500))
        assertEquals("the others stay what they are", listOf(400, 500, 700), listOf(400, 500, 700).map(Face.PHONE::weightFor))
        assertEquals("the app's own typefaces have what they name", listOf(600, 600, 600), listOf(Face.VOICE, Face.LABEL, Face.CODE).map { it.weightFor(600) })
    }
}

@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.hiring

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.features.OnHiring
import io.cortexkit.alfonso.bridge.features.ReadNow
import io.cortexkit.alfonso.bridge.hiring.NotYet
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R
import org.junit.Assert.assertEquals
import org.junit.Test

class HiringFormTest : ScreenTest() {
    @Test
    fun picturesOfPlaces() {
        looks("133-places", Display.all) {
            Page(own("Alfonso"), null, say(R.string.page_back)) {}
            HiringPlaces(places, emptyList(), {}, {}, {})
        }
        looks("133-no-places") { HiringPlaces(places.copy(rows = emptyList()), emptyList(), {}, {}, {}) }
        for (read in ReadNow.entries.filter { it != ReadNow.Yes }) {
            looks("133-places-${read.name}") {
                HiringPlaces(places.copy(rows = emptyList(), computers = places.computers.map { it.copy(read = read) }), emptyList(), {}, {}, {})
            }
        }
    }

    @Test
    fun picturesOfForm() = looks("134-form", Display.all) { HiringForm(form, 19, emptyList(), {}, {}, {}) }

    @Test
    fun `a place sends its computer and its id`() {
        val heard = ArrayList<OnHiring>()
        screen({ HiringPlaces(places, emptyList(), { heard += it }, {}, {}) }) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Into Harbour walk · reports to Juniper").performTouchInput { click() }
            onNodeWithText("A workspace head for the Harbour workspace").performTouchInput { click() }
            onNodeWithText("A workspace head for the Home workspace").performTouchInput { click() }
            assertEquals(listOf(OnHiring.Choose(studio, false, "harbour-walk"), OnHiring.Choose(studio, true, "harbour")), heard)
        }
    }

    @Test
    fun `a repeat carries the same form number until the core updates the button`() {
        var current by mutableStateOf(form)
        val heard = ArrayList<OnHiring>()
        screen({ HiringForm(current, 19, emptyList(), { heard += it }, {}, {}) }) {
            val button = onNodeWithText("Hire Harbour-letters")
            repeat(2) { button.performTouchInput { click() } }
            assertEquals(listOf(OnHiring.Hire(71), OnHiring.Hire(71)), heard)
            current = form.copy(form = form.form.copy(number = 72, can = Allowed.No(NotYet.Hiring)))
            waitForIdle()
            button.performTouchInput { click() }
            assertEquals(listOf(OnHiring.Hire(71), OnHiring.Hire(71)), heard)
        }
    }
}

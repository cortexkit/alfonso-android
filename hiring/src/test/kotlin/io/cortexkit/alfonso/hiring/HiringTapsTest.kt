@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.hiring

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.features.HireOf
import io.cortexkit.alfonso.bridge.features.OnHiring
import io.cortexkit.alfonso.bridge.features.ProposalNow
import io.cortexkit.alfonso.bridge.features.ReadNow
import io.cortexkit.alfonso.bridge.hiring.HirePage
import io.cortexkit.alfonso.bridge.hiring.Named
import io.cortexkit.alfonso.bridge.hiring.Offers
import io.cortexkit.alfonso.bridge.hiring.PersonaPreview
import io.cortexkit.alfonso.bridge.hiring.Reason
import io.cortexkit.alfonso.bridge.hiring.ReportsTo
import io.cortexkit.alfonso.bridge.hiring.Said
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

class HiringTapsTest : ScreenTest() {
    private val pending = HirePage(
        "Harbour-letters", Named("broca", "Model Runner"), Named("opus", "Claude Opus 5.6"), null,
        null, Said.ClosingIsFine, null, false, Offers(false, false, null), false,
    )

    @Test
    fun `the places sheet relays retry, cancel and the outstanding hire key`() {
        val heard = ArrayList<Any>()
        val page = places.copy(rows = emptyList(), computers = places.computers.map { it.copy(read = ReadNow.NotRead) })
        val hire = HireOf("hire-of-harbour-letters", studioName, pending)
        screen({ HiringPlaces(page, listOf(hire), { heard += it }, { heard += it }, { heard += "cancel" }) }) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Hiring Harbour-letters").performTouchInput { click() }
            onNodeWithText("Try again").performTouchInput { click() }
            onNodeWithText("Cancel").performTouchInput { click() }
            assertEquals(listOf(hire.key, OnHiring.Look, "cancel"), heard)
        }
    }

    @Test
    fun `the form opens each choice and sends the option tapped there`() {
        val taps = listOf(
            Triple("SWE head", "SWE head", OnHiring.Persona("swe-head")),
            Triple("Model Runner", "Model Runner", OnHiring.Runner("broca")),
            Triple("Claude Opus 5.6", "Claude Opus 5.6", OnHiring.Model("anthropic", "opus")),
        )
        for ((entry, option, input) in taps) {
            val heard = ArrayList<OnHiring>()
            screen({ HiringForm(form, 19, emptyList(), { heard += it }, {}, {}) }) {
                onNodeWithText(entry).performTouchInput { click() }
                mainClock.advanceTimeBy(1_000)
                onNodeWithText(option).performTouchInput { click() }
                assertEquals(listOf(input), heard)
            }
        }
    }

    @Test
    fun `what the persona is made of opens only where the app has a page for it`() {
        var opened = 0
        val known = form.copy(form = form.form.copy(preview = PersonaPreview("swe-head", null)))
        screen({ HiringForm(known, 19, emptyList(), {}, {}, {}, opensPersona = { opened++ }) }) { onNodeWithText("Made of").performTouchInput { click() } }
        assertEquals(1, opened)
        screen({ HiringForm(known, 19, emptyList(), {}, {}, {}) }) { onNodeWithText("Made of").performTouchInput { click() } }
        assertEquals(1, opened)
    }

    @Test
    fun `the reporting choice can be closed without changing the form`() {
        val heard = ArrayList<OnHiring>()
        val about = form.copy(form = form.form.copy(place = workspace, needsPurpose = false, reportsTo = ReportsTo(null, listOf(juniper))))
        screen({ HiringForm(about, 19, emptyList(), { heard += it }, {}, {}) }) {
            onNodeWithText("You").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            onNodeWithContentDescription("Close").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("You").assertExists()
            assertEquals(emptyList<OnHiring>(), heard)
        }
    }

    @Test
    fun `back from a name refusal keeps the name beside its explanation`() {
        val refusal = pending.copy(said = Said.Reason(Reason("name_conflict", true)), offers = Offers(false, true, null), rests = true)
        var current by mutableStateOf(form.copy(form = form.form.copy(hire = refusal)))
        val heard = ArrayList<OnHiring>()
        screen({
            HiringWork(current, 19, emptyList(), {
                heard += it
                if (it == OnHiring.Back) current = form
            }, {}, {}, {}, true)
        }) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Back").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Another Fonso in this workspace already has that name.").assertExists()
            assertEquals(listOf(OnHiring.Back), heard.filterNot { it == OnHiring.Seen })
        }
    }

    @Test
    fun `closing a running hire or a proposal does not send an action`() {
        val heard = ArrayList<Any>()
        screen({ HiringResult(pending, studioName, { heard += it }, {}, { heard += "close" }) }) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Close").performTouchInput { click() }
        }
        screen({ HiringProposal(ProposalNow.NotAHire) { heard += "back" } }) {
            onNodeWithContentDescription("Back").performTouchInput { click() }
        }
        assertEquals(listOf("close", "back"), heard)
    }

    @Test
    fun `leaving a hire for places or closing it asks only about changed values`() {
        val heard = ArrayList<Any>()
        screen({
            HiringWork(form, 19, emptyList(), { heard += it }, {}, { heard += OnHiring.ToPlaces }, { heard += "close" }, true)
        }) {
            fun back() {
                onNodeWithContentDescription("Back").performTouchInput { click() }
                mainClock.advanceTimeBy(600)
            }
            fun tap(words: String) {
                onNodeWithText(words).performTouchInput { click() }
                mainClock.advanceTimeBy(600)
            }
            back()
            assertEquals(listOf<Any>(OnHiring.ToPlaces), heard)
            heard.clear()

            onNode(hasSetTextAction() and hasText("Harbour-letters")).performTextReplacement("Tidal-letters")
            back()
            tap("Keep editing")
            onNodeWithText("Tidal-letters").assertExists()
            assertEquals(emptyList<Any>(), heard.filterNot { it is OnHiring.Typed })
            onNode(hasSetTextAction() and hasText("Tidal-letters")).performTextReplacement(form.form.name.text.text)
            back()
            assertEquals(listOf<Any>(OnHiring.ToPlaces), heard.filterNot { it is OnHiring.Typed })
            heard.clear()

            onNode(hasScrollToIndexAction()).performScrollToIndex(10)
            onNodeWithText("Another", substring = true).performTouchInput { click() }
            tap("Cancel")
            onNodeWithText("Discard your changes?").assertExists()
            assertEquals(listOf<Any>(OnHiring.Another), heard)
            tap("Discard")
            assertEquals(listOf<Any>(OnHiring.Another, "close"), heard)
        }
    }
}

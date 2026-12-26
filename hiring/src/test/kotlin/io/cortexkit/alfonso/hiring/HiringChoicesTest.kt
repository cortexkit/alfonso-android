@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.hiring

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.features.FaceOf
import io.cortexkit.alfonso.bridge.features.OnHiring
import io.cortexkit.alfonso.bridge.hiring.ReportsTo
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

class HiringChoicesTest : ScreenTest() {
    private val choices = form.form.copy(proposedPersona = "Sign writer", reportsTo = ReportsTo(null, listOf(juniper)))
    private val faces = listOf(FaceOf(juniper.fonso, juniper.face))

    @Test
    fun picturesOfChoices() {
        for (choice in Choice.entries) looks("135-choose-${choice.name}", Display.all) {
            HiringChoices(choice, choices, faces, {}, {})
        }
    }

    @Test
    fun `choices send identifiers rather than labels`() {
        val taps = listOf(
            Triple(Choice.Persona, "SWE head", OnHiring.Persona("swe-head")),
            Triple(Choice.Persona, "Sign writer", OnHiring.ProposedPersona),
            Triple(Choice.Head, "Juniper", OnHiring.ReportsTo(juniper.fonso)),
            Triple(Choice.Head, "You", OnHiring.ReportsTo(null)),
            Triple(Choice.Runner, "Model Runner", OnHiring.Runner("broca")),
            Triple(Choice.Model, "Claude Opus 5.6", OnHiring.Model("anthropic", "opus")),
        )
        for ((choice, title, action) in taps) {
            val heard = ArrayList<OnHiring>()
            screen({ HiringChoices(choice, choices, faces, { heard += it }, {}) }) {
                mainClock.advanceTimeBy(1_000)
                onNodeWithText(title).performTouchInput { click() }
                assertEquals(listOf(action), heard)
            }
        }
    }

    @Test
    fun `another creature, back and cancel don't submit the form`() {
        val heard = ArrayList<Any>()
        screen({ HiringForm(form, 19, emptyList(), { heard += it }, { heard += "back" }, { heard += "cancel" }) }) {
            onNode(hasScrollToIndexAction()).performScrollToIndex(10)
            onNodeWithText("Another", substring = true).performTouchInput { click() }
            onNodeWithContentDescription("Back").performTouchInput { click() }
            onNodeWithText("Cancel").performTouchInput { click() }
            assertEquals(listOf(OnHiring.Another, "back", "cancel"), heard)
        }
    }
}

@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.asks

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isSelectable
import androidx.compose.ui.test.isToggleable
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.OnQuestion
import io.cortexkit.alfonso.bridge.question.AnsweredBy
import io.cortexkit.alfonso.bridge.question.Answering
import io.cortexkit.alfonso.bridge.question.Canceled
import io.cortexkit.alfonso.bridge.question.CannotAnswer
import io.cortexkit.alfonso.bridge.question.FormField
import io.cortexkit.alfonso.bridge.question.FormOption
import io.cortexkit.alfonso.bridge.question.FormRow
import io.cortexkit.alfonso.bridge.question.Kept
import io.cortexkit.alfonso.bridge.question.Page
import io.cortexkit.alfonso.bridge.question.RecordedWhole
import io.cortexkit.alfonso.bridge.question.Settled
import io.cortexkit.alfonso.bridge.question.Silence
import io.cortexkit.alfonso.bridge.question.State
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

/** A question that went to another Fonso: the person can read it, and nothing else. */
class ForAnotherTest : ScreenTest() {
    private val form = Answering.Form(
        listOf(
            FormRow("paper", "Which paper?", "For the first page", FormField.Options(listOf(FormOption("m", "Matte", "Easy to read in the sun.", false), FormOption("g", "Glossy", null, false)), false, false, field(locked = true)), null),
            FormRow("signs", "Which languages?", null, FormField.Options(listOf(FormOption("en", "English", null, false), FormOption("ar", "Arabic", null, false)), true, false, field(locked = true)), null),
            FormRow("many", "How many?", null, FormField.Number(field(locked = true), "sheets", canGoUp = false, canGoDown = false), null),
            FormRow("title", "What should stand on top?", null, FormField.Text(field(locked = true), 200), null),
        ),
        emptyList(),
    )

    private fun looks(name: String, page: Page, on: List<Display> = listOf(Display.Light)) = looks(name, on) { QuestionScreen(page, 1, emptyList(), BluePhotos, {}, {}) }

    @Test fun `for Ada`() = looks("question-for-another", toAda().run { copy(about = about?.copy(stops = true)) }, Display.all)
    @Test fun `for a Fonso without a name`() = looks("question-for-another-unnamed", toAda(name = null).run { copy(about = about?.copy(stops = true)) })
    @Test fun `a form for Ada`() = looks("question-for-another-form", toAda(form), listOf(Display.Light, Display.Large))
    @Test fun `Ada has answered`() = looks("question-another-answered", over(Settled.Answered(AnsweredBy.AnotherFonso, RecordedWhole.Words(options[0].label), isDelivered = true)), Display.all)
    @Test fun `it was cancelled before Ada has answered`() = looks("question-another-canceled", over(Settled.Canceled(Canceled.WorkEnded)))

    private fun over(settled: Settled) = toAda(null).copy(state = State.Settled(settled))

    @Test
    fun `nothing on it is a button, for TalkBack neither`() {
        val heard = ArrayList<Any>()
        val cannot = Answering.Cannot(CannotAnswer.OtherPurpose("vote"))
        val answered = over(Settled.Answered(AnsweredBy.AnotherFonso, RecordedWhole.Words("The map"), isDelivered = true))
        for (page in listOf(toAda(), toAda(name = null), toAda(form), toAda(cannot), toAda().copy(kept = Kept(null, "Later")), answered)) {
            screen({ QuestionScreen(page, 1, emptyList(), BluePhotos, { heard += it }, { heard += it }) }, Display.Long) {
                val pressed = onAllNodes(hasClickAction() or isSelectable() or isToggleable() or hasSetTextAction()).fetchSemanticsNodes()
                assertEquals("only the way out", listOf(listOf("Close")), pressed.map { it.config.getOrNull(SemanticsProperties.ContentDescription) })
                if (page.answering is Answering.Plain) onNodeWithText(options[0].label).performTouchInput { click() }
            }
        }
        assertEquals(emptyList<Any>(), heard)
    }

    private fun AndroidComposeUiTest<*>.top(words: String) = onNodeWithText(words).fetchSemanticsNode().boundsInRoot.top

    @Test
    fun `when it's passed on to the person it becomes an ordinary question, and nothing moves`() {
        val sentence = "Birch asked Ada, not you. Ada answers it."
        for (display in listOf(Display.Light, Display.Large)) {
            var page by mutableStateOf(toAda().run { copy(about = about?.copy(stops = true, hardToUndo = true)) })
            val heard = ArrayList<OnQuestion>()
            screen({ QuestionScreen(page, 1, emptyList(), BluePhotos, { heard += it }, {}) }, display) {
                onNodeWithText(sentence).assertExists()
                onNode(hasScrollToNodeAction()).performScrollToNode(hasText(options[0].label))
                waitForIdle()
                val before = top(options[0].label)
                page = page().copy(number = 8, who = page.who, about = page.about?.copy(defaultDecision = "I print the map."), silence = Silence.AheadAt(NOW + 90 * MINUTE + MINUTE / 2))
                waitForIdle()
                assertEquals("$display", before, top(options[0].label))
                onNodeWithText(sentence).assertDoesNotExist()
                onNodeWithText(options[0].label).performTouchInput { click() }
                assertEquals(listOf<OnQuestion>(OnQuestion.Chose(null, options[0].label)), heard)
                for (words in listOf("Send answer", "Dismiss this question", "I print the map.")) onNode(hasScrollToNodeAction()).performScrollToNode(hasText(words) or hasContentDescription(words))
            }
        }
    }
}

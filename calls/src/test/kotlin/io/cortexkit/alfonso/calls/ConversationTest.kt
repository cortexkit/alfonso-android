package io.cortexkit.alfonso.calls

import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.chat.Conversation
import io.cortexkit.alfonso.bridge.chat.PassedOn
import io.cortexkit.alfonso.bridge.chat.SpokenLine
import io.cortexkit.alfonso.ui.Named
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.fonsoName
import org.junit.Assert.assertEquals
import org.junit.Test

private fun fonso(text: String) = SpokenLine(isPerson = false, text)
private fun person(text: String) = SpokenLine(isPerson = true, text)

private val whole = Conversation(
    "Call with Juniper", "Today, 14:00 · 6 min · Camera on", missing = null,
    listOf(
        fonso("Hi Mila. The harbour walk is open here. What’s on your mind?"), person("Which path is better with a pram?"),
        fonso("The upper one. It takes about thirty-five minutes, and there are two benches, one at the ramp and one at the lookout."),
        person("Can you check whether the ramp is open on Sundays?"), fonso("It is, all day."),
        person("Please add the walking time with a pram, and where the benches are."), fonso("I’ve passed it on."),
    ),
    "Passed on to Juniper", listOf(PassedOn("m1", "Please add the walking time with a pram, and where the benches are.")),
)
private val long = Conversation(
    "Call with Juniper", "Yesterday, 17:20 · 48 min", "The start of this call isn’t here. Only the last part of a long call is kept.",
    listOf(
        fonso("So the leaflet goes to the printer on Monday, and the signs a week later."), person("Who orders the signs?"),
        fonso("Wren does, as soon as you’ve picked the wood. Shall I ask her for three offers?"),
        person("Yes, three offers, and by Thursday please. And the bench at the ramp needs paint."), fonso("I’ve passed both on."),
    ),
    "Passed on to Juniper", listOf(PassedOn("m1", "Get three offers for the wood of the signs by Thursday."), PassedOn("m2", "The bench at the ramp needs paint.")),
)

class ConversationTest : ScreenTest() {
    private val with = Named.Fonso(fonsoName("Juniper"), face)

    @Test
    fun `the whole conversation`() = looks("216-whole", Display.all) { ConversationScreen(whole, with) {} }

    @Test
    fun `a long call`() = looks("217-long") { ConversationScreen(long, with) {} }

    @Test
    fun `nothing was passed on`() = looks("216b-nothing-passed-on") { ConversationScreen(whole.copy(passedOnTitle = null, passedOn = emptyList()), with) {} }

    @Test
    fun `it's still being read`() = looks("216c-reading") { ConversationScreen(null, with) {} }

    @Test
    fun `what was passed on leads to its message`() {
        val went = ArrayList<ToConversation>()
        screen({ ConversationScreen(long, with) { went += it } }) {
            onNodeWithText("«The bench at the ramp needs paint.»").performTouchInput { click() }
            onNodeWithContentDescription("Back").performTouchInput { click() }
            assertEquals(listOf(ToConversation.Message("m2"), ToConversation.Back), went)
        }
    }
}

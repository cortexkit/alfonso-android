package io.cortexkit.alfonso.chat

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.setup.QuietKind
import io.cortexkit.alfonso.ui.ChatFieldNote
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.ChatWords
import io.cortexkit.alfonso.words.SetupWords
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test

@OptIn(ExperimentalTestApi::class)
class SleepingTest : ScreenTest() {
    private val page = Shown(conversation, facts.copy(stillAsleep = true))
    private val refusal = "The request didn’t reach the computer. Nothing changed."

    @Before
    fun beginsAnew() = LastChat.forget()

    @Composable
    private fun Sleeping(refused: Boolean = false, onWake: () -> Unit = {}) = Chat(page, note = {
        val words = if (refused) own(refusal) else say(ChatWords.stillAsleep("Juniper"))
        ChatFieldNote(words, say(SetupWords.endQuiet(QuietKind.Sleep, "Juniper")), Press.Yes, onWake)
    })

    @Test
    fun `the sleeping notice has room above the field and the action does not move when refused`() {
        var refused by mutableStateOf(false)
        var requested = 0
        looks("chat-still-asleep", Display.all + Display.LargeDark) { Sleeping() }
        screen({ Sleeping(refused) { requested++ } }, Display.LargeDark) {
            val wake = onNodeWithText("Wake Juniper")
            val before = wake.fetchSemanticsNode().boundsInRoot
            wake.performTouchInput { click() }
            refused = true
            waitForIdle()
            onNodeWithText(refusal).assertExists()
            assertEquals(before, wake.fetchSemanticsNode().boundsInRoot)
            assertEquals(1, requested)
        }
    }
}

package io.cortexkit.alfonso.chat

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.chat.Admission
import io.cortexkit.alfonso.bridge.chat.AdmissionPage
import io.cortexkit.alfonso.bridge.chat.Shows
import io.cortexkit.alfonso.bridge.chat.Why
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test

@OptIn(ExperimentalTestApi::class)
class AdmissionTest : ScreenTest() {
    private val folder = Admission.Explained(
        sentence("The project folder still needs approval after the restore."),
        sentence("Approve the project folder or choose its current location."), AdmissionPage.Folders("studio"),
    )
    private val missing = Admission.Explained(
        sentence("This Fonso can’t answer because its chat is missing after the restore."),
        sentence("Restore a backup that includes the chat or hire a new Fonso for the work."), null,
    )
    private val replaced = Admission.Explained(
        sentence("Another computer took over. Messages are answered there now."),
        sentence("Continue on the replacement computer."), AdmissionPage.Computers,
    )

    @Before
    fun starts() = LastChat.forget()

    @Composable
    private fun WithReason(why: Admission?, open: (AdmissionPage) -> Unit = {}) {
        Chat(Shown(conversation, facts.copy(admission = why)), note = why?.let { { AdmissionNote(it, open = open) } })
    }

    @Test
    fun `restore reasons above a conversation`() {
        looks("admission-folder", Display.all + Display.Keyboard) { WithReason(folder) }
        looks("admission-missing", Display.all) { WithReason(missing) }
        looks("admission-replaced", Display.all) { WithReason(replaced) }
    }

    @Test
    fun `a missing session does not leave a loading or empty-chat message beside the explanation`() {
        for (shows in listOf(Shows.Nothing, Shows.NoMessages)) {
            screen({
                Chat(Shown(emptyList(), facts.copy(admission = missing, shows = shows)), note = { AdmissionNote(missing) {} })
            }) {
                onNodeWithText("Reading the chat…").assertDoesNotExist()
                onNodeWithText("No messages yet").assertDoesNotExist()
                onNodeWithText("This Fonso can’t answer because its chat is missing after the restore.").assertExists()
            }
        }
    }

    @Test
    fun `a newer reason shows the status without an action`() {
        var waiting by mutableStateOf(true)
        screen({ WithReason(Admission.Status(waiting)) }) {
            onNodeWithText("Can’t take messages yet").assertExists()
            onNodeWithText("Folder approvals").assertDoesNotExist()
            waiting = false
            waitForIdle()
            onNodeWithText("Can’t take messages").assertExists()
            onNodeWithText("Computers").assertDoesNotExist()
        }
    }

    @Test
    fun `the link changes with the reason and disappears without another message`() {
        val taps = mutableListOf<AdmissionPage>()
        var current by mutableStateOf<Admission?>(folder)
        screen({ WithReason(current) { taps += it } }, Display.Large) {
            onNodeWithText("Folder approvals").performScrollTo().performTouchInput { click() }
            current = replaced
            waitForIdle()
            onNodeWithText("Folder approvals").assertDoesNotExist()
            onNodeWithText("Computers").performScrollTo().performTouchInput { click() }
            current = missing
            waitForIdle()
            onNodeWithText("Computers").assertDoesNotExist()
            val reason = onNodeWithText("This Fonso can’t answer because its chat is missing after the restore.")
            reason.assertExists()
            current = null
            waitForIdle()
            reason.assertDoesNotExist()
        }
        assertEquals(listOf(folder.opens, replaced.opens), taps)
    }

    private fun imported(offersModels: Boolean = true) = Admission.ImportStopped(sentence("The chat’s program can’t use GPT-5.4 mini here."), offersModels)
    private val inTurkish = Admission.ImportStopped(sentence("Sohbeti yürüten program GPT-5.4 mini modelini burada kullanamıyor.", Language.Turkish), true)

    @Composable
    private fun Imported(why: Admission, shows: Shows = Shows.NoMessages, chooses: () -> Unit = {}) =
        Chat(Shown(emptyList(), facts.copy(admission = why, shows = shows)), card = { AdmissionNote(why, chooses) {} })

    @Test
    fun `the card of an imported chat that didn't start`() {
        looks("import-stopped", Display.all) { Imported(imported()) }
        looksInLanguage("import-stopped", "tr", listOf(Display.Light, Display.Small, Display.Large)) { Imported(inTurkish) }
        looks("import-starting", Display.all) { Imported(Admission.ImportStarting) }
        looksInLanguage("import-starting", "tr", listOf(Display.Light, Display.Large)) { Imported(Admission.ImportStarting) }
    }

    @Test
    fun `the card stands in the place of every other word about the empty chat`() {
        for (shows in listOf(Shows.Nothing, Shows.NoMessages, Shows.Trouble(Why.ProgramIsOff("Pi")))) screen({ Imported(imported(), shows) }) {
            onNodeWithText("Its chat didn’t start").assertExists()
            onNodeWithText("Reading the chat…").assertDoesNotExist()
            onNodeWithText("No messages yet").assertDoesNotExist()
        }
    }

    @Test
    fun `the way to the models is there only while a choice would do something`() {
        var chosen = 0
        var now by mutableStateOf<Admission>(imported())
        screen({ Imported(now) { chosen++ } }) {
            onNodeWithText("Choose a model…").performTouchInput { click() }
            waitForIdle()
            assertEquals(1, chosen)
            now = imported(offersModels = false)
            waitForIdle()
            onNodeWithText("Its chat didn’t start").assertExists()
            onNodeWithText("Choose a model…").assertDoesNotExist()
            now = Admission.ImportStarting
            waitForIdle()
            onNodeWithText("The imported chat is being started again.").assertExists()
            onNodeWithText("Its chat didn’t start").assertDoesNotExist()
            onNodeWithText("Choose a model…").assertDoesNotExist()
        }
    }
}

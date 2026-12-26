package io.cortexkit.alfonso.rooms

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.SilentReason
import io.cortexkit.alfonso.bridge.changes.Words
import io.cortexkit.alfonso.bridge.features.MembersPage
import io.cortexkit.alfonso.bridge.members.ComputerChoice
import io.cortexkit.alfonso.bridge.members.Did
import io.cortexkit.alfonso.bridge.members.Joins
import io.cortexkit.alfonso.bridge.members.NotMade
import io.cortexkit.alfonso.bridge.members.Refusal
import io.cortexkit.alfonso.bridge.members.TitleIs
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

@OptIn(ExperimentalTestApi::class)
class NewRoomTest : ScreenTest() {
    private fun looks(name: String, page: MembersPage?, on: List<Display> = listOf(Display.Light)) = looks(name, on) { NewRoomSheet(page, {}, {}) }

    @Test
    fun `a new room`() = looks("253-new-room", newRoom(), Display.all + Display.Keyboard)

    @Test
    fun `the form isn't there yet`() = looks("253-opening", null)

    @Test
    fun `a wrong title, and a computer that is away`() = looks(
        "253-wrong", newRoom(
            title = null, joins = Joins.Open, chosen = emptyList(), titleIs = TitleIs.Empty, reach = Reach.Silent(at(12, 6), SilentReason.NoAnswer),
            computers = listOf(ComputerChoice(studio, answers = false, cannot = false), ComputerChoice(homePc, answers = true, cannot = false)),
        ),
    )

    @Test
    fun `on its way`() = looks("253-creating", newRoom(isCreating = true, canCreate = false))

    @Test
    fun `the computer isn't ready`() = looks("253-not-ready", newRoom(canCreate = false, ended = NotMade.Refused(Refusal.NotReady, null)))

    @Test
    fun `it was refused because of one`() = looks("253-refused", newRoom(ended = NotMade.Refused(Refusal.NotKnownThere, named("Moss")), fonsos = emptyList()))

    @Test
    fun `nobody to invite, on a computer that lets nobody make rooms`() = looks(
        "253-nobody", newRoom(title = null, chosen = emptyList(), fonsos = emptyList(), knowsNobody = true, computers = listOf(ComputerChoice(studio, answers = true, cannot = true))),
    )

    @Test
    fun `everything that can be changed`() {
        val wanted = ArrayList<Did>()
        var closed = 0
        var page by mutableStateOf(newRoom(title = null))
        screen({ NewRoomSheet(page, {
            wanted += it
            if (it == Did.Create) page = newRoom(title = "Signs", joins = Joins.Open, isCreating = true)
        }) { closed++ } }) {
            onNodeWithText("home-pc").performTouchInput { click() }
            onAllNodes(hasSetTextAction())[0].performTextInput("Signs")
            onNodeWithText("Open").performTouchInput { click() }
            onAllNodes(hasSetTextAction())[1].performTextInput("t")
            onNodeWithText("Tally").performTouchInput { click() }
            onNodeWithText("Create room").performTouchInput { click() }
            onNodeWithContentDescription("Close").performTouchInput { click() }
        }
        assertEquals(
            listOf(Did.On(homePc), Did.Title(Words("Signs")), Did.Joins(Joins.Open), Did.Search(Words("t")), Did.Choose(FonsoId("tally")), Did.Create), wanted,
        )
        assertEquals("the room is on its way, so nothing is asked", 1, closed)
    }

    @Test
    fun `leaving a new room only asks for changes to its draft`() {
        for (changesTitle in listOf(false, true)) {
            var title by mutableStateOf<String?>(null)
            var joins by mutableStateOf(Joins.InviteOnly)
            var opened by mutableStateOf(true)
            var closed = 0
            screen({
                if (opened) NewRoomSheet(newRoom(title = title, joins = joins, chosen = emptyList()), {
                    when (it) {
                        is Did.Title -> title = it.words.text
                        is Did.Joins -> joins = it.joins
                        else -> Unit
                    }
                }) { closed++; opened = false }
            }) {
                fun close() {
                    onNodeWithContentDescription("Close").performTouchInput { click() }
                    mainClock.advanceTimeBy(600)
                }
                fun openAgain() {
                    opened = true
                    mainClock.advanceTimeBy(600)
                }
                fun changes() {
                    if (changesTitle) onAllNodes(hasSetTextAction())[0].performTextInput("Signs")
                    else onNodeWithText("Open").performTouchInput { click() }
                    waitForIdle()
                }
                close()
                assertEquals(1, closed)
                openAgain()
                changes()
                close()
                onNodeWithText("Discard your changes?").assertExists()
                onNodeWithText("Keep editing").performTouchInput { click() }
                mainClock.advanceTimeBy(600)
                assertEquals(1, closed)
                if (changesTitle) onAllNodes(hasSetTextAction())[0].performTextReplacement("")
                else onNodeWithText("Invite only").performTouchInput { click() }
                close()
                assertEquals(2, closed)
                openAgain()
                changes()
                close()
                onNodeWithText("Discard").performTouchInput { click() }
                waitForIdle()
                assertEquals(3, closed)
            }
        }
    }

    @Test
    fun `nothing can be changed while it's on its way`() {
        val wanted = ArrayList<Did>()
        screen({ NewRoomSheet(newRoom(isCreating = true, canCreate = false), { wanted += it }) {} }) {
            for (one in listOf("home-pc", "Open", "Tally", "Creating…")) onNodeWithText(one).performTouchInput { click() }
        }
        assertEquals(emptyList<Did>(), wanted)
    }
}

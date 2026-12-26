package io.cortexkit.alfonso.rooms

import androidx.activity.ComponentActivity
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.changes.Words
import io.cortexkit.alfonso.bridge.members.Act
import io.cortexkit.alfonso.bridge.members.Deed
import io.cortexkit.alfonso.bridge.members.Did
import io.cortexkit.alfonso.bridge.members.How
import io.cortexkit.alfonso.bridge.members.Inviting
import io.cortexkit.alfonso.bridge.members.Look
import io.cortexkit.alfonso.bridge.members.Note
import io.cortexkit.alfonso.bridge.members.Refusal
import io.cortexkit.alfonso.bridge.members.RefusedChange
import io.cortexkit.alfonso.bridge.members.RoomPage
import io.cortexkit.alfonso.bridge.rooms.HubTrouble
import io.cortexkit.alfonso.bridge.rooms.Rsvp
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

@OptIn(ExperimentalTestApi::class)
class MembersTest : ScreenTest() {
    private val wren = Inviting(named("Wren"), null)

    private fun looks(name: String, its: RoomPage, on: List<Display> = listOf(Display.Light), before: AndroidComposeUiTest<ComponentActivity>.() -> Unit = {}) =
        looks(name, on, before) { MembersSheet(membersPage(its)) {} }

    @Test
    fun `its members`() = looks("254-members", roomPage(Look.Members, inviting = listOf(wren)), Display.all)

    @Test
    fun `ending it`() = looks("255-ending", roomPage(Look.Members, inviting = listOf(wren)), listOf(Display.Light, Display.Dark)) {
        onNodeWithText("Adjourn room").performScrollTo().performTouchInput { click() }
    }

    @Test
    fun `not all of them are known yet`() = looks("254-reading", roomPage(Look.Members, members = null, mayInvite = false, leave = Act.No, end = Act.No))

    @Test
    fun `everything that can be on its way or refused`() = looks(
        "254-refused",
        roomPage(
            Look.Members, listOf(member("Juniper", isChair = true, rsvp = Rsvp.Declined), member("Moss", remove = Act.UnderWay), member("Tally", remove = Act.No)),
            listOf(Inviting(named("Ember"), HubTrouble.Unreachable)),
            listOf(RefusedChange("s_1", Deed.Invite, named("Wren"), Refusal.NotRightNow), RefusedChange(null, Deed.Leave, null, Refusal.NotAllowed)),
            leave = Act.UnderWay, end = Act.No, note = Note(Deed.Remove, named("Moss"), How.NotKnown),
        ),
    )

    @Test
    fun `what became of a tap`() = looks("254-note", roomPage(Look.Members, five.dropLast(1), note = Note(Deed.Leave, null, How.Done), leave = Act.No))

    @Test
    fun `whom one can invite`() = looks("254-invite", roomPage(Look.Invite, candidates = listOf("Wren")), listOf(Display.Light, Display.Small))

    @Test
    fun `everybody is in it`() = looks("254-invite-none", roomPage(Look.Invite, everybodyIsIn = true))

    @Test
    fun `nothing is open over the room`() {
        screen({ MembersSheet(membersPage()) {} }) { onNodeWithText("5 members").assertDoesNotExist() }
    }

    private fun wants(its: RoomPage, does: AndroidComposeUiTest<ComponentActivity>.() -> Unit): List<Did> {
        val wanted = ArrayList<Did>()
        screen({ MembersSheet(membersPage(its)) { wanted += it } }) { does() }
        return wanted
    }

    @Test
    fun `whoever is removed is asked for first`() {
        val wanted = wants(roomPage(Look.Members)) {
            onNodeWithContentDescription("Remove, Moss").performTouchInput { click() }
            onNodeWithText("Remove Moss from Harbour walk?").assertExists()
            onNodeWithText("Cancel").performTouchInput { click() }
            onNodeWithContentDescription("Remove, Tally").performTouchInput { click() }
            onNodeWithText("Remove Tally").performTouchInput { click() }
        }
        assertEquals(listOf<Did>(Did.Remove(FonsoId("tally"))), wanted)
    }

    @Test
    fun `leaving and ending are asked for first`() {
        val wanted = wants(roomPage(Look.Members)) {
            for (what in listOf("Leave room", "Adjourn room")) {
                onNodeWithText(what).performScrollTo().performTouchInput { click() }
                waitForIdle()
                // The sheet with the question hides everything below it from TalkBack, and from this.
                onNodeWithText(what).performTouchInput { click() }
                waitForIdle()
            }
        }
        assertEquals(listOf(Did.Leave, Did.End), wanted)
    }

    @Test
    fun `inviting, closing, and what was refused`() {
        val refused = listOf(RefusedChange("s_1", Deed.Invite, named("Wren"), Refusal.NotRightNow))
        assertEquals(
            listOf(Did.Look(Look.Invite), Did.Dismiss("s_1"), Did.Look(Look.Nothing)),
            wants(roomPage(Look.Members, refused = refused)) {
                onNodeWithContentDescription("Invite").performTouchInput { click() }
                onNodeWithText("Dismiss").performTouchInput { click() }
                onNodeWithContentDescription("Close").performTouchInput { click() }
            },
        )
        assertEquals(
            listOf(Did.Search(Words("wr")), Did.Invite(FonsoId("wren")), Did.Look(Look.Members)),
            wants(roomPage(Look.Invite, candidates = listOf("Wren"))) {
                onNode(hasSetTextAction()).performTextInput("wr")
                onNodeWithText("Wren").performTouchInput { click() }
                onNodeWithContentDescription("Back").performTouchInput { click() }
            },
        )
    }
}

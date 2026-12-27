package io.cortexkit.alfonso.rooms

import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.changes.Words
import io.cortexkit.alfonso.bridge.features.MembersPage
import io.cortexkit.alfonso.bridge.members.Act
import io.cortexkit.alfonso.bridge.members.Did
import io.cortexkit.alfonso.bridge.members.How
import io.cortexkit.alfonso.bridge.members.Look
import io.cortexkit.alfonso.bridge.members.MemberRow
import io.cortexkit.alfonso.bridge.members.Page
import io.cortexkit.alfonso.bridge.members.RefusedChange
import io.cortexkit.alfonso.bridge.members.RoomPage
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.Beside
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.Failure
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.SearchField
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.Heading
import io.cortexkit.alfonso.words.MemberWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.RoomWords
import io.cortexkit.alfonso.words.Sentence

/** Everything about changing this room, or null when the page is about a new one. */
val MembersPage.ofRoom: RoomPage? get() = (its as? Page.Room)?.roomPage

/** What the person calls the computer that has the room. */
internal fun MembersPage.computerOf(room: RoomPage): ComputerName? = onComputer(room)?.name
private fun MembersPage.onComputer(room: RoomPage) = computers.find { it.key == room.computer }

/** How the Fonsos look that an open sheet names. The core sends the pictures beside the names. */
@Composable
internal fun facesOf(page: MembersPage): (FonsoId?) -> FaceOf {
    val all = remember(page.faces) { page.faces.associate { it.fonso to it.face.shown() } }
    return { all[it] ?: FaceOf(null) }
}

private fun pressOf(act: Act) = if (act == Act.UnderWay) Press.UnderWay else Press.Yes

/** What the person has to say yes to first. */
private sealed interface Asks {
    data class Remove(val who: MemberRow) : Asks
    data object Leave : Asks
    data object End : Asks
}

/**
 * The sheets over a room: who is in it, with what can be done with the room, and whom one can invite. The core says which one is open.
 *
 * Nobody comes into the list or goes from it because of a tap. That's the room's word alone, and until then the tap says that it's under way.
 */
@Composable
fun MembersSheet(page: MembersPage, does: (Did) -> Unit) {
    val its = page.ofRoom ?: return
    if (its.look == Look.Nothing) return
    val invites = its.look == Look.Invite
    val faces = facesOf(page)
    val computer = page.computerOf(its)
    var asked by remember(its.room) { mutableStateOf<Asks?>(null) }
    val members = rememberPage("members of ${its.room.text}")
    val others = rememberPage("others than those of ${its.room.text}")
    var search by remember(invites) { mutableStateOf("") }
    val closes = { does(Did.Look(Look.Nothing)) }
    val toMembers = { does(Did.Look(Look.Members)) }
    ListSheet(
        closes, if (invites) say(R.string.new_room_fonsos) else say(MemberWords.count(its.members)), { RoundButton(Sign.Close, say(R.string.page_close), closes) },
        state = if (invites) others else members,
        above = if (!invites) null else ({
            SearchField(say(R.string.new_room_search), search, {
                search = it
                does(Did.Search(Words(it)))
            })
        }),
        start = when {
            invites -> ({ RoundButton(Sign.Back, say(R.string.page_back), toMembers) })
            its.mayInvite -> ({ RoundButton(Sign.PersonPlus, say(R.string.member_add), { does(Did.Look(Look.Invite)) }) })
            else -> null
        },
        onBack = toMembers.takeIf { invites },
    ) {
        if (invites) candidates(its, faces, does) else everybody(page, its, computer, faces, does) { asked = it }
    }
    // What was asked may not be offered any more by the time somebody says yes.
    val stands = when (val it = asked) {
        null -> null
        is Asks.Remove -> it.takeIf { asks -> its.members?.find { one -> one.key == asks.who.key }?.remove == Act.Offered }
        Asks.Leave -> it.takeIf { its.leave == Act.Offered }
        Asks.End -> it.takeIf { its.end == Act.Offered }
    } ?: return
    val stays = { asked = null }
    when (stands) {
        is Asks.Remove -> AsksFirst(MemberWords.remove(stands.who.name, its.title), MemberWords.removes(stands.who.name), ButtonLook.Danger, stays) { stands.who.fonso?.let { does(Did.Remove(it)) } }
        Asks.Leave -> AsksFirst(MemberWords.leave(its.title), Sentence(R.string.member_leave, null, emptyList()), ButtonLook.Dark, stays) { does(Did.Leave) }
        Asks.End -> AsksFirst(MemberWords.end(its.title), Sentence(R.string.member_adjourn, null, emptyList()), ButtonLook.Danger, stays) { does(Did.End) }
    }
}

/** A question before something that others notice, or that can't be taken back. */
@Composable
internal fun AsksFirst(asks: Heading, yes: Sentence, look: ButtonLook, onClose: () -> Unit, onYes: () -> Unit) = Sheet(
    onClose, say(asks.title), asks.text?.let { say(it) },
    foot = {
        MainButton(say(yes), {
            onClose()
            onYes()
        }, look = look)
        MainButton(say(R.string.cancel), onClose, look = ButtonLook.Plain)
    },
)

private fun PageScope.everybody(page: MembersPage, its: RoomPage, computer: ComputerName?, faces: (FonsoId?) -> FaceOf, does: (Did) -> Unit, asks: (Asks) -> Unit) {
    its.note?.let { note ->
        item("note", "note") {
            val words = say(MemberWords.note(note, its.kind, computer))
            if (note.how is How.Refused || note.how == How.NotKnown) Failure(words) else Box(Modifier.semantics { liveRegion = LiveRegionMode.Polite }) { Note(words) }
        }
    }
    its.refused.forEachIndexed { at, change -> item("refused ${change.sendId ?: at}", "refused") { NotDone(change, computer, does) } }
    for (one in its.inviting) item("inviting ${one.whom.fonso?.text ?: one.whom.name}", "inviting") {
        RowsCard { Row(say(MemberWords.name(one.whom.name)), say(MemberWords.inviting(one)), Start.AFace(faces(one.whom.fonso)), press = Press.UnderWay) }
    }
    val members = its.members
    if (members == null) item("reading") {
        val why = timed { now -> RoomWords.noMembers(page.onComputer(its)?.reach, page.trouble, computer, now) }
        if (why == null) Waiting(say(R.string.room_reading)) else Empty(why, Sign.Away)
    }
    for (one in members.orEmpty()) item("member ${one.key}", "member") { RowsCard { Member(one, faces) { asks(Asks.Remove(one)) } } }
    if (its.leave == Act.No && its.end == Act.No) return
    section(say(R.string.member_actions))
    if (its.leave != Act.No) item("leave", "action") { MainButton(say(R.string.member_leave), { asks(Asks.Leave) }, pressOf(its.leave), ButtonLook.Plain, Sign.Door) }
    if (its.end != Act.No) item("end", "action") { MainButton(say(R.string.member_adjourn), { asks(Asks.End) }, pressOf(its.end), ButtonLook.DangerPlain, Sign.Quiet) }
}

@Composable
private fun Member(one: MemberRow, faces: (FonsoId?) -> FaceOf, onRemove: () -> Unit) {
    val name = say(MemberWords.name(one))
    val below = MemberWords.stands(one)?.let { say(it) }
    val start = if (one.isYou) Start.ALetter(one.name?.takeIf { it.isNotBlank() }?.let(::own) ?: name) else Start.AFace(faces(one.fonso))
    if (one.remove == Act.No) Row(name, below, start)
    else ActionRow(name, Action.Button(say(R.string.member_remove), pressOf(one.remove), ButtonLook.DangerPlain, Sign.PersonMinus, onRemove), below, start)
}

/** Something that the person wanted and the computer has refused, until they have read it. */
@Composable
private fun NotDone(change: RefusedChange, computer: ComputerName?, does: (Did) -> Unit) = Card {
    val words = @Composable { Paragraph(say(MemberWords.refused(change, computer)), tone = Tone.Ink) }
    val id = change.sendId
    if (id == null) words() else Beside({ SmallButton(say(R.string.command_dismiss), { does(Did.Dismiss(id)) }) }) { words() }
}

private fun PageScope.candidates(its: RoomPage, faces: (FonsoId?) -> FaceOf, does: (Did) -> Unit) {
    if (its.candidates.isNotEmpty()) return rowsCard(its.candidates, { it.fonso.text }) { one ->
        Row(own(one.name), start = Start.AFace(faces(one.fonso)), onTap = { does(Did.Invite(one.fonso)) })
    }
    item("nobody") { Note(say(if (its.everybodyIsIn) R.string.member_everybody_in else R.string.new_room_no_match)) }
}

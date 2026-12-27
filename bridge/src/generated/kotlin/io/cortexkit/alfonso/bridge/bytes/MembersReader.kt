// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.changes.Words as WordsOfChanges
import io.cortexkit.alfonso.bridge.flat.InMembersChoice as FlatInMembersChoice
import io.cortexkit.alfonso.bridge.flat.InMembersComputerChoice as FlatInMembersComputerChoice
import io.cortexkit.alfonso.bridge.flat.InMembersDraft as FlatInMembersDraft
import io.cortexkit.alfonso.bridge.flat.InMembersHow as FlatInMembersHow
import io.cortexkit.alfonso.bridge.flat.InMembersHowVariant as FlatInMembersHowVariant
import io.cortexkit.alfonso.bridge.flat.InMembersInviting as FlatInMembersInviting
import io.cortexkit.alfonso.bridge.flat.InMembersMade as FlatInMembersMade
import io.cortexkit.alfonso.bridge.flat.InMembersMemberRow as FlatInMembersMemberRow
import io.cortexkit.alfonso.bridge.flat.InMembersNamed as FlatInMembersNamed
import io.cortexkit.alfonso.bridge.flat.InMembersNewRoomPage as FlatInMembersNewRoomPage
import io.cortexkit.alfonso.bridge.flat.InMembersNotMade as FlatInMembersNotMade
import io.cortexkit.alfonso.bridge.flat.InMembersNotMadeVariant as FlatInMembersNotMadeVariant
import io.cortexkit.alfonso.bridge.flat.InMembersNote as FlatInMembersNote
import io.cortexkit.alfonso.bridge.flat.InMembersOpen as FlatInMembersOpen
import io.cortexkit.alfonso.bridge.flat.InMembersOpenVariant as FlatInMembersOpenVariant
import io.cortexkit.alfonso.bridge.flat.InMembersPage as FlatInMembersPage
import io.cortexkit.alfonso.bridge.flat.InMembersPageVariant as FlatInMembersPageVariant
import io.cortexkit.alfonso.bridge.flat.InMembersRefusal as FlatInMembersRefusal
import io.cortexkit.alfonso.bridge.flat.InMembersRefusalVariant as FlatInMembersRefusalVariant
import io.cortexkit.alfonso.bridge.flat.InMembersRefusedChange as FlatInMembersRefusedChange
import io.cortexkit.alfonso.bridge.flat.InMembersRepair as FlatInMembersRepair
import io.cortexkit.alfonso.bridge.flat.InMembersRepairEnd as FlatInMembersRepairEnd
import io.cortexkit.alfonso.bridge.flat.InMembersRepairEndVariant as FlatInMembersRepairEndVariant
import io.cortexkit.alfonso.bridge.flat.InMembersRoomPage as FlatInMembersRoomPage
import io.cortexkit.alfonso.bridge.members.Act as ActOfMembers
import io.cortexkit.alfonso.bridge.members.Choice as ChoiceOfMembers
import io.cortexkit.alfonso.bridge.members.ComputerChoice as ComputerChoiceOfMembers
import io.cortexkit.alfonso.bridge.members.Deed as DeedOfMembers
import io.cortexkit.alfonso.bridge.members.Draft as DraftOfMembers
import io.cortexkit.alfonso.bridge.members.How as HowOfMembers
import io.cortexkit.alfonso.bridge.members.Inviting as InvitingOfMembers
import io.cortexkit.alfonso.bridge.members.Joins as JoinsOfMembers
import io.cortexkit.alfonso.bridge.members.Look as LookOfMembers
import io.cortexkit.alfonso.bridge.members.Made as MadeOfMembers
import io.cortexkit.alfonso.bridge.members.MemberRow as MemberRowOfMembers
import io.cortexkit.alfonso.bridge.members.Named as NamedOfMembers
import io.cortexkit.alfonso.bridge.members.NewRoomPage as NewRoomPageOfMembers
import io.cortexkit.alfonso.bridge.members.NotMade as NotMadeOfMembers
import io.cortexkit.alfonso.bridge.members.Note as NoteOfMembers
import io.cortexkit.alfonso.bridge.members.Open as OpenOfMembers
import io.cortexkit.alfonso.bridge.members.Page as PageOfMembers
import io.cortexkit.alfonso.bridge.members.Refusal as RefusalOfMembers
import io.cortexkit.alfonso.bridge.members.RefusedChange as RefusedChangeOfMembers
import io.cortexkit.alfonso.bridge.members.Repair as RepairOfMembers
import io.cortexkit.alfonso.bridge.members.RepairEnd as RepairEndOfMembers
import io.cortexkit.alfonso.bridge.members.RoomPage as RoomPageOfMembers
import io.cortexkit.alfonso.bridge.members.TitleIs as TitleIsOfMembers

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class MembersReader(private val all: DownReader) {
    private val inMembersDraftFonsos = FlatInMembersNamed()
    private val inMembersHowRefusedWhy = FlatInMembersRefusal()
    private val inMembersInvitingWhom = FlatInMembersNamed()
    private val inMembersNewRoomPageComputers = FlatInMembersComputerChoice()
    private val inMembersNewRoomPageDraft = FlatInMembersDraft()
    private val inMembersNewRoomPageEnded = FlatInMembersNotMade()
    private val inMembersNewRoomPageFonsos = FlatInMembersChoice()
    private val inMembersNotMadeRefusedWhom = FlatInMembersNamed()
    private val inMembersNotMadeRefusedWhy = FlatInMembersRefusal()
    private val inMembersNoteHow = FlatInMembersHow()
    private val inMembersNoteWhom = FlatInMembersNamed()
    private val inMembersOpenNewRoomDraft = FlatInMembersDraft()
    private val inMembersPageMadeMade = FlatInMembersMade()
    private val inMembersPageNewRoomNewRoomPage = FlatInMembersNewRoomPage()
    private val inMembersPageRoomRoomPage = FlatInMembersRoomPage()
    private val inMembersRefusedChangeWhom = FlatInMembersNamed()
    private val inMembersRefusedChangeWhy = FlatInMembersRefusal()
    private val inMembersRepairEndRefusedWhy = FlatInMembersRefusal()
    private val inMembersRepairEnded = FlatInMembersRepairEnd()
    private val inMembersRoomPageCandidates = FlatInMembersChoice()
    private val inMembersRoomPageInviting = FlatInMembersInviting()
    private val inMembersRoomPageMembers = FlatInMembersMemberRow()
    private val inMembersRoomPageNote = FlatInMembersNote()
    private val inMembersRoomPageRefused = FlatInMembersRefusedChange()
    private val inMembersRoomPageRepair = FlatInMembersRepair()

    fun inMembersPage(from: FlatInMembersPage): PageOfMembers = when (val variant = from.variant()) {
        FlatInMembersPageVariant.NewRoom -> PageOfMembers.NewRoom(
            newRoomPage = inMembersNewRoomPage(from.newRoomPage(inMembersPageNewRoomNewRoomPage)),
        )
        FlatInMembersPageVariant.Made -> PageOfMembers.Made(made = inMembersMade(from.made(inMembersPageMadeMade)))
        FlatInMembersPageVariant.Room -> PageOfMembers.Room(
            roomPage = inMembersRoomPage(from.roomPage(inMembersPageRoomRoomPage)),
        )
        else -> throw BadBytes("PageOfMembers $variant")
    }

    fun inMembersNewRoomPage(from: FlatInMembersNewRoomPage): NewRoomPageOfMembers = NewRoomPageOfMembers(
        draft = inMembersDraft(from.draft(inMembersNewRoomPageDraft)),
        titleIs = if (from.hasTitleIs()) inMembersTitleIs(from.titleIs()) else null,
        computer = from.computer()?.let { ComputerKey(it) },
        computers = list(from.computersLength()) { inMembersComputerChoice(from.computers(inMembersNewRoomPageComputers, it)) },
        fonsos = list(from.fonsosLength()) { inMembersChoice(from.fonsos(inMembersNewRoomPageFonsos, it)) },
        knowsNobody = from.knowsNobody(),
        isCreating = from.isCreating(),
        canCreate = from.canCreate(),
        ended = from.ended(inMembersNewRoomPageEnded)?.let { inMembersNotMade(it) },
    )

    fun inMembersDraft(from: FlatInMembersDraft): DraftOfMembers = DraftOfMembers(
        title = from.title()?.let { WordsOfChanges(it) },
        joins = inMembersJoins(from.joins()),
        fonsos = list(from.fonsosLength()) { inMembersNamed(from.fonsos(inMembersDraftFonsos, it)) },
        computer = from.computer()?.let { ComputerKey(it) },
    )

    fun inMembersJoins(number: Int): JoinsOfMembers = JoinsOfMembers.entries[number]

    fun inMembersNamed(from: FlatInMembersNamed): NamedOfMembers = NamedOfMembers(
        fonso = from.fonso()?.let { FonsoId(it) },
        name = from.name(),
    )

    fun inMembersTitleIs(number: Int): TitleIsOfMembers = TitleIsOfMembers.entries[number]

    fun inMembersComputerChoice(from: FlatInMembersComputerChoice): ComputerChoiceOfMembers = ComputerChoiceOfMembers(
        key = ComputerKey(from.key()),
        answers = from.answers(),
        cannot = from.cannot(),
    )

    fun inMembersChoice(from: FlatInMembersChoice): ChoiceOfMembers = ChoiceOfMembers(
        fonso = FonsoId(from.fonso()),
        name = from.name(),
        isChosen = from.isChosen(),
    )

    fun inMembersNotMade(from: FlatInMembersNotMade): NotMadeOfMembers = when (val variant = from.variant()) {
        FlatInMembersNotMadeVariant.Refused -> NotMadeOfMembers.Refused(
            why = inMembersRefusal(from.why(inMembersNotMadeRefusedWhy)),
            whom = from.whom(inMembersNotMadeRefusedWhom)?.let { inMembersNamed(it) },
        )
        FlatInMembersNotMadeVariant.NotKnown -> NotMadeOfMembers.NotKnown
        else -> throw BadBytes("NotMadeOfMembers $variant")
    }

    fun inMembersRefusal(from: FlatInMembersRefusal): RefusalOfMembers = when (val variant = from.variant()) {
        FlatInMembersRefusalVariant.TitleEmpty -> RefusalOfMembers.TitleEmpty
        FlatInMembersRefusalVariant.TitleTooLong -> RefusalOfMembers.TitleTooLong
        FlatInMembersRefusalVariant.NotReady -> RefusalOfMembers.NotReady
        FlatInMembersRefusalVariant.NotKnownThere -> RefusalOfMembers.NotKnownThere
        FlatInMembersRefusalVariant.NotRightNow -> RefusalOfMembers.NotRightNow
        FlatInMembersRefusalVariant.NeedsSharedRoom -> RefusalOfMembers.NeedsSharedRoom
        FlatInMembersRefusalVariant.NotAllowed -> RefusalOfMembers.NotAllowed
        FlatInMembersRefusalVariant.HasEnded -> RefusalOfMembers.HasEnded
        FlatInMembersRefusalVariant.RoomCannot -> RefusalOfMembers.RoomCannot
        FlatInMembersRefusalVariant.Other -> RefusalOfMembers.Other
        FlatInMembersRefusalVariant.NotSent -> RefusalOfMembers.NotSent
        FlatInMembersRefusalVariant.NotStored -> RefusalOfMembers.NotStored(isFull = from.isFull())
        else -> throw BadBytes("RefusalOfMembers $variant")
    }

    fun inMembersMade(from: FlatInMembersMade): MadeOfMembers = MadeOfMembers(
        room = RoomId(from.room()),
        computer = ComputerKey(from.computer()),
        isThere = from.isThere(),
    )

    fun inMembersRoomPage(from: FlatInMembersRoomPage): RoomPageOfMembers = RoomPageOfMembers(
        room = RoomId(from.room()),
        computer = from.computer()?.let { ComputerKey(it) },
        title = from.title(),
        kind = all.rooms.inRoomsRoomKind(from.kind()),
        state = all.rooms.inRoomsRoomState(from.state()),
        look = inMembersLook(from.look()),
        members = if (from.membersVector() == null) null else list(from.membersLength()) { inMembersMemberRow(from.members(inMembersRoomPageMembers, it)) },
        inviting = list(from.invitingLength()) { inMembersInviting(from.inviting(inMembersRoomPageInviting, it)) },
        refused = list(from.refusedLength()) { inMembersRefusedChange(from.refused(inMembersRoomPageRefused, it)) },
        mayInvite = from.mayInvite(),
        candidates = list(from.candidatesLength()) { inMembersChoice(from.candidates(inMembersRoomPageCandidates, it)) },
        everybodyIsIn = from.everybodyIsIn(),
        leave = inMembersAct(from.leave()),
        end = inMembersAct(from.end()),
        note = from.note(inMembersRoomPageNote)?.let { inMembersNote(it) },
        repair = inMembersRepair(from.repair(inMembersRoomPageRepair)),
    )

    fun inMembersLook(number: Int): LookOfMembers = LookOfMembers.entries[number]

    fun inMembersMemberRow(from: FlatInMembersMemberRow): MemberRowOfMembers = MemberRowOfMembers(
        key = from.key(),
        fonso = from.fonso()?.let { FonsoId(it) },
        name = from.name(),
        isYou = from.isYou(),
        isChair = from.isChair(),
        rsvp = all.rooms.inRoomsRsvp(from.rsvp()),
        isPresent = from.isPresent(),
        remove = inMembersAct(from.remove()),
    )

    fun inMembersAct(number: Int): ActOfMembers = ActOfMembers.entries[number]

    fun inMembersInviting(from: FlatInMembersInviting): InvitingOfMembers = InvitingOfMembers(
        whom = inMembersNamed(from.whom(inMembersInvitingWhom)),
        waitsFor = if (from.hasWaitsFor()) all.rooms.inRoomsHubTrouble(from.waitsFor()) else null,
    )

    fun inMembersRefusedChange(from: FlatInMembersRefusedChange): RefusedChangeOfMembers = RefusedChangeOfMembers(
        sendId = from.sendId(),
        deed = inMembersDeed(from.deed()),
        whom = from.whom(inMembersRefusedChangeWhom)?.let { inMembersNamed(it) },
        why = inMembersRefusal(from.why(inMembersRefusedChangeWhy)),
    )

    fun inMembersDeed(number: Int): DeedOfMembers = DeedOfMembers.entries[number]

    fun inMembersNote(from: FlatInMembersNote): NoteOfMembers = NoteOfMembers(
        deed = inMembersDeed(from.deed()),
        whom = from.whom(inMembersNoteWhom)?.let { inMembersNamed(it) },
        how = inMembersHow(from.how(inMembersNoteHow)),
    )

    fun inMembersHow(from: FlatInMembersHow): HowOfMembers = when (val variant = from.variant()) {
        FlatInMembersHowVariant.Done -> HowOfMembers.Done
        FlatInMembersHowVariant.Already -> HowOfMembers.Already
        FlatInMembersHowVariant.Refused -> HowOfMembers.Refused(why = inMembersRefusal(from.why(inMembersHowRefusedWhy)))
        FlatInMembersHowVariant.NotKnown -> HowOfMembers.NotKnown
        else -> throw BadBytes("HowOfMembers $variant")
    }

    fun inMembersRepair(from: FlatInMembersRepair): RepairOfMembers = RepairOfMembers(
        act = inMembersAct(from.act()),
        isRebuilding = from.isRebuilding(),
        ended = from.ended(inMembersRepairEnded)?.let { inMembersRepairEnd(it) },
    )

    fun inMembersRepairEnd(from: FlatInMembersRepairEnd): RepairEndOfMembers = when (val variant = from.variant()) {
        FlatInMembersRepairEndVariant.KeptLocal -> RepairEndOfMembers.KeptLocal
        FlatInMembersRepairEndVariant.NotNeeded -> RepairEndOfMembers.NotNeeded
        FlatInMembersRepairEndVariant.AlreadyRunning -> RepairEndOfMembers.AlreadyRunning
        FlatInMembersRepairEndVariant.Refused -> RepairEndOfMembers.Refused(why = inMembersRefusal(from.why(inMembersRepairEndRefusedWhy)))
        FlatInMembersRepairEndVariant.NotKnown -> RepairEndOfMembers.NotKnown
        else -> throw BadBytes("RepairEndOfMembers $variant")
    }

    fun inMembersOpen(from: FlatInMembersOpen): OpenOfMembers = when (val variant = from.variant()) {
        FlatInMembersOpenVariant.NewRoom -> OpenOfMembers.NewRoom(draft = inMembersDraft(from.draft(inMembersOpenNewRoomDraft)))
        FlatInMembersOpenVariant.Room -> OpenOfMembers.Room(room = RoomId(from.room()))
        else -> throw BadBytes("OpenOfMembers $variant")
    }
}

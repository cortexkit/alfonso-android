// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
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
import io.cortexkit.alfonso.bridge.members.Choice as ChoiceOfMembers
import io.cortexkit.alfonso.bridge.members.ComputerChoice as ComputerChoiceOfMembers
import io.cortexkit.alfonso.bridge.members.Draft as DraftOfMembers
import io.cortexkit.alfonso.bridge.members.How as HowOfMembers
import io.cortexkit.alfonso.bridge.members.Inviting as InvitingOfMembers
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

/** Each function puts one value into the buffer and returns its place there. */
internal class MembersDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inMembersPage(from: PageOfMembers): Int = when (from) {
        is PageOfMembers.NewRoom -> {
            val newRoomPage = inMembersNewRoomPage(from.newRoomPage)
            FlatInMembersPage.startInMembersPage(to)
            FlatInMembersPage.addVariant(to, FlatInMembersPageVariant.NewRoom)
            FlatInMembersPage.addNewRoomPage(to, newRoomPage)
            FlatInMembersPage.endInMembersPage(to)
        }
        is PageOfMembers.Made -> {
            val made = inMembersMade(from.made)
            FlatInMembersPage.startInMembersPage(to)
            FlatInMembersPage.addVariant(to, FlatInMembersPageVariant.Made)
            FlatInMembersPage.addMade(to, made)
            FlatInMembersPage.endInMembersPage(to)
        }
        is PageOfMembers.Room -> {
            val roomPage = inMembersRoomPage(from.roomPage)
            FlatInMembersPage.startInMembersPage(to)
            FlatInMembersPage.addVariant(to, FlatInMembersPageVariant.Room)
            FlatInMembersPage.addRoomPage(to, roomPage)
            FlatInMembersPage.endInMembersPage(to)
        }
    }

    fun inMembersNewRoomPage(from: NewRoomPageOfMembers): Int {
        val draft = inMembersDraft(from.draft)
        val computer = from.computer?.let { text(it.text) } ?: 0
        val computers = places(from.computers) { inMembersComputerChoice(it) }
        val fonsos = places(from.fonsos) { inMembersChoice(it) }
        val ended = from.ended?.let { inMembersNotMade(it) } ?: 0
        FlatInMembersNewRoomPage.startInMembersNewRoomPage(to)
        FlatInMembersNewRoomPage.addDraft(to, draft)
        from.titleIs?.let { present { FlatInMembersNewRoomPage.addTitleIs(to, it.ordinal) } }
        FlatInMembersNewRoomPage.addComputer(to, computer)
        FlatInMembersNewRoomPage.addComputers(to, computers)
        FlatInMembersNewRoomPage.addFonsos(to, fonsos)
        FlatInMembersNewRoomPage.addKnowsNobody(to, from.knowsNobody)
        FlatInMembersNewRoomPage.addIsCreating(to, from.isCreating)
        FlatInMembersNewRoomPage.addCanCreate(to, from.canCreate)
        FlatInMembersNewRoomPage.addEnded(to, ended)
        return FlatInMembersNewRoomPage.endInMembersNewRoomPage(to)
    }

    fun inMembersDraft(from: DraftOfMembers): Int {
        val title = from.title?.let { text(it.text) } ?: 0
        val fonsos = places(from.fonsos) { inMembersNamed(it) }
        val computer = from.computer?.let { text(it.text) } ?: 0
        FlatInMembersDraft.startInMembersDraft(to)
        FlatInMembersDraft.addTitle(to, title)
        FlatInMembersDraft.addJoins(to, from.joins.ordinal)
        FlatInMembersDraft.addFonsos(to, fonsos)
        FlatInMembersDraft.addComputer(to, computer)
        return FlatInMembersDraft.endInMembersDraft(to)
    }

    fun inMembersNamed(from: NamedOfMembers): Int {
        val fonso = from.fonso?.let { text(it.text) } ?: 0
        val name = from.name?.let { text(it) } ?: 0
        FlatInMembersNamed.startInMembersNamed(to)
        FlatInMembersNamed.addFonso(to, fonso)
        FlatInMembersNamed.addName(to, name)
        return FlatInMembersNamed.endInMembersNamed(to)
    }

    fun inMembersComputerChoice(from: ComputerChoiceOfMembers): Int {
        val key = text(from.key.text)
        FlatInMembersComputerChoice.startInMembersComputerChoice(to)
        FlatInMembersComputerChoice.addKey(to, key)
        FlatInMembersComputerChoice.addAnswers(to, from.answers)
        FlatInMembersComputerChoice.addCannot(to, from.cannot)
        return FlatInMembersComputerChoice.endInMembersComputerChoice(to)
    }

    fun inMembersChoice(from: ChoiceOfMembers): Int {
        val fonso = text(from.fonso.text)
        val name = text(from.name)
        FlatInMembersChoice.startInMembersChoice(to)
        FlatInMembersChoice.addFonso(to, fonso)
        FlatInMembersChoice.addName(to, name)
        FlatInMembersChoice.addIsChosen(to, from.isChosen)
        return FlatInMembersChoice.endInMembersChoice(to)
    }

    fun inMembersNotMade(from: NotMadeOfMembers): Int = when (from) {
        is NotMadeOfMembers.Refused -> {
            val why = inMembersRefusal(from.why)
            val whom = from.whom?.let { inMembersNamed(it) } ?: 0
            FlatInMembersNotMade.startInMembersNotMade(to)
            FlatInMembersNotMade.addVariant(to, FlatInMembersNotMadeVariant.Refused)
            FlatInMembersNotMade.addWhy(to, why)
            FlatInMembersNotMade.addWhom(to, whom)
            FlatInMembersNotMade.endInMembersNotMade(to)
        }
        NotMadeOfMembers.NotKnown -> {
            FlatInMembersNotMade.startInMembersNotMade(to)
            FlatInMembersNotMade.addVariant(to, FlatInMembersNotMadeVariant.NotKnown)
            FlatInMembersNotMade.endInMembersNotMade(to)
        }
    }

    fun inMembersRefusal(from: RefusalOfMembers): Int = when (from) {
        RefusalOfMembers.TitleEmpty -> {
            FlatInMembersRefusal.startInMembersRefusal(to)
            FlatInMembersRefusal.addVariant(to, FlatInMembersRefusalVariant.TitleEmpty)
            FlatInMembersRefusal.endInMembersRefusal(to)
        }
        RefusalOfMembers.TitleTooLong -> {
            FlatInMembersRefusal.startInMembersRefusal(to)
            FlatInMembersRefusal.addVariant(to, FlatInMembersRefusalVariant.TitleTooLong)
            FlatInMembersRefusal.endInMembersRefusal(to)
        }
        RefusalOfMembers.NotReady -> {
            FlatInMembersRefusal.startInMembersRefusal(to)
            FlatInMembersRefusal.addVariant(to, FlatInMembersRefusalVariant.NotReady)
            FlatInMembersRefusal.endInMembersRefusal(to)
        }
        RefusalOfMembers.NotKnownThere -> {
            FlatInMembersRefusal.startInMembersRefusal(to)
            FlatInMembersRefusal.addVariant(to, FlatInMembersRefusalVariant.NotKnownThere)
            FlatInMembersRefusal.endInMembersRefusal(to)
        }
        RefusalOfMembers.NotRightNow -> {
            FlatInMembersRefusal.startInMembersRefusal(to)
            FlatInMembersRefusal.addVariant(to, FlatInMembersRefusalVariant.NotRightNow)
            FlatInMembersRefusal.endInMembersRefusal(to)
        }
        RefusalOfMembers.NeedsSharedRoom -> {
            FlatInMembersRefusal.startInMembersRefusal(to)
            FlatInMembersRefusal.addVariant(to, FlatInMembersRefusalVariant.NeedsSharedRoom)
            FlatInMembersRefusal.endInMembersRefusal(to)
        }
        RefusalOfMembers.NotAllowed -> {
            FlatInMembersRefusal.startInMembersRefusal(to)
            FlatInMembersRefusal.addVariant(to, FlatInMembersRefusalVariant.NotAllowed)
            FlatInMembersRefusal.endInMembersRefusal(to)
        }
        RefusalOfMembers.HasEnded -> {
            FlatInMembersRefusal.startInMembersRefusal(to)
            FlatInMembersRefusal.addVariant(to, FlatInMembersRefusalVariant.HasEnded)
            FlatInMembersRefusal.endInMembersRefusal(to)
        }
        RefusalOfMembers.RoomCannot -> {
            FlatInMembersRefusal.startInMembersRefusal(to)
            FlatInMembersRefusal.addVariant(to, FlatInMembersRefusalVariant.RoomCannot)
            FlatInMembersRefusal.endInMembersRefusal(to)
        }
        RefusalOfMembers.Other -> {
            FlatInMembersRefusal.startInMembersRefusal(to)
            FlatInMembersRefusal.addVariant(to, FlatInMembersRefusalVariant.Other)
            FlatInMembersRefusal.endInMembersRefusal(to)
        }
        RefusalOfMembers.NotSent -> {
            FlatInMembersRefusal.startInMembersRefusal(to)
            FlatInMembersRefusal.addVariant(to, FlatInMembersRefusalVariant.NotSent)
            FlatInMembersRefusal.endInMembersRefusal(to)
        }
        is RefusalOfMembers.NotStored -> {
            FlatInMembersRefusal.startInMembersRefusal(to)
            FlatInMembersRefusal.addVariant(to, FlatInMembersRefusalVariant.NotStored)
            FlatInMembersRefusal.addIsFull(to, from.isFull)
            FlatInMembersRefusal.endInMembersRefusal(to)
        }
    }

    fun inMembersMade(from: MadeOfMembers): Int {
        val room = text(from.room.text)
        val computer = text(from.computer.text)
        FlatInMembersMade.startInMembersMade(to)
        FlatInMembersMade.addRoom(to, room)
        FlatInMembersMade.addComputer(to, computer)
        FlatInMembersMade.addIsThere(to, from.isThere)
        return FlatInMembersMade.endInMembersMade(to)
    }

    fun inMembersRoomPage(from: RoomPageOfMembers): Int {
        val room = text(from.room.text)
        val computer = from.computer?.let { text(it.text) } ?: 0
        val title = from.title?.let { text(it) } ?: 0
        val members = from.members?.let { places(it, evenIfEmpty = true) { inMembersMemberRow(it) } } ?: 0
        val inviting = places(from.inviting) { inMembersInviting(it) }
        val refused = places(from.refused) { inMembersRefusedChange(it) }
        val candidates = places(from.candidates) { inMembersChoice(it) }
        val note = from.note?.let { inMembersNote(it) } ?: 0
        val repair = inMembersRepair(from.repair)
        FlatInMembersRoomPage.startInMembersRoomPage(to)
        FlatInMembersRoomPage.addRoom(to, room)
        FlatInMembersRoomPage.addComputer(to, computer)
        FlatInMembersRoomPage.addTitle(to, title)
        FlatInMembersRoomPage.addKind(to, from.kind.ordinal)
        FlatInMembersRoomPage.addState(to, from.state.ordinal)
        FlatInMembersRoomPage.addLook(to, from.look.ordinal)
        FlatInMembersRoomPage.addMembers(to, members)
        FlatInMembersRoomPage.addInviting(to, inviting)
        FlatInMembersRoomPage.addRefused(to, refused)
        FlatInMembersRoomPage.addMayInvite(to, from.mayInvite)
        FlatInMembersRoomPage.addCandidates(to, candidates)
        FlatInMembersRoomPage.addEverybodyIsIn(to, from.everybodyIsIn)
        FlatInMembersRoomPage.addLeave(to, from.leave.ordinal)
        FlatInMembersRoomPage.addEnd(to, from.end.ordinal)
        FlatInMembersRoomPage.addNote(to, note)
        FlatInMembersRoomPage.addRepair(to, repair)
        return FlatInMembersRoomPage.endInMembersRoomPage(to)
    }

    fun inMembersMemberRow(from: MemberRowOfMembers): Int {
        val key = text(from.key)
        val fonso = from.fonso?.let { text(it.text) } ?: 0
        val name = from.name?.let { text(it) } ?: 0
        FlatInMembersMemberRow.startInMembersMemberRow(to)
        FlatInMembersMemberRow.addKey(to, key)
        FlatInMembersMemberRow.addFonso(to, fonso)
        FlatInMembersMemberRow.addName(to, name)
        FlatInMembersMemberRow.addIsYou(to, from.isYou)
        FlatInMembersMemberRow.addIsChair(to, from.isChair)
        FlatInMembersMemberRow.addRsvp(to, from.rsvp.ordinal)
        FlatInMembersMemberRow.addIsPresent(to, from.isPresent)
        FlatInMembersMemberRow.addRemove(to, from.remove.ordinal)
        return FlatInMembersMemberRow.endInMembersMemberRow(to)
    }

    fun inMembersInviting(from: InvitingOfMembers): Int {
        val whom = inMembersNamed(from.whom)
        FlatInMembersInviting.startInMembersInviting(to)
        FlatInMembersInviting.addWhom(to, whom)
        from.waitsFor?.let { present { FlatInMembersInviting.addWaitsFor(to, it.ordinal) } }
        return FlatInMembersInviting.endInMembersInviting(to)
    }

    fun inMembersRefusedChange(from: RefusedChangeOfMembers): Int {
        val sendId = from.sendId?.let { text(it) } ?: 0
        val whom = from.whom?.let { inMembersNamed(it) } ?: 0
        val why = inMembersRefusal(from.why)
        FlatInMembersRefusedChange.startInMembersRefusedChange(to)
        FlatInMembersRefusedChange.addSendId(to, sendId)
        FlatInMembersRefusedChange.addDeed(to, from.deed.ordinal)
        FlatInMembersRefusedChange.addWhom(to, whom)
        FlatInMembersRefusedChange.addWhy(to, why)
        return FlatInMembersRefusedChange.endInMembersRefusedChange(to)
    }

    fun inMembersNote(from: NoteOfMembers): Int {
        val whom = from.whom?.let { inMembersNamed(it) } ?: 0
        val how = inMembersHow(from.how)
        FlatInMembersNote.startInMembersNote(to)
        FlatInMembersNote.addDeed(to, from.deed.ordinal)
        FlatInMembersNote.addWhom(to, whom)
        FlatInMembersNote.addHow(to, how)
        return FlatInMembersNote.endInMembersNote(to)
    }

    fun inMembersHow(from: HowOfMembers): Int = when (from) {
        HowOfMembers.Done -> {
            FlatInMembersHow.startInMembersHow(to)
            FlatInMembersHow.addVariant(to, FlatInMembersHowVariant.Done)
            FlatInMembersHow.endInMembersHow(to)
        }
        HowOfMembers.Already -> {
            FlatInMembersHow.startInMembersHow(to)
            FlatInMembersHow.addVariant(to, FlatInMembersHowVariant.Already)
            FlatInMembersHow.endInMembersHow(to)
        }
        is HowOfMembers.Refused -> {
            val why = inMembersRefusal(from.why)
            FlatInMembersHow.startInMembersHow(to)
            FlatInMembersHow.addVariant(to, FlatInMembersHowVariant.Refused)
            FlatInMembersHow.addWhy(to, why)
            FlatInMembersHow.endInMembersHow(to)
        }
        HowOfMembers.NotKnown -> {
            FlatInMembersHow.startInMembersHow(to)
            FlatInMembersHow.addVariant(to, FlatInMembersHowVariant.NotKnown)
            FlatInMembersHow.endInMembersHow(to)
        }
    }

    fun inMembersRepair(from: RepairOfMembers): Int {
        val ended = from.ended?.let { inMembersRepairEnd(it) } ?: 0
        FlatInMembersRepair.startInMembersRepair(to)
        FlatInMembersRepair.addAct(to, from.act.ordinal)
        FlatInMembersRepair.addIsRebuilding(to, from.isRebuilding)
        FlatInMembersRepair.addEnded(to, ended)
        return FlatInMembersRepair.endInMembersRepair(to)
    }

    fun inMembersRepairEnd(from: RepairEndOfMembers): Int = when (from) {
        RepairEndOfMembers.KeptLocal -> {
            FlatInMembersRepairEnd.startInMembersRepairEnd(to)
            FlatInMembersRepairEnd.addVariant(to, FlatInMembersRepairEndVariant.KeptLocal)
            FlatInMembersRepairEnd.endInMembersRepairEnd(to)
        }
        RepairEndOfMembers.NotNeeded -> {
            FlatInMembersRepairEnd.startInMembersRepairEnd(to)
            FlatInMembersRepairEnd.addVariant(to, FlatInMembersRepairEndVariant.NotNeeded)
            FlatInMembersRepairEnd.endInMembersRepairEnd(to)
        }
        RepairEndOfMembers.AlreadyRunning -> {
            FlatInMembersRepairEnd.startInMembersRepairEnd(to)
            FlatInMembersRepairEnd.addVariant(to, FlatInMembersRepairEndVariant.AlreadyRunning)
            FlatInMembersRepairEnd.endInMembersRepairEnd(to)
        }
        is RepairEndOfMembers.Refused -> {
            val why = inMembersRefusal(from.why)
            FlatInMembersRepairEnd.startInMembersRepairEnd(to)
            FlatInMembersRepairEnd.addVariant(to, FlatInMembersRepairEndVariant.Refused)
            FlatInMembersRepairEnd.addWhy(to, why)
            FlatInMembersRepairEnd.endInMembersRepairEnd(to)
        }
        RepairEndOfMembers.NotKnown -> {
            FlatInMembersRepairEnd.startInMembersRepairEnd(to)
            FlatInMembersRepairEnd.addVariant(to, FlatInMembersRepairEndVariant.NotKnown)
            FlatInMembersRepairEnd.endInMembersRepairEnd(to)
        }
    }

    fun inMembersOpen(from: OpenOfMembers): Int = when (from) {
        is OpenOfMembers.NewRoom -> {
            val draft = inMembersDraft(from.draft)
            FlatInMembersOpen.startInMembersOpen(to)
            FlatInMembersOpen.addVariant(to, FlatInMembersOpenVariant.NewRoom)
            FlatInMembersOpen.addDraft(to, draft)
            FlatInMembersOpen.endInMembersOpen(to)
        }
        is OpenOfMembers.Room -> {
            val room = text(from.room.text)
            FlatInMembersOpen.startInMembersOpen(to)
            FlatInMembersOpen.addVariant(to, FlatInMembersOpenVariant.Room)
            FlatInMembersOpen.addRoom(to, room)
            FlatInMembersOpen.endInMembersOpen(to)
        }
    }
}

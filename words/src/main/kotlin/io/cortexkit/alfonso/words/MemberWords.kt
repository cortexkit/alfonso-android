package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.Refused
import io.cortexkit.alfonso.bridge.members.Deed
import io.cortexkit.alfonso.bridge.members.How
import io.cortexkit.alfonso.bridge.members.Inviting
import io.cortexkit.alfonso.bridge.members.Joins
import io.cortexkit.alfonso.bridge.members.MemberRow
import io.cortexkit.alfonso.bridge.members.Named
import io.cortexkit.alfonso.bridge.members.NotMade
import io.cortexkit.alfonso.bridge.members.Note
import io.cortexkit.alfonso.bridge.members.Refusal
import io.cortexkit.alfonso.bridge.members.RefusedChange
import io.cortexkit.alfonso.bridge.members.RepairEnd
import io.cortexkit.alfonso.bridge.members.TitleIs
import io.cortexkit.alfonso.bridge.rooms.RoomKind
import io.cortexkit.alfonso.bridge.rooms.Rsvp

/** The words for making a room, for who is in it, and for what the person can do with it. The computer in them is the one that has the room. */
object MemberWords {
    // ---- A new room ----

    fun title(wrong: TitleIs): Sentence = when (wrong) {
        TitleIs.Empty -> say(R.string.new_room_title_empty)
        TitleIs.TooLong -> say(R.string.new_room_title_long)
    }

    fun joins(joins: Joins): Sentence = when (joins) {
        Joins.InviteOnly -> say(R.string.new_room_invited)
        Joins.Open -> say(R.string.new_room_open)
    }

    /** What that means, below the choice. */
    fun joinsMeans(joins: Joins): Sentence = when (joins) {
        Joins.InviteOnly -> say(R.string.new_room_invited_says)
        Joins.Open -> say(R.string.new_room_open_says)
    }

    /** Above the list of the Fonsos: how many are chosen, as soon as one is. */
    fun invites(chosen: Int): Sentence = if (chosen == 0) say(R.string.new_room_fonsos) else say(R.string.new_room_fonsos_chosen, number(chosen.toLong()))

    /** Below a computer that surely lets nobody make a room from a phone. */
    fun cannot(computer: ComputerName?): Sentence = say(R.string.new_room_cannot, computer.calledComputer())

    /** Why there's no room after a try. */
    fun notMade(why: NotMade, computer: ComputerName?): Sentence = when (why) {
        is NotMade.Refused -> refusal(why.why, why.whom, null, computer)
        NotMade.NotKnown -> say(R.string.room_not_known)
    }

    // ---- Who is in a room ----

    /** "6 members". Null as long as not all of them are known. */
    fun count(members: List<MemberRow>?): Sentence = if (members == null) say(R.string.room_members) else count(R.plurals.member_count, members.size.toLong())

    fun name(member: MemberRow): Sentence = if (member.isYou) say(R.string.talk_you) else name(member.name)

    fun name(name: String?): Sentence = say(R.string.name_alone, nameOf(name) ?: words(R.string.room_someone))

    /** Below the name: "Chair · Invited". Null when there's nothing to say. */
    fun stands(member: MemberRow): Sentence? {
        val rsvp = when (member.rsvp) {
            Rsvp.Accepted -> null
            Rsvp.Invited -> say(R.string.member_invited)
            Rsvp.Declined -> say(R.string.member_declined)
        }
        return if (member.isChair) say(R.string.member_chair).then(rsvp) else rsvp
    }

    /** Below the name of somebody who was invited and isn't in it yet. */
    fun inviting(one: Inviting): Sentence = say(if (one.waitsFor == null) R.string.member_inviting else R.string.member_inviting_waits)

    fun refused(change: RefusedChange, computer: ComputerName?): Sentence = refusal(change.why, change.whom, change.deed, computer)

    /** What has become of the last tap. */
    fun note(note: Note, kind: RoomKind, computer: ComputerName?): Sentence {
        val whom = nameOf(note.whom?.name) ?: words(R.string.room_someone)
        return when (val how = note.how) {
            How.Done -> when (note.deed) {
                Deed.Invite -> say(if (kind == RoomKind.Meeting) R.string.member_was_invited else R.string.member_was_added, whom)
                Deed.Remove -> say(R.string.member_was_removed, whom)
                Deed.Leave -> say(R.string.member_you_left)
                Deed.End -> say(R.string.member_has_ended)
            }
            How.Already -> when (note.deed) {
                Deed.Invite -> say(R.string.member_is_in, whom)
                Deed.Remove -> say(R.string.member_is_out, whom)
                Deed.Leave -> say(R.string.member_you_left)
                Deed.End -> say(R.string.member_ended_before)
            }
            is How.Refused -> refusal(how.why, note.whom, note.deed, computer)
            How.NotKnown -> notKnown(computer)
        }
    }

    // ---- What is asked before something is done ----

    fun remove(whom: String?, room: String?): Heading = (nameOf(whom) ?: words(R.string.room_someone)).let { name ->
        val title = nameOf(room)?.let { say(R.string.member_remove_title, name, it) } ?: say(R.string.member_remove_title_unknown, name)
        Heading(title, say(R.string.member_remove_text, name))
    }

    /** The button below it. */
    fun removes(whom: String?): Sentence = say(R.string.member_remove_yes, nameOf(whom) ?: words(R.string.room_someone))

    fun leave(room: String?) = Heading(
        nameOf(room)?.let { say(R.string.member_leave_title, it) } ?: say(R.string.member_leave_title_unknown), say(R.string.member_leave_text),
    )

    fun end(room: String?) = Heading(
        nameOf(room)?.let { say(R.string.member_adjourn_title, it) } ?: say(R.string.member_adjourn_title_unknown), say(R.string.member_adjourn_text),
    )
    fun repair(computer: ComputerName?) = Heading(say(R.string.member_repair_title), say(R.string.member_repair_text, computer.calledComputer(), computer.calledComputer()))

    // ---- The repair ----

    fun repairing(computer: ComputerName?): Sentence = say(R.string.member_repairing, computer.calledComputer())

    fun repaired(end: RepairEnd, computer: ComputerName?): Sentence = when (end) {
        RepairEnd.KeptLocal -> say(R.string.member_repaired, computer.calledComputer())
        RepairEnd.NotNeeded -> say(R.string.member_no_repair)
        RepairEnd.AlreadyRunning -> say(R.string.member_repair_runs)
        is RepairEnd.Refused -> refusal(end.why, null, null, computer)
        RepairEnd.NotKnown -> notKnown(computer)
    }

    private fun notKnown(computer: ComputerName?) = say(R.string.member_not_known, computer.calledComputer())

    /**
     * Why something wasn't done.
     *
     * @param whom whom it was about, if that's certain. A sentence about a Fonso that nobody can name would help nobody, so there's another one then.
     */
    private fun refusal(why: Refusal, whom: Named?, deed: Deed?, computer: ComputerName?): Sentence {
        val name = nameOf(whom?.name)
        val other = say(R.string.member_failed)
        return when (why) {
            Refusal.TitleEmpty -> say(R.string.new_room_title_empty)
            Refusal.TitleTooLong -> say(R.string.new_room_title_long)
            Refusal.NotReady -> say(R.string.new_room_not_ready, computer.calledComputer())
            Refusal.NotKnownThere -> if (name == null) other else say(R.string.member_unknown_there, computer.calledComputer(), name)
            Refusal.NotRightNow -> if (name == null) other else say(R.string.member_not_now, name)
            Refusal.NeedsSharedRoom -> say(R.string.member_needs_shared)
            Refusal.NotAllowed -> when {
                name != null && deed == Deed.Invite -> say(R.string.member_cant_add, name)
                name != null && deed == Deed.Remove -> say(R.string.member_cant_remove, name)
                else -> say(R.string.room_no_right)
            }
            Refusal.HasEnded -> say(R.string.member_ended_before)
            Refusal.RoomCannot -> say(R.string.member_room_cannot)
            Refusal.Other -> other
            Refusal.NotSent -> say(R.string.member_not_sent, computer.calledComputer())
            is Refusal.NotStored -> TapWords.end(End.Refused(if (why.isFull) Refused.StorageFull else Refused.Storage), computer, null)!!
        }
    }
}

package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.members.Deed
import io.cortexkit.alfonso.bridge.members.How
import io.cortexkit.alfonso.bridge.members.Named
import io.cortexkit.alfonso.bridge.members.NotMade
import io.cortexkit.alfonso.bridge.members.Note
import io.cortexkit.alfonso.bridge.members.Refusal
import io.cortexkit.alfonso.bridge.members.RefusedChange
import io.cortexkit.alfonso.bridge.members.RepairEnd
import io.cortexkit.alfonso.bridge.rooms.RoomKind
import org.junit.Assert.assertEquals
import org.junit.Test

class MemberWordsTest {
    private val studio = ComputerName("studio", null)
    private val juniper = Named(FonsoId("a1"), "Juniper")
    private fun text(sentence: Sentence) = Finished.text(sentence)
    private fun note(deed: Deed, how: How, whom: Named? = juniper, kind: RoomKind = RoomKind.Channel) = text(MemberWords.note(Note(deed, whom, how), kind, studio))

    @Test
    fun `what became of a change`() {
        assertEquals("Juniper was added.", note(Deed.Invite, How.Done))
        assertEquals("Juniper was invited.", note(Deed.Invite, How.Done, kind = RoomKind.Meeting))
        assertEquals("Juniper is already a member.", note(Deed.Invite, How.Already))
        assertEquals("Juniper was removed.", note(Deed.Remove, How.Done))
        assertEquals("Juniper isn’t in this room anymore.", note(Deed.Remove, How.Already))
        for (how in listOf(How.Done, How.Already)) assertEquals("You left the room.", note(Deed.Leave, how, null))
        assertEquals("The room has ended.", note(Deed.End, How.Done, null))
        assertEquals("This room has already ended.", note(Deed.End, How.Already, null))
        assertEquals("It’s not known yet whether this worked. The room shows it as soon as studio answers.", note(Deed.End, How.NotKnown, null))
    }

    @Test
    fun `a refusal names a Fonso only when it's certain which one`() {
        fun refused(why: Refusal, deed: Deed, whom: Named? = juniper) = text(MemberWords.refused(RefusedChange("s", deed, whom, why), studio))
        assertEquals("studio doesn’t know Juniper.", refused(Refusal.NotKnownThere, Deed.Invite))
        assertEquals("Juniper can’t be invited right now.", refused(Refusal.NotRightNow, Deed.Invite))
        for (why in listOf(Refusal.NotKnownThere, Refusal.NotRightNow)) assertEquals("The computer couldn’t complete this room action.", refused(why, Deed.Invite, null))
        assertEquals("Juniper can’t be added to this room.", refused(Refusal.NotAllowed, Deed.Invite))
        assertEquals("Juniper can’t be removed from this room.", refused(Refusal.NotAllowed, Deed.Remove))
        assertEquals("You don’t have permission to do that here.", refused(Refusal.NotAllowed, Deed.Leave, null))
        assertEquals("The phone couldn’t reach studio, so nothing was changed.", refused(Refusal.NotSent, Deed.Leave, null))
        assertEquals("The phone’s storage is full, so nothing was sent. Free some space.", refused(Refusal.NotStored(isFull = true), Deed.Leave, null))
    }

    @Test
    fun `a new room and a repair`() {
        assertEquals("Shared rooms aren’t ready on studio yet. Try again in a moment.", text(MemberWords.notMade(NotMade.Refused(Refusal.NotReady, null), studio)))
        assertEquals("This phone can’t make rooms on studio.", text(MemberWords.cannot(studio)))
        assertEquals("It isn’t known whether this room was created", text(MemberWords.notMade(NotMade.NotKnown, studio)))
        assertEquals("Repaired. This room now lives only on studio.", text(MemberWords.repaired(RepairEnd.KeptLocal, studio)))
        assertEquals("Repairing. studio is copying the room again.", text(MemberWords.repairing(studio)))
        assertEquals("Leave this room?", text(MemberWords.leave(null).title))
        assertEquals("Remove Juniper from this room?", text(MemberWords.remove("Juniper", null).title))
        assertEquals("Adjourn this room?", text(MemberWords.end(null).title))
    }
}

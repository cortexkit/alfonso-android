// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.changes.Words as WordsOfChanges
import io.cortexkit.alfonso.bridge.flat.InMembersDid as FlatInMembersDid
import io.cortexkit.alfonso.bridge.flat.InMembersDidVariant as FlatInMembersDidVariant
import io.cortexkit.alfonso.bridge.flat.InMembersDraft as FlatInMembersDraft
import io.cortexkit.alfonso.bridge.flat.InMembersNamed as FlatInMembersNamed
import io.cortexkit.alfonso.bridge.flat.InMembersOpen as FlatInMembersOpen
import io.cortexkit.alfonso.bridge.flat.InMembersOpenVariant as FlatInMembersOpenVariant
import io.cortexkit.alfonso.bridge.members.Did as DidOfMembers
import io.cortexkit.alfonso.bridge.members.Draft as DraftOfMembers
import io.cortexkit.alfonso.bridge.members.Joins as JoinsOfMembers
import io.cortexkit.alfonso.bridge.members.Look as LookOfMembers
import io.cortexkit.alfonso.bridge.members.Named as NamedOfMembers
import io.cortexkit.alfonso.bridge.members.Open as OpenOfMembers

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class MembersUpReader(private val all: UpReader) {
    private val inMembersDraftFonsos = FlatInMembersNamed()
    private val inMembersOpenNewRoomDraft = FlatInMembersDraft()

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

    fun inMembersLook(number: Int): LookOfMembers = LookOfMembers.entries[number]

    fun inMembersOpen(from: FlatInMembersOpen): OpenOfMembers = when (val variant = from.variant()) {
        FlatInMembersOpenVariant.NewRoom -> OpenOfMembers.NewRoom(draft = inMembersDraft(from.draft(inMembersOpenNewRoomDraft)))
        FlatInMembersOpenVariant.Room -> OpenOfMembers.Room(room = RoomId(from.room()))
        else -> throw BadBytes("OpenOfMembers $variant")
    }

    fun inMembersDid(from: FlatInMembersDid): DidOfMembers = when (val variant = from.variant()) {
        FlatInMembersDidVariant.Title -> DidOfMembers.Title(words = WordsOfChanges(from.words()))
        FlatInMembersDidVariant.Joins -> DidOfMembers.Joins(joins = inMembersJoins(from.joins()))
        FlatInMembersDidVariant.Choose -> DidOfMembers.Choose(fonso = FonsoId(from.fonso()))
        FlatInMembersDidVariant.On -> DidOfMembers.On(computer = ComputerKey(from.computer()))
        FlatInMembersDidVariant.Create -> DidOfMembers.Create
        FlatInMembersDidVariant.Search -> DidOfMembers.Search(words = WordsOfChanges(from.words()))
        FlatInMembersDidVariant.Look -> DidOfMembers.Look(look = inMembersLook(from.look()))
        FlatInMembersDidVariant.Invite -> DidOfMembers.Invite(fonso = FonsoId(from.fonso()))
        FlatInMembersDidVariant.Remove -> DidOfMembers.Remove(fonso = FonsoId(from.fonso()))
        FlatInMembersDidVariant.Leave -> DidOfMembers.Leave
        FlatInMembersDidVariant.End -> DidOfMembers.End
        FlatInMembersDidVariant.Repair -> DidOfMembers.Repair
        FlatInMembersDidVariant.Dismiss -> DidOfMembers.Dismiss(sendId = from.sendId())
        else -> throw BadBytes("DidOfMembers $variant")
    }
}

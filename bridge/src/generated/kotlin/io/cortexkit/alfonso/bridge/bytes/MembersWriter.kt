// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InMembersDid as FlatInMembersDid
import io.cortexkit.alfonso.bridge.flat.InMembersDidVariant as FlatInMembersDidVariant
import io.cortexkit.alfonso.bridge.flat.InMembersDraft as FlatInMembersDraft
import io.cortexkit.alfonso.bridge.flat.InMembersNamed as FlatInMembersNamed
import io.cortexkit.alfonso.bridge.flat.InMembersOpen as FlatInMembersOpen
import io.cortexkit.alfonso.bridge.flat.InMembersOpenVariant as FlatInMembersOpenVariant
import io.cortexkit.alfonso.bridge.members.Did as DidOfMembers
import io.cortexkit.alfonso.bridge.members.Draft as DraftOfMembers
import io.cortexkit.alfonso.bridge.members.Named as NamedOfMembers
import io.cortexkit.alfonso.bridge.members.Open as OpenOfMembers

/** Each function puts one value into the buffer and returns its place there. */
internal class MembersWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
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

    fun inMembersDid(from: DidOfMembers): Int = when (from) {
        is DidOfMembers.Title -> {
            val words = text(from.words.text)
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.Title)
            FlatInMembersDid.addWords(to, words)
            FlatInMembersDid.endInMembersDid(to)
        }
        is DidOfMembers.Joins -> {
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.Joins)
            FlatInMembersDid.addJoins(to, from.joins.ordinal)
            FlatInMembersDid.endInMembersDid(to)
        }
        is DidOfMembers.Choose -> {
            val fonso = text(from.fonso.text)
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.Choose)
            FlatInMembersDid.addFonso(to, fonso)
            FlatInMembersDid.endInMembersDid(to)
        }
        is DidOfMembers.On -> {
            val computer = text(from.computer.text)
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.On)
            FlatInMembersDid.addComputer(to, computer)
            FlatInMembersDid.endInMembersDid(to)
        }
        DidOfMembers.Create -> {
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.Create)
            FlatInMembersDid.endInMembersDid(to)
        }
        is DidOfMembers.Search -> {
            val words = text(from.words.text)
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.Search)
            FlatInMembersDid.addWords(to, words)
            FlatInMembersDid.endInMembersDid(to)
        }
        is DidOfMembers.Look -> {
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.Look)
            FlatInMembersDid.addLook(to, from.look.ordinal)
            FlatInMembersDid.endInMembersDid(to)
        }
        is DidOfMembers.Invite -> {
            val fonso = text(from.fonso.text)
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.Invite)
            FlatInMembersDid.addFonso(to, fonso)
            FlatInMembersDid.endInMembersDid(to)
        }
        is DidOfMembers.Remove -> {
            val fonso = text(from.fonso.text)
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.Remove)
            FlatInMembersDid.addFonso(to, fonso)
            FlatInMembersDid.endInMembersDid(to)
        }
        DidOfMembers.Leave -> {
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.Leave)
            FlatInMembersDid.endInMembersDid(to)
        }
        DidOfMembers.End -> {
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.End)
            FlatInMembersDid.endInMembersDid(to)
        }
        DidOfMembers.Repair -> {
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.Repair)
            FlatInMembersDid.endInMembersDid(to)
        }
        is DidOfMembers.Dismiss -> {
            val sendId = text(from.sendId)
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.Dismiss)
            FlatInMembersDid.addSendId(to, sendId)
            FlatInMembersDid.endInMembersDid(to)
        }
    }
}

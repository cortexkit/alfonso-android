// Made by rust/phone-mirror from rust/phone-members/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.members

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.changes.Words

/** Which page is opened. */
sealed interface Open {
    /**
     * The sheet "New room", with what stood in it before if Android or a new core has closed it. An empty [Draft]
     * otherwise.
     */
    data class NewRoom(val draft: Draft) : Open

    /**
     * Everything about changing this room. **It opens together with the room's own page and stays open with it,**
     * because "Repair" stands there. The members are a sheet over it, see [Did.Look].
     */
    data class Room(val room: RoomId) : Open
}

/** What the person does. */
sealed interface Did {
    /** New room: the title has changed. The whole text. */
    data class Title(val words: Words) : Did

    /** New room: who can join. */
    data class Joins(val joins: io.cortexkit.alfonso.bridge.members.Joins) : Did

    /** New room: this Fonso comes along, or doesn't any more. */
    data class Choose(val fonso: FonsoId) : Did

    /** New room: this computer makes it. */
    data class On(val computer: ComputerKey) : Did

    /** New room: "Create room". */
    data object Create : Did

    /** In either list of Fonsos: the text in the search has changed. */
    data class Search(val words: Words) : Did

    /** Room: which sheet is open over it. */
    data class Look(val look: io.cortexkit.alfonso.bridge.members.Look) : Did

    /** Room: invites this Fonso, from the list of those who aren't in it. */
    data class Invite(val fonso: FonsoId) : Did

    /** Room: removes this Fonso. The person has said yes to the question. */
    data class Remove(val fonso: FonsoId) : Did

    /** Room: leaves it, after the question. */
    data object Leave : Did

    /** Room: ends it for everybody, after the question. */
    data object End : Did

    /** Room: has it repaired, after the question. */
    data object Repair : Did

    /** Room: "Dismiss" on a change that was refused, by its [RefusedChange.sendId]. */
    data class Dismiss(val sendId: String) : Did
}

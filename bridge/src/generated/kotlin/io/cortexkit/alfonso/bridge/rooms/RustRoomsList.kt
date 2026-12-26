// Made by rust/phone-mirror from rust/phone-rooms/src/list.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.rooms

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.RoomId

/** A row of the list. */
data class ListedRoom(
    /** The room. */
    val room: RoomId,
    /** The computer that serves it. */
    val computer: ComputerKey,
    /** When that computer has answered last, if it's silent. */
    val silentSince: Long?,
    /** The room's title. */
    val title: String?,
    /** What kind of room it is. */
    val kind: RoomKind,
    /** How it stands. */
    val state: RoomState,
    /** When something last happened in it. */
    val at: Long?,
    /** How many members the computer reported, including zero. `null` if it didn't say. */
    val memberCount: Long?,
    /** How many unread posts name the person. `null` for none, and where the computer doesn't count them. */
    val namesYou: Count?,
    /** How many posts are unread, those that name the person among them. */
    val unread: Count?,
    /** Why it doesn't come together with its copies on the other computers. That has a line of its own. */
    val fault: Fault?,
    /** Whether the person may post there now. `null` if the computer didn't say it readably. */
    val canPost: Boolean?,
)

/** A number in a small badge. */
sealed interface Count {
    /** So many, from 1 to 99. */
    data class Exactly(val number: Long) : Count

    /** "99+". */
    data object Over99 : Count
}

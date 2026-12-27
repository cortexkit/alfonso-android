// Made by rust/phone-mirror from rust/phone-views/src/rooms.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.rooms.ListedRoom

/** One line of the list. */
data class RoomLine(
    /** In which part it stands. */
    val part: RoomPart,
    /** The room. */
    val room: RoomEntry,
    /** The computer that it's read from. `null` while only one is paired, because there is nothing to tell apart. */
    val computer: ComputerName?,
) : Keyed {
    override val key: RoomId get() = when (room) {
        is RoomEntry.Making -> room.making.room
        is RoomEntry.Room -> room.room.room
    }
}

/** The parts of the list, from top to bottom. */
enum class RoomPart {
    /** It's being made, or was refused. */
    Making,

    /** Channels, and rooms of a kind that this version of the app doesn't know. */
    Channels,

    /** Meetings. */
    Meetings,

    /** Channels and meetings that have ended. They stand behind a tap. */
    Ended,
}

/** A room in the list. */
sealed interface RoomEntry {
    /** It doesn't exist yet, or never will. It can't be opened. */
    data class Making(val making: io.cortexkit.alfonso.bridge.rooms.Making) : RoomEntry

    /** A room. */
    data class Room(val room: ListedRoom) : RoomEntry
}

/** What stands beside the list of rooms. */
data class RoomListFacts(
    /**
     * Some computer has said which rooms it has, now or before the start of the app. Before that, an empty list doesn't
     * say that there is none.
     */
    val isRead: Boolean,
    /**
     * Every paired computer answers, and has said it since the start of the app. Only then an empty list means "no
     * room".
     */
    val isWhole: Boolean,
    /**
     * A paired computer answers, or is there in a moment. Otherwise no list is on its way, and whoever waits for the
     * first one waits for a computer to come back.
     */
    val mayCome: Boolean,
)

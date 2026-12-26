// Made by rust/phone-mirror from rust/phone-rooms/src/facts.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.rooms

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.RoomId

/** What kind of room it is. */
enum class RoomKind {
    /** It's open until somebody ends it. */
    Channel,

    /** It begins, has turns and ends. */
    Meeting,

    /** A word that this version doesn't know, or none. */
    Unknown,
}

/** How a room stands. */
enum class RoomState {
    /** It goes on. */
    Active,

    /** A meeting that was called and hasn't begun. */
    Convened,

    /** A meeting that is about to begin. */
    Starting,

    /** It was ended. */
    Adjourned,

    /** It was called off. */
    Cancelled,

    /** It was put away. */
    Archived,

    /** A word that this version doesn't know, or none. It isn't taken for ended. */
    Unknown,
}

/**
 * Why a room doesn't come together with its copies on the person's other computers. It takes no posts until it's
 * repaired.
 */
enum class Fault {
    /** Two computers have different events under the same number. */
    Collided,

    /** Some of its events are missing on this computer. */
    Gapped,

    /** A word that this version doesn't know. */
    Unknown,
}

/** Why the hub, where the computers put their shared rooms together, can't be reached for the moment. Posts wait. */
enum class HubTrouble {
    /** There is none yet. */
    NotSetUp,

    /** The computer can't reach it. */
    Unreachable,

    /** It's moving to another computer. */
    Moving,

    /** A word that this version doesn't know. The rooms wait all the same. */
    Unknown,
}

/** How far the making of a room is. */
sealed interface MakingState {
    /** The computer holds the wish, and the room doesn't exist yet. */
    data class OnItsWay(
        /** What it waits for, if that isn't only the next moment. */
        val waitsFor: HubTrouble?,
    ) : MakingState

    /** The room won't come to be. */
    data class Refused(
        /** The computer's code for the reason, such as `already_exists`. It's never shown itself. */
        val reason: String?,
    ) : MakingState

    /** A word that this version doesn't know. */
    data object Unknown : MakingState
}

/** A room that the person has made and that doesn't exist yet, or never will. */
data class Making(
    /** The id that the room will have. */
    val room: RoomId,
    /** The computer that makes it. */
    val computer: ComputerKey,
    /** Its title. */
    val title: String?,
    /** What kind it will be. */
    val kind: RoomKind,
    /** How far it is. */
    val state: MakingState,
    /** The id of the person's command. `rooms.dismiss_rejected` has to name it. */
    val sendId: String?,
)

// Made by rust/phone-mirror from rust/phone-changes/src/rooms.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.changes

/** Creates a room that the person is in. */
data class CreateRoom(
    /** Its title. */
    val title: Words,
    /** The Fonsos that are in it from the beginning. */
    val members: List<Member>,
    /** Every Fonso can join it. Otherwise only those who are invited. */
    val open: Boolean,
)

/** A Fonso, as a room takes it. */
sealed interface Member {
    /** By its id. That is the better way, because two can have the same name. */
    data class Id(val text: String) : Member

    /** By its name. */
    data class Name(val text: String) : Member
}

/** Invites a Fonso. */
data class Invite(
    /** The room. */
    val room: String,
    /** The Fonso. */
    val member: Member,
)

/** Removes a Fonso. */
data class Remove(
    /** The room. */
    val room: String,
    /** The Fonso. */
    val member: Member,
)

/** The person leaves. */
data class Leave(
    /** The room. */
    val room: String,
)

/** Ends a room for everybody. */
data class EndRoom(
    /** The room. */
    val room: String,
)

/** The person agrees to a post. */
data class AgreeToPost(
    /** The room. */
    val room: String,
    /** The post's number in the room. */
    val post: Long,
)

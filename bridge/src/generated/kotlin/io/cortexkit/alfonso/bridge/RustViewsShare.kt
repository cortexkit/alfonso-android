// Made by rust/phone-mirror from rust/phone-views/src/share.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/** A Fonso that takes a message. */
data class ShareFonso(
    /** The Fonso. */
    val fonso: FonsoId,
    /** Its name. */
    val name: String,
    /** The short word beside its name. */
    val tag: String?,
    /** Its picture, the one of the home page, and its color. */
    val face: Face,
    /** The computer it's on. `null` while only one is paired, because there is nothing to tell apart. */
    val computer: ComputerName?,
)

/** A room in which the person may post. */
data class ShareRoom(
    /** The room. */
    val room: RoomId,
    /** The computer through which it's read and written to. */
    val on: ComputerKey,
    /** Its title, if it has one. */
    val title: String?,
    /** The name of that computer. `null` while only one is paired. */
    val computer: ComputerName?,
)

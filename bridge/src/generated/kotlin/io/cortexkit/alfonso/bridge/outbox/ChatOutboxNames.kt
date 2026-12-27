// Made by rust/phone-mirror from alfonso-rules/crates/chat-outbox/src/names.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.outbox

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId

/**
 * A message or a post. It's the id of the person's command, the key of the record and the id under which the computer
 * recognizes a repeat, all in one.
 *
 * The services take 1 to 64 letters, digits, `-` and `_`. A new UUID for each message fits.
 */
@JvmInline
value class MessageId(val text: String)

/** A file that goes with a message, as the app has named it. It stays the same when a photo is made smaller. */
@JvmInline
value class FileId(val text: String)

/** Where a chat is. */
data class Address(
    /** The computer. */
    val computer: ComputerKey,
    /** The harness, which is the program that runs the Fonso, as the computer names it. For example `opencode2`. */
    val harness: String,
    /** The session, as the computer names it. */
    val session: String,
)

/** A room as one computer has it. */
data class Room(
    /** The computer through which the person reads and writes in it. */
    val computer: ComputerKey,
    /** The room's id. */
    val room: String,
)

/** How a message joins what the Fonso is doing. */
enum class Mode {
    /** It joins the turn that is running, or starts one. */
    Steer,

    /** It starts a turn after the one that is running. */
    Queue,
}

/** Whom a message is for, and how it goes there. */
sealed interface To {
    /** A Fonso. The message goes wherever it lives. */
    data class Fonso(
        /** The Fonso. */
        val fonso: FonsoId,
        /**
         * `null` when the chat's facts don't name the mode the person wants. It never changes afterwards, because the
         * service refuses a repeat with another one.
         */
        val mode: Mode?,
    ) : To

    /** A chat whose address never changes, such as a worker's. The chat of a Fonso is named by the Fonso. */
    data class Chat(
        /** The chat. */
        val chat: Address,
        /** See [To.Fonso]. */
        val mode: Mode?,
    ) : To

    /** A room. */
    data class Room(
        /** The room. */
        val room: io.cortexkit.alfonso.bridge.outbox.Room,
        /** The post wakes those whom it addresses at once, also at night. */
        val urgent: Boolean,
        /**
         * The post of the room that it answers, by its number there. The number is the same on every computer that has
         * the room.
         *
         * Nobody looks whether that post is still there. The person has answered it, and the answer says so whatever
         * has become of it.
         */
        val answers: Long?,
    ) : To
}

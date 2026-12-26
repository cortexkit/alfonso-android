// Made by rust/phone-mirror from rust/phone-store/src/words.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/** The field that a draft stands in. It stays the same when the Fonso or the room moves to another computer. */
sealed interface Field {
    /** A message to a Fonso. */
    data class Fonso(val fonso: FonsoId) : Field

    /** A message to a room. */
    data class Room(val room: RoomId) : Field
}

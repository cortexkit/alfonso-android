// Made by rust/phone-mirror from rust/phone-rooms/src/room.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.rooms

/** Where a tap on something that another post names leads. */
sealed interface Way {
    /** To this row. */
    data class Here(val row: RowKey) : Way

    /** The phone hasn't read this part of the room yet. Ask again when the page has changed. */
    data object Coming : Way

    /** Nowhere: there is no such post, or nobody can say where. */
    data object Gone : Way
}

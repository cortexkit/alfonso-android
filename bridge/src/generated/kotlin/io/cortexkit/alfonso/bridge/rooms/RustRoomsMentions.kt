// Made by rust/phone-mirror from rust/phone-rooms/src/mentions.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.rooms

/** Whom the words in the field of a room address. */
enum class Addresses {
    /** Nobody. They read it when they next look. */
    Nobody,

    /** One or several of the members. */
    Members,

    /** Everybody, by `@all`. */
    Everybody,
}

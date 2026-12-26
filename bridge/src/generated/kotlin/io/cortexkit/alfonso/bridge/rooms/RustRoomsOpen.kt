// Made by rust/phone-mirror from rust/phone-rooms/src/open.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.rooms

/** What somebody has said to an invitation. */
enum class Rsvp {
    /** Yes, or nobody had to ask them. */
    Accepted,

    /** Nothing yet, or a word that this version doesn't know. */
    Invited,

    /** No. */
    Declined,
}

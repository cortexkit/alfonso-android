// Made by rust/phone-mirror from alfonso-rules/crates/phone-signed/src/time.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.signed

/** Whose time it is. */
enum class Clock {
    /** The computer's: the time that came with the card, and what has passed since on a clock that nobody can set. */
    Computer,

    /**
     * This phone's own, because the computer didn't say its time. It can be wrong by hours, and only a part of that can
     * be noticed here.
     */
    Phone,
}

/** Whether a yes can still be signed, and by whose clock. */
data class Timing(
    /** How it stands. */
    val state: TimeState,
    /** Whose time says so. A phone whose clock is fast says "over" too early. */
    val by: Clock,
)

/** How it stands with the time. */
enum class TimeState {
    /** It can be signed. */
    Open,

    /** It was made more than five minutes in the future. So this clock is wrong. */
    CheckClock,

    /** The permission itself has ended. */
    PermissionOver,

    /** No computer would take the permission in any more. */
    DeliveryOver,

    /** The card or the vault's request has ended. */
    RequestOver,
}

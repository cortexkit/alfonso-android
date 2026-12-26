// Made by rust/phone-mirror from rust/phone-changes/src/dnd.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.changes

/** Whom it's about. */
sealed interface Whom {
    /** All Fonsos of the computer. */
    data object All : Whom

    /** The Fonso with this id. */
    data class Fonso(val fonso: String) : Whom

    /** The Fonso with this id, and it's put to sleep or woken: nothing at all is delivered to it. */
    data class Asleep(val text: String) : Whom
}

/** Turns it on, or gives it another end. */
data class SetDnd(
    /** For whom. */
    val whom: Whom,
    /** When it ends, in Unix milliseconds. `null` if it stays until somebody turns it off. */
    val until: Long?,
)

/** Turns it off. */
data class ClearDnd(
    /** For whom. */
    val whom: Whom,
)

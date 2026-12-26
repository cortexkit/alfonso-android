// Made by rust/phone-mirror from rust/phone-wire/src/presence.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/** Where the person is. */
sealed interface PersonIs {
    /** They have the app in front of them. */
    data class InFront(
        /** The id of the Fonso whose chat is on the screen, with nothing over it. `null` on every other page. */
        val chatOf: String?,
    ) : PersonIs

    /** They look at something else, or at nothing. The phone isn't locked. */
    data object InBack : PersonIs

    /** The phone's screen lock is closed, whatever is behind it. */
    data object Locked : PersonIs
}

// Made by rust/phone-mirror from rust/phone-makeup/src/reading/mod.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.makeup

/** Why the last reading of something has brought nothing. */
sealed interface Trouble {
    /** There was no answer. */
    data object NoAnswer : Trouble

    /** The service has refused it. */
    data class Refused(
        /** The code. */
        val code: String,
        /** The code of a closer reason, if there is one. */
        val reason: String?,
    ) : Trouble

    /** The answer can't be read. */
    data object Unreadable : Trouble
}

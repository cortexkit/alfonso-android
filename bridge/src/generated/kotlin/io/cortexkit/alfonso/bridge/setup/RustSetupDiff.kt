// Made by rust/phone-mirror from rust/phone-setup/src/diff.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.setup

/** One line of a changed text. */
sealed interface Line {
    /** It was there before. */
    data class Before(val text: String) : Line

    /** It's there afterwards. */
    data class After(val text: String) : Line
}

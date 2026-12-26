// Made by rust/phone-mirror from rust/phone-commands/src/press.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.commands

/** How the person runs a command. */
data class HowPressed(
    /** They hold the button for `HOLD` milliseconds. Otherwise a tap is enough. */
    val isHeld: Boolean,
    /** Android checks after it that it's the person. */
    val isChecked: Boolean,
)

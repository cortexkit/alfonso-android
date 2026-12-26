// Made by rust/phone-mirror from rust/phone-devices/src/private.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.devices

/**
 * What stands in the field for the code. It's wiped from memory after the comparison.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class Typed(val text: String) {
    override fun toString() = "Typed(..)"
}

/**
 * The 12 digits of a device that is being removed, in three groups of four, to be shown and typed again.
 *
 * There's none of a device that wants to join: the page only says that its code has to be typed from its own screen.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class Digits(val text: String) {
    override fun toString() = "Digits(..)"
}

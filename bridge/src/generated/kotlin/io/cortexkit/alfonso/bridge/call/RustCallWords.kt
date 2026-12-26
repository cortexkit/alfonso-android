// Made by rust/phone-mirror from rust/phone-call/src/words.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.call

/**
 * What was said last, and by whom.
 *
 * `Debug` only says how long it is.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Said(
    /** Who has said it. */
    val side: Side,
    /** The end of it, as much as the page shows. */
    val text: String,
) {
    override fun toString() = "Said(..)"
}

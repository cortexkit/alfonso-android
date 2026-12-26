// Made by rust/phone-mirror from rust/phone-changes/src/words.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.changes

/**
 * Something that the person has written. `Debug` only says how long it is.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class Words(val text: String) {
    override fun toString() = "Words(..)"
}

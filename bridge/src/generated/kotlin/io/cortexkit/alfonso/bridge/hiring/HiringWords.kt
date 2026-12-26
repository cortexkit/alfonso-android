// Made by rust/phone-mirror from rust/phone-hiring/src/words.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.hiring

/**
 * What a person or a Fonso has written. `Debug` only says how long it is. A copy shares the text.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class Words(val text: String) {
    override fun toString() = "Words(..)"
}

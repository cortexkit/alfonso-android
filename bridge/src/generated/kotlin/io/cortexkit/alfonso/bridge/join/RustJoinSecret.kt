// Made by rust/phone-mirror from rust/phone-join/src/secret.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.join

/**
 * A text that must not appear in a log, and is wiped when it's dropped.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class Secret(val text: String) {
    override fun toString() = "Secret(..)"
}

/**
 * The person's email address. The page shows it, but it doesn't belong into a log either.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class Address(val text: String) {
    override fun toString() = "Address(..)"
}

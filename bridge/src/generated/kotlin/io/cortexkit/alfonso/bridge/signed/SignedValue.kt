// Made by rust/phone-mirror from alfonso-rules/crates/phone-signed/src/value.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.signed

/** A value as it stands on the card. */
sealed interface Value {
    /** `null`: it isn't set. */
    data object Null : Value

    /** Yes or no. */
    data class Bool(val on: Boolean) : Value

    /** A number in its own digits. */
    data class Number(val digits: String) : Value

    /** A text. */
    data class Text(val text: String) : Value

    /** A list. */
    data class List(val values: kotlin.collections.List<Value>) : Value

    /** Members with their names, in the card's order. */
    data class Object(val members: kotlin.collections.List<Pair<String, Value>>) : Value

    /** The computer hides it, for example where a password is kept. */
    data class Hidden(
        /**
         * The digest of what is hidden, 64 hex digits. Two of them say whether it changes. `null`: nobody can tell, and
         * the card can only be declined.
         */
        val digest: String?,
    ) : Value
}

/** Whether two values differ. */
enum class Compared {
    /** They do. For two hidden ones, their digests say so. */
    Changed,

    /** They don't. */
    Same,

    /** Something in them is hidden without a digest. */
    NotKnown,
}

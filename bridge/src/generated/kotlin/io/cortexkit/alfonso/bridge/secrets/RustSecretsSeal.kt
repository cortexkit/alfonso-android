// Made by rust/phone-mirror from rust/phone-secrets/src/seal.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.secrets

/** What is wrong with what stands in a field. */
sealed interface ValueTrouble {
    /** It has fewer characters than a Fonso can use. */
    data class TooShort(
        /** So many are needed. */
        val least: Long,
    ) : ValueTrouble

    /** It has more bytes than the vault takes. */
    data class TooLong(
        /** So many are taken. */
        val most: Long,
    ) : ValueTrouble

    /** It holds what a Fonso writes in the place of a secret. */
    data object Placeholder : ValueTrouble

    /** It holds a character that can't be sent in the place that the key goes to. */
    data object CantBeSent : ValueTrouble

    /** It isn't text, or holds a control character. */
    data object NotText : ValueTrouble

    /** The link for one-time codes isn't one. */
    data class Link(val linkTrouble: LinkTrouble) : ValueTrouble
}

/** What is wrong with a link for one-time codes. */
enum class LinkTrouble {
    /** It isn't a link that begins with `otpauth://`. */
    NotALink,

    /** Its codes don't go by the time. */
    NotByTime,

    /** It has the same setting twice. */
    Twice,

    /** It has a setting that the vault doesn't know. */
    UnknownSetting,

    /** Its seed is missing or isn't one. */
    Seed,

    /** Its kind of code is none of SHA1, SHA256 and SHA512. */
    Algorithm,

    /** Its codes don't have six or eight digits. */
    Digits,

    /** They change faster than every 15 seconds or slower than every 120. */
    Period,
}

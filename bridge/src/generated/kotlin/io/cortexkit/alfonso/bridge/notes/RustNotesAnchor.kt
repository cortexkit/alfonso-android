// Made by rust/phone-mirror from rust/phone-notes/src/anchor.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.notes

/** Where a passage stands in a version of the document. */
data class Place(
    /** The line where it begins, counted from one. */
    val firstLine: Long,
    /** The line where it ends. */
    val lastLine: Long,
)

/** Why no note can be written on a passage. */
enum class CannotQuote {
    /** It has more than 4,096 bytes. It's refused and not cut: the quote is what the Fonso reads. */
    TooLong,

    /** It's empty, ends beyond the text, or cuts a letter in two. */
    NotAPassage,
}

// Made by rust/phone-mirror from rust/phone-notes/src/opening.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.notes

/** Why a document can't be opened from its review. */
enum class CannotOpen {
    /**
     * The computer doesn't have the review. If its Fonso runs on another computer by now, that one has it. So the
     * caller asks where the Fonso is, after this answer, and says "gone" only for the computer that has run it since
     * before the question (`SameSince`).
     */
    Gone,

    /** It's on a change of code, or on something that this version doesn't know. */
    NotOnThePhone,

    /** The computer couldn't be asked, or its answer can't be read. */
    NoAnswer,
}

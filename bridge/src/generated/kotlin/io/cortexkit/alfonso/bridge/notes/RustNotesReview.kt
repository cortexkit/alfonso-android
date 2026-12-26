// Made by rust/phone-mirror from rust/phone-notes/src/review.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.notes

import io.cortexkit.alfonso.bridge.FonsoId

/** A note's kind. */
sealed interface Kind {
    /** A comment. */
    data object Comment : Kind

    /** A question. */
    data object Question : Kind

    /** Another wording for the passage. */
    data object Change : Kind

    /** Something that a Fonso has found. */
    data object Finding : Kind

    /** A word that this version doesn't know. */
    data class Other(val word: String) : Kind
}

/** The mark that a note has. */
sealed interface State {
    /** Nobody has settled it. */
    data object Open : State

    /** It's done. */
    data object Done : State

    /** It won't be done. */
    data object WontFix : State

    /** A word that this version doesn't know. */
    data class Other(val word: String) : State
}

/** Who has written something. */
sealed interface Author {
    /** The person, on any of their devices. */
    data object Person : Author

    /** A Fonso. */
    data class Fonso(val fonso: FonsoId?) : Author

    /** Somebody that this version doesn't know. */
    data class Other(val word: String) : Author
}

/** What a computer has kept of one version of the document. */
sealed interface Copy {
    /** All of it, as this artifact. */
    data class Stored(
        /** The artifact's id. */
        val artifact: String,
        /** Its checksum. */
        val sha256: String,
        /** Its size. */
        val bytes: Long,
    ) : Copy

    /** Nothing, because the document was too large. */
    data object TooLarge : Copy

    /**
     * Nothing. The computer's word for the reason, if it says one: `file_unreadable`, `remote_computer`,
     * `version_mismatch` or `not_captured`.
     */
    data class None(val why: String?) : Copy
}

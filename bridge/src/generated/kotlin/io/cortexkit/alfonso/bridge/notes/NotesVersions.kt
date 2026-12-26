// Made by rust/phone-mirror from rust/phone-notes/src/versions.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.notes

/** An earlier version, for the strip above the document. */
data class Version(
    /**
     * The number of the first round that was sent on it. It names the version within its review: when the document goes
     * back to an older text, that is another version with the same checksum.
     */
    val number: Long,
    /** The checksum of its text. */
    val version: String,
    /** When the first notes on it were sent: "Your notes · 13:20". */
    val at: Long?,
    /** What the computer has kept of it. Without a copy the version can be opened all the same, and shows its notes. */
    val copy: Copy,
    /** The notes that were written on it, in their order, at the lines that were written down with them. */
    val notes: List<VersionNote>,
)

/** A note on the version that it was written on. Everything else about it stands in its [Row]. */
data class VersionNote(
    /** The note. */
    val note: NoteKey,
    /** Where it was. */
    val place: Where,
)

/** Where a note was in its own version. */
sealed interface Where {
    /** "Line 8", or "Lines 8–10". */
    data class Lines(
        /** The first line, counted from one. */
        val first: Long,
        /** The last line. */
        val last: Long,
    ) : Where

    /** "Whole file". */
    data object Whole : Where

    /**
     * "Not placed": its quote isn't in its own version, or nobody can say which one of several places it was. That's a
     * fault, and the note isn't put on a place that somebody has guessed.
     */
    data object NotPlaced : Where
}

/** Why the text of an earlier version can't be shown. Its notes can be. */
sealed interface CannotShow {
    /** The computer has kept no copy, for this reason. */
    data class NoCopy(val copy: Copy) : CannotShow

    /** The copy isn't this version. */
    data object Mismatch : CannotShow

    /** It's no text. */
    data object NotText : CannotShow

    /** It's larger than what the app shows itself. */
    data object TooLarge : CannotShow

    /** The computer doesn't have the copy any more. */
    data object Gone : CannotShow

    /** The computer doesn't share it with the phone. */
    data object NotShared : CannotShow

    /** The computer has refused for another reason. */
    data object Refused : CannotShow

    /** The computer doesn't answer. */
    data object NotReachable : CannotShow

    /** It didn't finish loading. */
    data object Interrupted : CannotShow
}

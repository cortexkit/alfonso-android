// Made by rust/phone-mirror from rust/phone-core/src/notes.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.documents.Marked
import io.cortexkit.alfonso.bridge.documents.Spot
import io.cortexkit.alfonso.bridge.notes.Bar
import io.cortexkit.alfonso.bridge.notes.CannotOpen
import io.cortexkit.alfonso.bridge.notes.CannotShow
import io.cortexkit.alfonso.bridge.notes.Document
import io.cortexkit.alfonso.bridge.notes.Draft
import io.cortexkit.alfonso.bridge.notes.DraftId
import io.cortexkit.alfonso.bridge.notes.Earlier
import io.cortexkit.alfonso.bridge.notes.Kept
import io.cortexkit.alfonso.bridge.notes.LastCopy
import io.cortexkit.alfonso.bridge.notes.Marks
import io.cortexkit.alfonso.bridge.notes.NotBegun
import io.cortexkit.alfonso.bridge.notes.NoteKey
import io.cortexkit.alfonso.bridge.notes.ReviewId
import io.cortexkit.alfonso.bridge.notes.Row
import io.cortexkit.alfonso.bridge.notes.RowWindow
import io.cortexkit.alfonso.bridge.notes.SetNumber
import io.cortexkit.alfonso.bridge.notes.Takes
import io.cortexkit.alfonso.bridge.notes.Version
import io.cortexkit.alfonso.bridge.notes.VersionNote
import io.cortexkit.alfonso.bridge.notes.Writes

/** Whose notes are opened. */
sealed interface OpenNotes {
    /** Those on a file that a chat names, or on something that hangs on a question. */
    data class On(val document: Document) : OpenNotes

    /**
     * Those of a review, from an alert or from a question that wants a verdict on a document. The page says which
     * document it is, as soon as that's known.
     */
    data class Review(
        /** The review. */
        val review: ReviewId,
        /** The computer that has sent the alert or the question. It's asked first. */
        val sender: ComputerKey?,
    ) : OpenNotes
}

/**
 * What the person does on the page of a document's notes. The meaning of each stands at the event of the same name in
 * `phone_notes::Event`, where nothing else is said.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface OnNotes {
    /**
     * The person begins a note, on a version for which the page says [TextIs.Shown]. The sheet for it opens at once. If
     * there can't be one, [NotesAbout.notBegun] says so.
     */
    data class Begin(
        /** 128 random bits, or more, as text. It never comes twice. */
        val id: DraftId,
        val kind: Writes,
        val on: Selected,
        /** The version on the screen. */
        val version: String,
    ) : OnNotes {
        override fun toString() = "Begin(..)"
    }

    /**
     * Another kind for a note that isn't sent. Its words stay, also the new wording of a change that is no change for
     * now.
     */
    data class Kind(val note: NoteKey, val kind: Writes) : OnNotes {
        override fun toString() = "Kind(..)"
    }
    data class Answer(
        /** As for a note. */
        val id: DraftId,
        val note: NoteKey,
    ) : OnNotes {
        override fun toString() = "Answer(..)"
    }
    data class Mark(val note: NoteKey, val mark: Marks) : OnNotes {
        override fun toString() = "Mark(..)"
    }

    /**
     * After each keystroke, with the whole text of the field and the [edition][Row.edition] that the draft had on the
     * screen.
     */
    data class Typed(
        val field: io.cortexkit.alfonso.bridge.notes.Field,
        val edition: Long,
        val text: String,
    ) : OnNotes {
        override fun toString() = "Typed(..)"
    }
    data class Discard(val draft: Draft) : OnNotes {
        override fun toString() = "Discard(..)"
    }
    data object SheetClosed : OnNotes
    data class Saw(val note: NoteKey) : OnNotes {
        override fun toString() = "Saw(..)"
    }

    /** "Send to Juniper". */
    data object Send : OnNotes
    data class TakeBack(val set: SetNumber) : OnNotes {
        override fun toString() = "TakeBack(..)"
    }
    data class Delete(val set: SetNumber) : OnNotes {
        override fun toString() = "Delete(..)"
    }
    data object TryNow : OnNotes

    /**
     * An earlier version from the strip, or "Show where this was". It's in [View.Version]. Also "Try again" there, and
     * the switch between the two ways to see it.
     */
    data class OpenVersion(
        /** Its [Version.number][io.cortexkit.alfonso.bridge.notes.Version.number]. */
        val number: Long,
        /** How the person wants to see it. */
        val shows: VersionShows,
        /** The line that has to be on the screen, for "Show where this was". */
        val line: Long?,
    ) : OnNotes {
        override fun toString() = "OpenVersion(..)"
    }
    data object CloseVersion : OnNotes

    /** The sheet of the version has scrolled near the end of its rows. It gets those from this place on. */
    data class VersionRows(val first: Long) : OnNotes {
        override fun toString() = "VersionRows(..)"
    }
}

/** What a note is written on. */
sealed interface Selected {
    /** Everything between two places on the screen, in either order. */
    data class Between(val one: Spot, val other: Spot) : Selected

    /** The whole document. */
    data object Whole : Selected
}

/** What an earlier version is opened for. */
enum class VersionShows {
    /** "As it was". */
    AsItWas,

    /** "Changes since". */
    Changes,
}

/**
 * The content of [View.Notes], or what has changed in it.
 *
 * Whoever has the last state puts each part that is there into its place. A document can have hundreds of notes, and
 * with one more letter only one row comes.
 */
data class NotesNews(
    /** Each input on this page gives it back. */
    val number: Long,
    /** Everything is in it. Whatever the screen had before is gone. */
    val isWhole: Boolean,
    /** Which document it is. */
    val opened: OpenedNotes,
    /** The few facts beside the notes. */
    val about: NotesAbout,
    /** The bar at the bottom. */
    val bar: Bar,
    /**
     * The keys of all notes in their order, if it's another one. The number of a note on the screen is its place in it.
     */
    val order: List<NoteKey>?,
    /** The notes that are new or others than before. */
    val rows: List<NoteRow>,
    /** The earlier versions for the strip, if they are others. */
    val versions: List<Version>?,
)

/** Which document the notes are on. */
sealed interface OpenedNotes {
    /** The review is being read. */
    data object Looking : OpenedNotes

    /** This one. The app opens it, unless it's the page that the person came from. */
    data class On(
        /** The document. */
        val document: Document,
        /** The Fonso that gets the notes. */
        val fonso: FonsoId?,
        /** The version that the last notes were sent on, if a review has said it. */
        val version: String?,
    ) : OpenedNotes

    /** There is none. */
    data class Cannot(val why: CannotOpen) : OpenedNotes
}

/** The small facts of the page. */
data class NotesAbout(
    /** Whether the version on the screen is ready for notes. */
    val text: TextIs,
    /** Whether notes can be written at all. */
    val takes: Takes,
    /** Whether the notes from before are known. */
    val earlier: Earlier,
    /** Whether what was typed is on the storage. */
    val kept: Kept,
    /** The copy of the document that is shown when the document itself isn't there any more. */
    val lastCopy: LastCopy?,
    /**
     * The note at which a page begins that was opened from a review, for example by an alert that the Fonso has
     * answered: the first one with something new. It's said once the answers are there, and stays the same as long as
     * the page is open.
     */
    val beginsAt: NoteKey?,
    /**
     * The note that [OnNotes.Begin] has begun last, by the id that the screen has given it: its sheet opens on the row
     * with this key. The row can come a moment later.
     */
    val begun: Pair<DraftId, NoteKey>?,
    /** Why the last note wasn't begun. It's gone with the next one. */
    val notBegun: Pair<DraftId, NotBegun>?,
)

/** Whether the core has the version that is on the screen. */
sealed interface TextIs {
    /** The page of the document isn't open, or its text isn't there yet. */
    data object None : TextIs

    /** It's being read. */
    data object Coming : TextIs

    /** It's this one, and the tints belong to it. */
    data class Shown(val version: String) : TextIs

    /** The file on the phone isn't what it was said to be, or it's no text. */
    data object CannotRead : TextIs
}

/** One note, and where the screen tints its passage. */
data class NoteRow(
    /** The note. */
    val row: Row,
    /**
     * The parts of the drawn text that belong to its passage. Its number stands beside the first one. Empty when the
     * passage isn't in this version.
     */
    val tint: List<Marked>,
)

/** The content of [View.Version]. Always whole. */
internal data class VersionContent(
    /** The number of the page of notes that it lies over. */
    val number: Long,
    /** The version. `null` when the sheet is closed. */
    val open: OpenVersion?,
)

/** An earlier version that is open. */
data class OpenVersion(
    /** Which one. */
    val version: Version,
    /** What it's opened for. */
    val shows: VersionShows,
    /** What there is of it. */
    val state: VersionIs,
)

/** What there is of an earlier version. */
sealed interface VersionIs {
    /** It's being loaded or compared. */
    data object Coming : VersionIs

    /**
     * There is no text, for this reason. The notes on it are in
     * [Version.notes][io.cortexkit.alfonso.bridge.notes.Version.notes].
     */
    data class Cannot(
        /** Why no copy can be shown. */
        val reason: CannotShow,
        /** Another attempt can have a different result. */
        val canPass: Boolean,
    ) : VersionIs

    /** Rows of it. */
    data class Rows(
        /** So many there are in all. */
        val count: Long,
        /** Some of them, to be put at their place. */
        val window: RowWindow,
        /** The notes that were written on it, in the order of their numbers in the rows. */
        val notes: List<VersionNote>,
    ) : VersionIs

    /** "Nothing changed since this version." */
    data object Unchanged : VersionIs

    /** "This file is too long to show line by line on the phone." */
    data class TooLong(
        /** The notes that were written on it. */
        val notes: List<VersionNote>,
    ) : VersionIs
}

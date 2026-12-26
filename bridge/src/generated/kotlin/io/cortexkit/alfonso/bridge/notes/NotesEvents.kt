// Made by rust/phone-mirror from rust/phone-notes/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.notes

import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.QuestionId

/** A review: what a computer calls the notes on one document, with their answers. */
@JvmInline
value class ReviewId(val text: String)

/** A note in the list. It stays the same when a draft is sent. */
@JvmInline
value class NoteKey(val text: String)

/**
 * Something that the person has begun to write: a note or an answer. The caller makes it up, at random, so that it
 * never comes twice. For a note it goes to the computer, too (`clientNoteId`).
 */
@JvmInline
value class DraftId(val text: String)

/**
 * The number of a set, by which the computer recognizes a repeat (`sendId`). The caller makes it up, at random, so that
 * it never comes twice.
 */
@JvmInline
value class SetNumber(val text: String)

/**
 * A document, whatever its version. It belongs to a Fonso and not to a computer: when the Fonso moves, the notes move
 * along.
 */
sealed interface Document {
    /** A file. */
    data class File(
        /** The Fonso that gets the notes. */
        val fonso: FonsoId,
        /** The file's whole path. */
        val path: String,
    ) : Document

    /**
     * Something attached to a question. The same thing on another question is another document, because its notes go to
     * whoever has asked that question.
     */
    data class Attachment(
        /** The question. */
        val question: QuestionId,
        /** The artifact's id. */
        val artifact: String,
    ) : Document
}

/** A kind of note that a person writes. */
enum class Writes {
    /** "Comment". */
    Comment,

    /** "Ask". */
    Question,

    /** "Suggest change". Its new wording begins with the old words. */
    Change,
}

/**
 * A mark that a person sets on a note. "Won't fix" isn't one of them: only a Fonso says that, with its reason, and the
 * page shows both.
 */
enum class Marks {
    /** "Reopen". */
    Open,

    /** "Mark done". */
    Done,
}

/** A field in which a person types. */
sealed interface Field {
    /** The words of a note. For a change it's the reason, which can be left out. */
    data class Words(val note: NoteKey) : Field

    /** The new wording of a change. Nothing in it means: delete the passage. */
    data class Wording(val note: NoteKey) : Field

    /** An answer. */
    data class Answer(val draft: DraftId) : Field
}

/** Something that a person has written and not sent. */
sealed interface Draft {
    /** A note. */
    data class Note(val note: NoteKey) : Draft

    /** An answer. */
    data class Answer(val draft: DraftId) : Draft

    /** The mark on this note. */
    data class Mark(val note: NoteKey) : Draft
}

/** Why no note was begun. */
sealed interface NotBegun {
    /** The passage can't be quoted. */
    data class Passage(val why: CannotQuote) : NotBegun

    /** Another version is shown by now. */
    data object OtherVersion : NotBegun

    /** This document takes no notes, or the words that were kept can't be read. */
    data object TakesNone : NotBegun

    /** A change needs a passage. */
    data object WholeDocument : NotBegun
}

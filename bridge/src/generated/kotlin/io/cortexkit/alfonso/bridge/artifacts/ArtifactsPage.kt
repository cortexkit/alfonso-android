// Made by rust/phone-mirror from rust/phone-artifacts/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.artifacts

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.documents.Opening
import io.cortexkit.alfonso.bridge.notes.Document
import io.cortexkit.alfonso.bridge.notes.ReviewId
import io.cortexkit.alfonso.bridge.words.Misled

/** The tab "Artifacts" on the page of a Fonso. */
data class Page(
    /** Whether the tab is there at all. It isn't when the computer doesn't have these lists for this phone. */
    val isThere: Boolean,
    /** Whether the list is known. */
    val phase: Phase,
    /** The reviews in which a Fonso has answered since the person has seen them on this phone. */
    val newReplies: List<Row>,
    /** All others. */
    val recent: List<Row>,
    /** How many rows there are in both. */
    val count: Long,
    /** The computer has older ones. */
    val hasMore: Boolean,
    /** Older ones are being read. */
    val isLoadingOlder: Boolean,
    /** The last reading has failed. The rows are older then, or there are none. */
    val hasFailed: Boolean,
)

/** Whether the list is known. */
enum class Phase {
    /** At least one of the two lists has never been here. */
    Reading,

    /** Both have. */
    Read,
}

/** One row. */
data class Row(
    /** Its name in the list. It stays the same as long as the row is there. */
    val key: String,
    /** Its title. */
    val title: String,
    /** What kind of thing it is. */
    val kind: Kind,
    /** What the second line says. */
    val about: About,
    /** When something has happened with it last, in Unix milliseconds of its computer. */
    val at: Long?,
    /** What a tap opens. */
    val opens: Opens,
    /**
     * For a review whose notes this phone can't show: why. So an answer in it stays new. `null` for everything else.
     */
    val withoutNotes: WithoutNotes?,
)

/** The second line of a row. */
sealed interface About {
    /** "3 open notes", "Done · 2 notes" when none of them is open, or "No notes". */
    data class Notes(
        /** So many are open. */
        val open: Long,
        /** So many there are. */
        val all: Long,
    ) : About

    /** "PNG · 412 KB". */
    data class File(
        /** Its type. */
        val short: ShortType,
        /** Its size, if the computer says it. */
        val bytes: Long?,
    ) : About

    /** The host of the address, exactly the one that the browser will ask. `null` if it isn't an address of the web. */
    data class Link(val host: String?) : About
}

/** What a tap on a row opens. */
sealed interface Opens {
    /**
     * The document with its notes. **The review is named, too,** because one document can have several, and only the
     * notes of this one are meant.
     */
    data class Review(
        /** The review. */
        val review: ReviewId,
        /** The computer that has it. */
        val computer: ComputerKey,
        /** The document that it's on. */
        val document: Document,
    ) : Opens

    /** An artifact. */
    data class Artifact(val opening: Opening) : Opens

    /** An artifact that is a finished page of the web, and is shown as one. */
    data class WebPage(val opening: Opening) : Opens

    /** An address in the browser. */
    data class Web(
        /** The address that opens, even if the title names another site. */
        val address: String,
        /** The warning to show if the title and the address name different sites. */
        val misled: Misled?,
    ) : Opens

    /** Nothing that this phone can show. */
    data object Nothing : Opens
}

/** Why the notes of a review can't be shown on this phone. */
enum class WithoutNotes {
    /** It's on a change of code. */
    CodeChange,

    /** It's on an artifact that hangs on no question, and the notes on an artifact are only known together with one. */
    NoQuestion,

    /** It's on something that this version doesn't know, or the computer doesn't say on what. */
    Unknown,
}

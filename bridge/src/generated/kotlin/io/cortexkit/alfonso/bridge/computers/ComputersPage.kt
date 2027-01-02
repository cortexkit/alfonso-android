// Made by rust/phone-mirror from rust/phone-computers/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.computers

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.bridge.words.Written

/** The four pages. They share one answer of each computer, so they're told together. */
data class Page(
    /** Whether they can be pulled down. */
    val pulls: Pulls,
    /** In the list of the computers, above all of them. `null` when no computer has an update. */
    val updatesRow: UpdatesRow?,
    /** In the same list, at the end of the rows of these computers. */
    val list: List<InList>,
    /** What each paired computer has, in the order of pairing. */
    val computers: List<ComputerParts>,
    /** The page with the updates. `null` as long as no computer has ever told of itself. */
    val updates: UpdatesPage?,
)

/** What pulling a page down does. */
enum class Pulls {
    /** Nothing, because no computer can be asked. The page can't be pulled. */
    Not,

    /** The computers are asked anew. */
    Offered,

    /** The person has done it, and the computers are being asked. */
    UnderWay,
}

/** The row that leads to the page with the updates. */
data class UpdatesRow(
    /** "Updates". */
    val title: Sentence,
    /** For which computers. */
    val below: Sentence,
)

/** A few words in a row. */
data class EndWord(
    /** The words. */
    val words: Sentence,
    /** Whether the person should look at it. Then the words are in amber, and otherwise quiet. */
    val needsAttention: Boolean,
)

/** At the end of a computer's row in the list. */
data class InList(
    /** Which computer. */
    val computer: ComputerKey,
    /** The one thing that is most important there. */
    val end: EndWord,
)

/** The parts of CortexKit on one computer: the row on its page, and the page that this row opens. */
data class ComputerParts(
    /** Which computer. */
    val computer: ComputerKey,
    /** "CortexKit", the title of the row and of the page. */
    val name: String,
    /** The version of CortexKit there. `null` when it isn't known. */
    val version: String?,
    /** In the row below the title: what is wrong there, or how much is older than elsewhere. */
    val below: EndWord?,
    /** On the page below the title: on which computer. */
    val on: Sentence,
    /**
     * On the page below that, when what it shows isn't how things are now: since when the computer is off, or why it
     * tells nothing.
     */
    val stands: Sentence?,
    /** The parts. **Without any, the row isn't on the computer's page.** */
    val groups: List<PartsGroup>,
    /** It hasn't told anything yet, and it's being asked. */
    val isAwaited: Boolean,
)

/** Some parts below a heading. There's at least one. */
data class PartsGroup(
    /** The heading. */
    val heading: Sentence,
    /** The parts. */
    val rows: List<PartLine>,
)

/** One part on one computer. */
data class PartLine(
    /** Tells it from every other row of this page. Empty for CortexKit itself. */
    val part: String,
    /** What it's called. The same in every language. */
    val name: String,
    /** Its version, or what stands there for one without a version. */
    val version: Sentence?,
    /** It's older than on another computer. */
    val isOlder: Boolean,
    /** Which computer has the newest version, if this one is older. */
    val newestOn: Sentence?,
    /** What is wrong with it, in the person's language: first that it doesn't run, then why. */
    val wrong: List<Sentence>,
    /** The same in the computer's own words, where there are no others. */
    val served: Served?,
)

/**
 * What a computer has written, in English. It's drawn apart from the app's own words.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Served(
    /** The words. */
    val text: String,
) {
    override fun toString() = "Served(..)"
}

/** The page with the updates. */
data class UpdatesPage(
    /** Its title. */
    val title: Sentence,
    /** Above the computers. */
    val yourComputers: Sentence,
    /** Every paired computer. */
    val computers: List<UpdatesOf>,
    /** Below them: updating all of them, or how far that is. */
    val forAll: UpdatesAll,
    /** This phone couldn't write down what was confirmed or that an update begins. Without that, nothing leaves it. */
    val notStored: NotStored?,
    /** Lies over the page while the person decides which computers are updated. */
    val sheet: UpdateSheet?,
    /** Above what the updates bring. */
    val whatsNew: Sentence,
    /** One row for each part that some computer can update. */
    val new: List<NewPart>,
)

/** A computer on that page. */
data class UpdatesOf(
    /** Which one. */
    val computer: ComputerKey,
    /** At the end of its row: how many updates it has, that it has none, or how far one is. */
    val end: Sentence?,
    /** Below its name, what is too long for the end. */
    val below: Sentence?,
    /**
     * Below that, why the computer has refused what the person confirmed, or to begin. It needs the person, so it's
     * always in amber.
     */
    val refusal: Sentence?,
    /** Below that, the reason in the computer's own words. */
    val served: Served?,
    /** It isn't there, so the row says how long it has been away, as in the list of the computers. */
    val isAway: Boolean,
    /** What stands at the end or below the name needs the person, so it's in amber. */
    val needsAttention: Boolean,
    /**
     * It was asked to take what the person has signed and hasn't answered yet. Then nothing else stands below its name.
     */
    val isAsked: Boolean,
)

/** What stands below the computers. */
sealed interface UpdatesAll {
    /** Nothing, because fewer than two computers can be updated from here. */
    data object Nothing : UpdatesAll

    /** The button that opens the sheet. */
    data class Offered(
        /** What stands on it. */
        val button: Sentence,
    ) : UpdatesAll

    /** Computers are being updated, and nobody has to do anything. */
    data class GoesOn(
        /** That Alfonso may be closed. */
        val mayClose: Sentence,
    ) : UpdatesAll

    /** One computer isn't well after its update, or hasn't come back, and the next one waits for the person. */
    data class AsksToGoOn(
        /** The question. */
        val question: Sentence,
        /** The button that begins the next one all the same. */
        val button: Sentence,
        /** The one in the way. */
        val about: ComputerKey,
        /** The next one. */
        val then: ComputerKey,
        /**
         * Another number for another question, also when it's about the same two. **A press brings the number that
         * stood there when the finger came down.**
         */
        val stamp: Long,
    ) : UpdatesAll

    /** The person has to confirm some of them once more. */
    data class AsksAgain(
        /** Which ones, and why. */
        val question: Sentence,
        /** The button that opens the sheet with exactly these ticked. */
        val button: Sentence,
    ) : UpdatesAll
}

/** Why nothing could be written down. */
enum class NotStored {
    /** The phone's storage is full. */
    Full,

    /** It has refused for another reason. */
    Refused,
}

/** The sheet in which the person decides which computers are updated. */
data class UpdateSheet(
    /** Tells it from every other one of this start of the app. */
    val id: Long,
    /**
     * Another number whenever something else would be signed. **A press brings the number that stood there when the
     * finger came down.**
     */
    val stamp: Long,
    /** The title. */
    val title: Sentence,
    /** What happens then. */
    val whatHappens: Sentence,
    /** The computers, in the order in which they're updated. */
    val computers: List<TickRow>,
    /** The button that begins it. `null` when nothing is ticked: then it can't be pressed. */
    val button: Sentence?,
    /** Android checks the person just now, so nothing can be changed or pressed. */
    val isChecking: Boolean,
    /** The last press came to nothing because this phone couldn't sign. */
    val couldntSign: Boolean,
)

/** A computer in that sheet. */
data class TickRow(
    /** Which one. */
    val computer: ComputerKey,
    /** Its box can be ticked. Otherwise the row is pale. */
    val canBeTicked: Boolean,
    /** It's ticked. */
    val isTicked: Boolean,
    /** How many updates it has, at the end of the row, or why it can't be ticked, below its name. */
    val words: Sentence,
    /** What someone has to do on a computer that can be ticked but doesn't know this phone yet. */
    val asksFirst: Sentence?,
    /** That reason in the computer's own words. */
    val served: Served?,
)

/** A part that can be updated. */
data class NewPart(
    /** Its id, which is there once. */
    val part: String,
    /** What it's called. */
    val name: String,
    /** From which version to which. */
    val versions: Sentence,
    /** Below the name: that what is new stands in the row of another part. */
    val comesWith: Sentence?,
    /** Whether the row can be opened. */
    val opens: Boolean,
    /** What stands below it while it's open. */
    val opened: Opened?,
)

/** What an update brings. */
data class Opened(
    /** A computer is being asked for it. */
    val isAwaited: Boolean,
    /** Each version, the newest first. */
    val notes: List<VersionNotes>,
    /** That older versions have changed something, too. */
    val older: Sentence?,
    /** That it all stands in the row of another part. */
    val comesWith: Sentence?,
    /** Which version each computer has. */
    val others: Sentence?,
)

/**
 * What one version brings.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class VersionNotes(
    /** The version. */
    val version: String,
    /** The computer's words, in English. Nothing in them leads anywhere. */
    val words: Written,
) {
    override fun toString() = "VersionNotes(..)"
}

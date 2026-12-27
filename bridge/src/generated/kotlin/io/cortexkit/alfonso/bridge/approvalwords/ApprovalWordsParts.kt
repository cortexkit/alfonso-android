// Made by rust/phone-mirror from alfonso-rules/crates/approval-words/src/parts.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approvalwords

/** One app sentence. Nested sentences are flattened into these parts. */
data class Sentence(
    /** The app's words and the words or values they surround, in reading order. */
    val parts: List<Part>,
)

/** One piece of a sentence. */
sealed interface Part {
    /** App words, including any spaces and quotation marks that belong beside another part. */
    data class Words(val text: String) : Part

    /** A name the caller can draw differently from the rest of the sentence. */
    data class Name(
        /** The name, with any needed direction isolation. */
        val text: String,
        /** The kind of thing named and, where known, its identity. */
        val of: Whose,
    ) : Part

    /** Outside words, with the quotation marks in the surrounding `Words`. */
    data class Quoted(val text: String) : Part

    /** Outside words that can't be confused with the app's words, such as a plain address. */
    data class Plain(val text: String) : Part

    /** A moment to be rendered by the caller. */
    data class Moment(val moment: io.cortexkit.alfonso.bridge.approvalwords.Moment) : Part

    /** A whole number to be rendered by the caller. */
    data class Number(val number: Long) : Part

    /** An amount of money, written out to the last digit. It's never rounded or written in another way. */
    data class Money(val text: String) : Part
}

/** Whose name this is, for an app that can draw a face or icon beside it. */
sealed interface Whose {
    /** A Fonso, with its id if known. */
    data class Fonso(val id: String?) : Whose

    /** A computer, with its id if known. */
    data class Computer(val id: String?) : Whose

    /** A plugin and its id. */
    data class Plugin(val id: String) : Whose

    /** A program. */
    data object Program : Whose

    /** A service and its id. */
    data class Service(val id: String) : Whose

    /** A project, with its id if known. */
    data class Project(val id: String?) : Whose

    /** A workspace, with its id if known. */
    data class Workspace(val id: String?) : Whose

    /** A name without its own icon. */
    data object Thing : Whose
}

/** A point on one of the two clocks used by an approval page. */
sealed interface Moment {
    /** A countdown on the steady clock. */
    data class Left(
        /** The steady deadline in milliseconds, not a duration. */
        val until: Long,
    ) : Moment

    /** A time of day by the computer's clock. */
    data class At(
        /** Unix milliseconds. */
        val at: Long,
    ) : Moment
}

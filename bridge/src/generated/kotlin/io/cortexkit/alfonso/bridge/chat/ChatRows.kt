// Made by rust/phone-mirror from rust/phone-chat/src/rows/mod.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.chat

/**
 * One step from the page that the screen has to the next one.
 *
 * Done in their order, each finds the rows that it names. `apply` is their plain meaning.
 */
sealed interface Change {
    /** A new row, right after the one with the key `after`, or at the top. */
    data class Put(
        /** The row. */
        val row: Row,
        /** The row before it. */
        val after: String?,
        /**
         * The row that it goes on for, which has had this key until now. That one goes without a change of its own. A
         * list that holds the page still by the key of its first visible row has to follow it here.
         */
        val was: String?,
    ) : Change

    /** The row with this key says something else, in its place. */
    data class Replace(
        /** The row. */
        val row: Row,
    ) : Change

    /** The row with this key goes. */
    data class Remove(
        /** Its key. */
        val key: String,
    ) : Change

    /** Something of the row beside its words is new. The words stay, and `row` comes without them. */
    data class Beside(
        /** The row. */
        val row: Row,
    ) : Change

    /** The words of a row go on, or something of them has changed. */
    data class Words(
        /** The row. */
        val key: String,
        /**
         * The steps from the words that the screen has to the new ones. There are none when only the flow is another.
         */
        val changes: List<io.cortexkit.alfonso.bridge.words.Change>,
        /** How the words go on from here. */
        val flow: Flow,
    ) : Change

    /** The next part of a long text that the person has typed, or of a line of the app. */
    data class Typed(
        /** The row. */
        val key: String,
        /** Where the new part begins, in UTF-16 units. That's always the end of the text that the screen has. */
        val from: Long,
        /** The new part. */
        val text: String,
    ) : Change
}

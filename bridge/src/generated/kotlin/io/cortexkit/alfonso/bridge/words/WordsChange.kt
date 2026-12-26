// Made by rust/phone-mirror from rust/phone-words/src/change.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.words

/**
 * One step. A step names the block that it's about by its number, and has only what is new.
 *
 * `within` leads from that block to one inside of it: the place of an item in its list, or of a block in its quote, its
 * card or its item, one after the other. For a block itself it's empty.
 */
sealed interface Change {
    /** The block with this number is gone, and all blocks behind it. */
    data class Cut(
        /** The number. */
        val from: kotlin.Long,
    ) : Change

    /** A new block, behind all others. */
    data class Put(
        /** The block. */
        val block: Numbered,
    ) : Change

    /** Another block stands in the place of the one with this number. */
    data class Replace(
        /** The block. */
        val block: Numbered,
    ) : Change

    /** The words of a paragraph, a heading or a piece of code go on, or have changed at their end. */
    data class Words(
        /** The block. */
        val block: kotlin.Long,
        /** The way to the text. */
        val within: List<kotlin.Long>,
        /** So many units of UTF-16 stay. */
        val from: kotlin.Long,
        /** What stands behind them now. */
        val words: String,
        /** Everything that lies over the words and doesn't end before `from`. What ends before stays as it is. */
        val styles: List<Styled>,
    ) : Change

    /** The words of such a block stay, and all that lies over them is this now. */
    data class Styles(
        /** The block. */
        val block: kotlin.Long,
        /** The way to the text. */
        val within: List<kotlin.Long>,
        /** All of it. */
        val styles: List<Styled>,
    ) : Change

    /** A list, a table, a quote, a card or an item goes on, or has changed at its end. */
    data class Adds(
        /** The block. */
        val block: kotlin.Long,
        /** The way to what goes on. */
        val within: List<kotlin.Long>,
        /** So many of its items, rows or blocks stay. */
        val keeps: kotlin.Long,
        /** What stands behind them now. */
        val adds: io.cortexkit.alfonso.bridge.words.Adds,
    ) : Change

    /** A piece of code or a table has so many lines or rows, and not all of them are shown. */
    data class Long(
        /** The block. */
        val block: kotlin.Long,
        /** The way to it. */
        val within: List<kotlin.Long>,
        /** How many. `null` when all of them are shown after all. */
        val of: kotlin.Long?,
    ) : Change

    /** The text has so many blocks, and not all of them are shown. */
    data class More(
        /** How many. `null` when all of them are shown after all. */
        val of: kotlin.Long?,
    ) : Change
}

/** What a block gets at its end. */
sealed interface Adds {
    /** Blocks of a quote, a card or an item. */
    data class Blocks(val blocks: List<Block>) : Adds

    /** Items of a list. */
    data class Items(val items: List<ListItem>) : Adds

    /** Rows of a table. */
    data class Rows(val rows: List<TableRow>) : Adds
}

// Made by rust/phone-mirror from rust/phone-chat/src/rows/whole.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.chat

/** What of a row is opened alone. */
sealed interface AllOf {
    /** A long piece of code or a long table. */
    data class Block(
        /** The number of the block. */
        val block: Long,
        /** The way to a block inside of it, as in [Change][io.cortexkit.alfonso.bridge.words.Change]. */
        val within: List<Long>,
    ) : AllOf

    /** Everything that the Fonso has written in the row. */
    data object Reply : AllOf
}

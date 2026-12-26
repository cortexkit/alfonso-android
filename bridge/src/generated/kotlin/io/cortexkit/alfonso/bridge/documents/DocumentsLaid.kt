// Made by rust/phone-mirror from rust/phone-documents/src/laid.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.documents

import io.cortexkit.alfonso.bridge.Span

/** A piece of a document: one text of a block. The order is the one in which one reads. */
data class Piece(
    /**
     * The number of the block. In a plain text it's the number of the line, counted from one. In Markdown it's the
     * place in `Markdown::blocks`, counted from zero.
     */
    val block: Long,
    /** The place among the texts of the block, as `Block::texts` lists them, counted from zero. */
    val text: Long,
)

/** A place between two letters on the screen. */
data class Spot(
    /** The piece. */
    val piece: Piece,
    /** So many units of UTF-16 of the piece stand before it, which is how Android counts. */
    val letter: Long,
)

/** A part of a piece. */
data class Marked(
    /** The piece. */
    val piece: Piece,
    /** From where to where, in units of UTF-16. */
    val letters: Span,
)

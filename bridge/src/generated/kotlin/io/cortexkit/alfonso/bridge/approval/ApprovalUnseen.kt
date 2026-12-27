// Made by rust/phone-mirror from alfonso-rules/crates/phone-approval/src/unseen.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approval

/**
 * One paragraph of a text: what stands between two line breaks.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Paragraph(
    /** Its pieces, in their order. An empty line has none. */
    val parts: List<Part>,
) {
    override fun toString() = "Paragraph(..)"
}

/**
 * A piece of a paragraph.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Part {
    /** Words as they are, with their tabs. A code that stood in the text already is among them: it's ordinary text. */
    data class Words(val text: String) : Part {
        override fun toString() = "Words(..)"
    }

    /** The code of one character that nobody could see. The screen draws it in the color of a warning. */
    data class Code(val text: String) : Part {
        override fun toString() = "Code(..)"
    }

    /** Text that can look like other characters. It is underlined, not replaced. */
    data class Lookalike(val text: String) : Part {
        override fun toString() = "Lookalike(..)"
    }
}

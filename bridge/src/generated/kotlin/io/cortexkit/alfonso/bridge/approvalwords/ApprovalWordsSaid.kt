// Made by rust/phone-mirror from alfonso-rules/crates/approval-words/src/said.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approvalwords

/**
 * Bare values to draw below the question, without shortening or translating them.
 *
 * They are the bytes of the card. A sign that nobody can see, or one that turns the direction of the text, is still in
 * them, so draw them the way every other raw text of a card is drawn.
 */
data class LeftOut(
    /** The command as filed. */
    val command: String?,
    /** The unnamed paths in the card's order. */
    val paths: List<String>,
    /** The filed pattern of a lasting yes. */
    val pattern: String?,
)

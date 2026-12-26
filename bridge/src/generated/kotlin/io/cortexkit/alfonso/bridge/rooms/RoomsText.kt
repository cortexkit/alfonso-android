// Made by rust/phone-mirror from rust/phone-rooms/src/text.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.rooms

/**
 * The words of a post, as its author wrote them.
 *
 * When the author has put its own name in front ("WREN → JUNIPER: ..."), the name isn't among them, because it stands
 * above the post. The text is shared, so a copy costs nothing worth counting.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class Words(val text: String) {
    override fun toString() = "Words(..)"
}

// Made by rust/phone-mirror from rust/phone-chat/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.chat

/** What a page has new. */
data class Batch(
    /** Whose page. */
    val page: String,
    /** Goes up with each batch of the page. */
    val revision: Long,
    /** The page begins anew. Whatever the screen has of it goes. */
    val isNew: Boolean,
    /** The steps from the last batch to this one, to be done in their order. */
    val changes: List<Change>,
    /** What the page says beside its rows. */
    val facts: Facts,
    /** Go to this place. It comes with the first rows, and once more when the page goes to another place. */
    val opens: Opens?,
    /** There is more, and the next batch can be made at once. */
    val hasMore: Boolean,
)

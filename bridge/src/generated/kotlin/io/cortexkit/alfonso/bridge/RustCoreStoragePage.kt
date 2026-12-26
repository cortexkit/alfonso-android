// Made by rust/phone-mirror from rust/phone-core/src/storage_page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/** The content of [View.Storage]. Always whole. */
data class StorageFacts(
    /** Every kind of thing, in the order of the page. */
    val rows: List<StorageLine>,
    /** All of them together. `null` until the last one was counted. */
    val sum: Long?,
    /** Something is being deleted. */
    val isClearing: Boolean,
)

/** One row of the page. */
data class StorageLine(
    /** What it's about. */
    val row: StorageRow,
    /** How many bytes it takes. `null` while it's being counted, or if it can't be. */
    val bytes: Long?,
    /** There is a "Clear" for it. Only what waits to be sent has none. */
    val canBeCleared: Boolean,
)

/** What the app keeps on the phone. */
enum class StorageRow {
    /** "Saved chats", with the cards of the tools in them. */
    Chats,

    /**
     * The pictures and files from the computers, and the copies of them for other apps. "Clear" leaves a copy that is
     * younger than an hour, because the other app may not have read it yet.
     */
    Files,

    /** "Rooms and boards". */
    RoomsAndBoards,

    /** "Creatures": the Fonsos' pictures, and what they are drawn from. */
    Creatures,

    /**
     * "Waiting to send": the words of messages and posts that haven't arrived, and all files, voice recordings and
     * shares that haven't gone out, also those beside a message that isn't sent yet. **It can't be cleared.**
     */
    WaitingToSend,

    /** The record, see [View.Record]. */
    Record,
}

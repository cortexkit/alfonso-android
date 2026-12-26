// Made by rust/phone-mirror from rust/phone-core/src/record_page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/** The content of [View.Record]. Always whole. */
data class RecordFacts(
    /** The number of this opening of the page, for [Kind.OnRecord]. */
    val number: Long,
    /** `null` while the record is being read, which takes a moment. */
    val text: RecordText?,
)

/** The record at the moment when its page was opened. */
data class RecordText(
    /** When its first line was written, by the time of day. `null` when nothing was recorded. */
    val from: Long?,
    /**
     * The same for its last line. **It can be earlier than `from`** when somebody has set the clock of the phone back.
     */
    val until: Long?,
    /** How many lines it has. */
    val lines: Long,
    /** In how many pieces the text comes, each with about 16 KB and whole lines. See [OnRecord.Piece]. */
    val pieces: Long,
)

/** What the page of the record wants. */
sealed interface OnRecord {
    /**
     * Give this piece of the text, counted from 0. The answer is an [End.RecordPiece]. The pieces one behind the other
     * are the text.
     */
    data class Piece(val number: Long) : OnRecord

    /**
     * Make a file of the text for another app. The answer is an [End.Shared] when it's there. **Nothing is sent:**
     * Android's own sheet asks to whom it goes.
     */
    data object Share : OnRecord
}

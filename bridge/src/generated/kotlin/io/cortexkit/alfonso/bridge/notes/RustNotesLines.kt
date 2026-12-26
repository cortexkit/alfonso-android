// Made by rust/phone-mirror from rust/phone-notes/src/lines.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.notes

/** What a row of a version's sheet is. */
sealed interface RowIs {
    /** A line of the version as it was, with its number. */
    data class Line(val number: Long) : RowIs

    /** A line that both have, with its number in the earlier version and in the one that is shown now. */
    data class Same(
        /** In the earlier version. */
        val old: Long,
        /** In the version that is shown now. This one stands beside the line. */
        val new: Long,
    ) : RowIs

    /** A line that went, with its number in the earlier version. */
    data class Gone(val number: Long) : RowIs

    /** A line that is new, with its number in the version that is shown now. */
    data class New(val number: Long) : RowIs

    /** Unchanged lines that are left out here: "14 unchanged lines". The row has no text. */
    data class Folded(
        /** The number of the first one in the version that is shown now. */
        val first: Long,
        /** How many. */
        val count: Long,
    ) : RowIs
}

/** One row of a version's sheet, with everything that is drawn in it. */
data class LineRow(
    /** What it is. */
    val `is`: RowIs,
    /** The line without its end. Of a long one it's the beginning. */
    val text: String,
    /** So many of its bytes are missing here. When it isn't zero, the screen says that the line is cut. */
    val missing: Long,
    /** The passage of a note covers it or a part of it. */
    val isNoted: Boolean,
    /** The numbers of the notes whose passage begins here: their places in `AsItWas::notes`, counted from one. */
    val notes: List<Long>,
)

/** Some rows of a sheet. */
data class RowWindow(
    /** The place of the first one among all rows, counted from zero. */
    val first: Long,
    /** At most 200 rows, and at most 64 KB of text. There is one at least, unless none was left. */
    val rows: List<LineRow>,
)

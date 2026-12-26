// Made by rust/phone-mirror from rust/phone-commands/src/facts.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.commands

/** One fact, ready to be shown. */
data class Fact(
    /** What it's about, in the words of the service. */
    val label: String,
    /**
     * What it says. `null` if the shared library refuses the fact. Then a dash stands there, and never what has come.
     */
    val text: String?,
    /** How it looks. */
    val tone: Tone,
    /** What it counts. `null` for a refused one. */
    val kind: FactKind?,
)

/** What a fact counts. */
enum class FactKind {
    /** Things. */
    Count,

    /** Tokens. */
    Tokens,

    /** The size of data. */
    Bytes,

    /** A span of time. */
    Duration,

    /** A part of a whole. */
    Ratio,

    /** It's no number, but how something stands. */
    State,
}

/** The one number that a command would change. */
data class Figure(
    /** The number as it would be. */
    val then: Fact,
    /** The words for the number as it is now, if the service says it. */
    val was: String?,
)

/** A table. Each row has one cell for each column. */
data class Table(
    /** The names of the columns, without the first one, where the rows have their names. */
    val columns: List<String>,
    /** The rows. A cell is a fact with its row's name. */
    val rows: List<TableRow>,
)

/** A row of a [Table]. */
data class TableRow(
    /** Its name. */
    val label: String,
    /** One for each column. */
    val cells: List<Fact>,
)

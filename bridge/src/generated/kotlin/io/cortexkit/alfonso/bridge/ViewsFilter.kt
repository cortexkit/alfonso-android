// Made by rust/phone-mirror from rust/phone-views/src/filter.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.programs.Program

/**
 * Something that Fonsos can have in common, and that the person can choose. Each is known by what never changes, so
 * that two workspaces of the same name are two values.
 *
 * Values are sorted by their kind first, in the order of the page: projects come last, because there is about one for
 * each Fonso.
 */
sealed interface FilterValue {
    /** The workspace with this id. */
    data class Workspace(val id: String) : FilterValue

    /**
     * The program that its chat runs in, by the one word that the phone keeps for it. Which one that is, says
     * [FilterRow.program].
     */
    data class Program(val word: String) : FilterValue

    /** A label, as it's written. */
    data class Label(val label: String) : FilterValue

    /** A paired computer. */
    data class Computer(val computer: ComputerKey) : FilterValue

    /** The project with this id. */
    data class Project(val id: String) : FilterValue
}

/** Whether the dock shows all Fonsos. */
enum class DockFilter {
    /** It does. */
    Off,

    /** The person has chosen something, and the dock shows those that it fits. */
    On,

    /**
     * The same, and it fits nobody, although there are Fonsos. The page says so and offers to take the filter away
     * ([DockCommand.ClearFilter]).
     */
    FitsNobody,
}

/** What is new on the page of the filter. */
data class FilterNews(
    /**
     * Everything that can be chosen: each kind by itself, and in each the names in their order. A kind without a row
     * has nothing to choose.
     */
    val rows: ListChange<FilterRow>,
    /** What stands beside them. */
    val facts: FilterFacts,
)

/** Something that can be chosen. */
data class FilterRow(
    /**
     * What it is, for [DockCommand.Filter]. Never to be shown itself, except for a program that this version doesn't
     * know.
     */
    val value: FilterValue,
    /** Which program it is. The screen has a name for each. `null` for everything else. */
    val program: Program?,
    /** What to call it. `null` when no computer has a name for it, and when it's a [FilterValue.Program]. */
    val name: String?,
    /**
     * A few characters that tell it from another one of the same kind with the same name. Only there when there is one.
     */
    val mark: String?,
    /** The person has chosen it. */
    val isChosen: Boolean,
    /** How many Fonsos have it, whatever else is chosen. */
    val fonsos: Long,
) : Keyed {
    override val key: FilterValue get() = value
}

/** What stands beside the rows of the filter. */
data class FilterFacts(
    /** How many Fonsos fit. All of them when nothing is chosen. */
    val fits: Long,
    /** How many there are. */
    val of: Long,
)

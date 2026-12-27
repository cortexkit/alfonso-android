package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.FilterFacts
import io.cortexkit.alfonso.bridge.FilterRow
import io.cortexkit.alfonso.bridge.FilterValue

/** The words for the filter of the dock. */
object FilterWords {
    /** What several values are, above them: "Workspace". They all have to be of one kind. */
    fun kind(value: FilterValue): Sentence = when (value) {
        is FilterValue.Workspace -> say(R.string.scope_workspace)
        is FilterValue.Program -> say(R.string.setup_harness)
        is FilterValue.Label -> say(R.string.filter_label)
        is FilterValue.Computer -> say(R.string.filter_computer)
        is FilterValue.Project -> say(R.string.scope_project)
    }

    /**
     * What a value is called. A program that this version doesn't know has the computer's own word: two of them would be two rows with the same
     * words otherwise.
     */
    fun name(row: FilterRow): Sentence {
        val value = row.value
        val name = when (value) {
            is FilterValue.Program -> row.program?.let(HomeWords::knownProgram) ?: nameOf(value.word)
            is FilterValue.Workspace, is FilterValue.Label, is FilterValue.Computer, is FilterValue.Project -> nameOf(row.name)
        } ?: words(R.string.filter_no_name)
        val mark = nameOf(row.mark) ?: return say(R.string.name_alone, name)
        return say(R.string.computer_marked, name, mark)
    }

    /** The same for somebody who hears the page: "Harbour, 3 Fonsos". The page itself has only the number behind the name. */
    fun spoken(row: FilterRow): Sentence = say(R.string.filter_value, Filling.Words(name(row)), Filling.Words(HomeWords.fonsos(row.fonsos)))

    /** How many Fonsos stand in the dock: "All 12 Fonsos", "3 of 12 Fonsos". */
    fun fits(facts: FilterFacts, isOn: Boolean): Sentence = when {
        !isOn -> count(R.plurals.filter_all, facts.of)
        facts.fits == 0L -> say(R.string.filter_none)
        else -> say(R.string.filter_some, number(facts.fits), number(facts.of))
    }

    /** "+3", behind the faces of those that fit. */
    fun more(count: Long): Sentence = say(R.string.filter_more, number(count))

    /** What the button does that takes the choices of one kind back, for somebody who hears it. */
    fun clear(value: FilterValue): Sentence = say(
        when (value) {
            is FilterValue.Workspace -> R.string.filter_clear_workspace
            is FilterValue.Program -> R.string.filter_clear_program
            is FilterValue.Label -> R.string.filter_clear_label
            is FilterValue.Computer -> R.string.filter_clear_computer
            is FilterValue.Project -> R.string.filter_clear_project
        },
    )

    /** The button behind which the values are that have no room at first. */
    fun showAll(count: Long): Sentence = say(R.string.cat_show_all, number(count))
}

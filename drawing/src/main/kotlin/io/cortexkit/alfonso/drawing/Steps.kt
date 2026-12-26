package io.cortexkit.alfonso.drawing

import androidx.compose.runtime.Immutable

/** One thing that was done, and that "Undo" takes back. */
@Immutable
internal sealed interface Step {
    data class Add(val mark: Mark) : Step

    /**
     * A text was moved or written anew.
     *
     * @property slot which of all marks it is, counted from the first one.
     * @property after null when nothing was left of the text.
     */
    data class Change(val slot: Int, val before: Mark.Writing, val after: Mark.Writing?) : Step

    /** What looks different after it. */
    val touched: List<Mark> get() = when (this) {
        is Add -> listOf(mark)
        is Change -> listOfNotNull(before, after)
    }
}

/**
 * Everything on the board, with the way back and forth. It never changes: each step makes a new one.
 *
 * @property slots what lies there, the lowest first. A text that was emptied leaves its place free, so the number of every other mark stays.
 * @property steps all steps, also those that were taken back and can come again.
 * @property done so many of them count.
 */
@Immutable
internal class Drawing private constructor(val slots: List<Mark?>, val steps: List<Step>, val done: Int) {
    constructor() : this(emptyList(), emptyList(), 0)

    val marks: List<Mark> get() = slots.filterNotNull()
    val canUndo get() = done > 0
    val canRedo get() = done < steps.size

    /** The step that [undo] takes back, and the one that [redo] does again. */
    val last get() = steps.getOrNull(done - 1)
    val next get() = steps.getOrNull(done)

    fun add(mark: Mark) = does(Step.Add(mark))

    /** @param to null takes the text away. */
    fun change(slot: Int, to: Mark.Writing?): Drawing {
        val before = slots[slot] as Mark.Writing
        return if (to == before) this else does(Step.Change(slot, before, to))
    }

    /** What was taken back before can't come again after a new step. */
    private fun does(step: Step) = Drawing(slots.after(step), steps.take(done) + step, done + 1)

    fun undo(): Drawing = when (val step = last) {
        null -> this
        // Every mark that came later was taken back before it, so it's the last one.
        is Step.Add -> Drawing(slots.dropLast(1), steps, done - 1)
        is Step.Change -> Drawing(slots.with(step.slot, step.before), steps, done - 1)
    }

    fun redo(): Drawing = next?.let { Drawing(slots.after(it), steps, done + 1) } ?: this

    private fun List<Mark?>.after(step: Step) = when (step) {
        is Step.Add -> this + step.mark
        is Step.Change -> with(step.slot, step.after)
    }

    private fun List<Mark?>.with(slot: Int, mark: Mark?) = toMutableList().also { it[slot] = mark }

    /** Whether anything of it can be seen. A line beside the photo is none. */
    fun isAnything(on: Paper, letters: Letters) = marks.any { it.area(letters).touches(on.area) }

    /**
     * The text at this place, by its slot. One that lies below a cover isn't found: it can't be seen, so nobody means it.
     *
     * @param room so far beside its letters a finger still finds it.
     * @param letters says how large each text is.
     */
    fun textAt(spot: Spot, room: Float, letters: Letters): Int? {
        for (slot in slots.indices.reversed()) {
            val mark = slots[slot]
            if (mark is Mark.Box && mark.isCover && spot in mark.area(letters)) return null
            if (mark is Mark.Writing && spot in mark.area(letters).larger(room)) return slot
        }
        return null
    }
}

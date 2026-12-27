package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.CopyIs
import io.cortexkit.alfonso.bridge.chat.Call
import io.cortexkit.alfonso.bridge.chat.CallState
import io.cortexkit.alfonso.bridge.chat.First
import io.cortexkit.alfonso.bridge.chat.Origin
import io.cortexkit.alfonso.bridge.chat.Printing
import io.cortexkit.alfonso.bridge.chat.Step
import io.cortexkit.alfonso.bridge.chat.Whole
import io.cortexkit.alfonso.bridge.shells.Changed
import io.cortexkit.alfonso.bridge.shells.Copied
import io.cortexkit.alfonso.bridge.shells.End
import io.cortexkit.alfonso.bridge.shells.Head
import io.cortexkit.alfonso.bridge.shells.StepLine
import io.cortexkit.alfonso.bridge.shells.What

/**
 * The words for the page of one step of a Fonso's work. The command, the folder, the files and the output are what the step was
 * about. They stand on the page as they are and never in a sentence.
 */
object StepWords {
    /** What is still missing of the call, above everything else. Below [Whole.Failed] stands "Try again". Null when all of it is here. */
    fun whole(whole: Whole): Sentence? = when (whole) {
        Whole.Reading -> say(R.string.step_reading)
        Whole.Here -> null
        Whole.NotStored -> say(R.string.step_not_stored)
        Whole.Failed -> say(R.string.step_failed)
    }

    /** "12 of 14", between the two arrows. Null when the chat doesn't hold the call any more. */
    fun place(step: Step): Sentence? = step.place?.let { (number, of) -> say(R.string.step_place, number(number), number(of)) }

    /** When it began, how it stands or has ended, and how long it takes or took: "14:06 · Running · 12 s", "14:05 · Took 0.2 s". Null when nothing of it is known. */
    fun stands(step: Step, now: Long, clock: Clock): Timed? {
        val row = step.row
        val began = row.began.takeIf { it > 0 }
        val at = began?.let { clock.near(it, now) }
        val running = state(row.state).takeUnless { row.unanswered }
        val isOver = running == null
        val time = if (!isOver) began?.let { runs(it, now) } else row.took.takeIf { it.isNotEmpty() }?.let { say(R.string.step_took, Filling.Time(it)).always() }
        val all = listOfNotNull(at?.let { say(R.string.name_alone, Filling.Time(it.text)) }, running ?: ended(step), time?.words)
        return if (all.isEmpty()) null else Timed(all.reduce(Sentence::then), earliest(at?.changesAt, time?.changesAt))
    }

    /** The part of [stands] that says how it has failed. Null when it hasn't. */
    fun wrong(step: Step): Sentence? = if (!step.row.unanswered && step.row.failed && state(step.row.state) == null) ended(step) else null

    fun unanswered(call: Call): Sentence? = if (call.unanswered) {
        reported((call.state as? CallState.Ended)?.remark?.text) ?: say(R.string.batch_no_answer)
    } else null

    /** How the call has ended: what its command has said, or else the word that its row in the chat has, such as "Refused". Null when it has simply ended. */
    private fun ended(step: Step): Sentence? {
        unanswered(step.row)?.let { return it }
        val row = step.row.state
        return step.end?.let(::end) ?: (row as? CallState.Ended)?.let { say(R.string.name_alone, Filling.Time(it.remark.text)) } ?: if (step.row.failed) say(R.string.step_said_failed) else null
    }

    /** How long something in a maker's page took. */
    fun lasted(from: Long, to: Long): Sentence {
        val span = between(from, to)
        return when {
            span < SECOND -> say(R.string.step_milliseconds, number(span))
            span < 10 * SECOND -> say(R.string.step_seconds, Filling.Decimal(span / 100 / 10.0))
            else -> runs(from, to).words
        }
    }

    /** The same for something that goes on. */
    fun lasts(since: Long, now: Long): Timed = runs(since, now)

    /** How long something runs by now, in the same form in which the core says how long it took: "12 s", "2 m 05 s", "1 h 20 m". */
    internal fun runs(since: Long, now: Long): Timed {
        val span = between(since, now)
        val small = if (span < HOUR) SECOND else MINUTE
        val words = when {
            span < MINUTE -> say(R.string.countdown_seconds, number(span / SECOND))
            span < HOUR -> say(R.string.step_minutes, number(span / MINUTE), two(span % MINUTE / SECOND))
            else -> say(R.string.step_hours, number(span / HOUR), two(span % HOUR / MINUTE))
        }
        return Timed(words, plus(since, (span / small + 1) * small))
    }

    private fun two(number: Long) = Filling.Time(number.toString().padStart(2, '0'))

    /** The folder in which a command runs. */
    fun folder(folder: String): Sentence = say(R.string.step_in_folder, nameOf(folder) ?: Filling.Time(folder))

    /** "+3" and "−1": lines that are new, and lines that went. Null for none. */
    fun added(lines: Long): Sentence? = if (lines > 0) say(R.string.change_added, number(lines)) else null
    fun removed(lines: Long): Sentence? = if (lines > 0) say(R.string.change_removed, number(lines)) else null

    fun shortened(step: Step): Sentence? = if (step.isShortened) say(R.string.step_shortened) else null

    /** Above the arguments of a tool that the app doesn't know. */
    fun arguments(step: Step): Sentence = say(if (step.isShortened) R.string.step_arguments_shortened else R.string.step_arguments)

    /** That the call was given nothing. Null when it was, and while it runs: then nobody knows yet whether arguments come, or whether they can be read. */
    fun nothingGiven(step: Step): Sentence? = if (step.first == First.Nothing && state(step.row.state) == null) first(step.first) else null

    /** Whether the call still runs. Null when it doesn't; then [end] or the row says how it has ended. */
    fun state(state: CallState): Sentence? = when (state) {
        CallState.Runs -> say(R.string.step_running)
        CallState.RunsBehind -> say(R.string.step_running_behind)
        CallState.Over, is CallState.Changed, is CallState.Ended -> null
    }

    /** What the call was asked to do, where that needs a word of the app. Null when the page simply shows it. */
    fun first(first: First): Sentence? = when (first) {
        First.Nothing -> say(R.string.step_no_arguments)
        is First.Read -> read(first)
        is First.Command, is First.Change, is First.Fields, is First.Arguments -> null
    }

    private fun read(read: First.Read): Sentence {
        val (from, to) = read.lines ?: return say(R.string.step_read_all)
        return if (to == null) say(R.string.step_read_from, number(from)) else lines(from, to)
    }

    internal fun lines(from: Long, to: Long): Sentence =
        if (to <= from) say(R.string.step_read_line, number(from)) else say(R.string.step_read_lines, number(from), number(to))

    /** Beside the heading of the output: "9 lines so far", or that the call has failed with it. */
    fun output(output: Printing): Sentence {
        val lines = count(R.plurals.step_lines, output.text.lines)
        return when (output.from) {
            Origin.Stored -> if (output.hasFailed) say(R.string.step_said_failed).then(lines) else lines
            Origin.Running -> count(R.plurals.step_lines_so_far, output.text.lines)
            Origin.Screen -> say(R.string.step_screen)
        }
    }

    /** What stands in place of the output when no line of it is there. */
    fun noOutput(step: Step): Sentence = when {
        step.size != null -> say(R.string.step_kept, sized(step.size!!))
        step.row.state == CallState.Runs || step.row.state == CallState.RunsBehind -> say(R.string.step_nothing_printed)
        else -> say(R.string.step_no_output)
    }

    /** What was printed before the first line that is here. Null when nothing was. */
    fun earlier(output: Printing): Sentence? = if (output.earlier <= 0) null else when (output.from) {
        Origin.Running, Origin.Screen -> say(R.string.step_earlier_later)
        Origin.Stored -> say(R.string.step_earlier_gone, sized(output.earlier))
    }

    /** How a command has ended: "Finished · exit 0". New reasons can come at any time. */
    fun end(end: End): Sentence {
        val (code, signal) = end.code to end.signal
        return when (end.why) {
            "exited" -> when {
                code != null -> {
                    val how = words(if (code == 0L) R.string.end_finished else R.string.step_said_failed)
                    say(R.string.end_exit, how, number(code))
                }
                signal != null -> say(R.string.end_signal, number(signal))
                else -> say(R.string.end_finished)
            }
            "timed_out" -> say(R.string.end_timeout)
            "killed" -> say(R.string.end_killed)
            "cancelled" -> say(R.string.end_cancelled)
            "folder_access_revoked" -> say(R.string.end_folder)
            "lost" -> say(R.string.end_lost)
            else -> say(R.string.end_ended)
        }
    }

    /** What a line of a text says when it has no words of its own. Null for all that have. */
    fun line(what: What): Sentence? = when (what) {
        What.Plain, is What.Same, is What.Gone, is What.New -> null
        is What.Head -> head(what.head)
        is What.GoneUnseen -> if (what.to <= what.from) say(R.string.change_gone_line, number(what.from))
        else say(R.string.change_gone_lines, number(what.from), number(what.to))
        What.Withheld -> say(R.string.text_withheld)
        is What.Lost -> say(R.string.text_lost, sized(what.bytes))
    }

    /** "Change 1 of 2 · line 8". */
    private fun head(head: Head): Sentence {
        val (number, of) = head.nth
        val line = head.line
        return if (line == null) say(R.string.change_head, number(number), number(of))
        else say(R.string.change_head_at, number(number), number(of), number(line))
    }

    /** What was done to the file as a whole. Null when only some of it was changed. The name stands beside it. */
    fun changed(head: Head): Sentence? = when (head.how) {
        Changed.Changed -> if (head.to == null) null else say(R.string.change_moved)
        Changed.Written -> say(R.string.change_written)
        Changed.Deleted -> say(R.string.change_deleted)
    }

    /** That a line goes on and is cut here. */
    fun cut(line: StepLine): Sentence? = cut(line.missing)

    internal fun cut(missing: Long): Sentence? = if (missing > 0) say(R.string.text_cut, sized(missing)) else null

    /** What to say after "Copy". Null when all of it is in the clipboard. */
    fun copied(copied: Copied): Sentence? = when (copied) {
        is Copied.Text -> if (copied.missing > 0) say(R.string.copy_begins_later, sized(copied.missing)) else null
        is Copied.TooLarge -> say(R.string.copy_too_large, sized(copied.bytes))
    }

    /** How the file for another app stands. Null when there's nothing to say, and when it's there. */
    fun copy(copy: CopyIs): Sentence? = when (copy) {
        CopyIs.None, is CopyIs.There -> null
        CopyIs.Coming -> say(R.string.copy_making)
        CopyIs.NotMade -> say(R.string.copy_not_made)
    }

    // On the page that the maker of a tool has drawn

    /** So many aren't here. Null when all are. */
    fun moreLines(count: Long): Sentence? = if (count > 0) count(R.plurals.card_more_lines, count) else null
    fun more(count: Long): Sentence? = if (count > 0) say(R.string.card_more, number(count)) else null

    /** "Showing 20 of 34". Null when the maker doesn't say both, or when all are here. */
    fun showing(shown: Long?, total: Long?): Sentence? = if (shown == null || total == null || shown >= total) null else say(R.string.card_showing, number(shown), number(total))

    /** "Lines 4–31 of 120". */
    fun range(from: Long, to: Long, of: Long?): Sentence = when {
        of == null -> lines(from, to)
        to <= from -> say(R.string.card_line_of, number(from), number(of))
        else -> say(R.string.card_range_of, number(from), number(to), number(of))
    }

    /** Above what a command has printed: "Output · 12 lines · Exit 1". */
    fun printed(lines: Long?, exit: Long?, runs: Boolean): Sentence = say(R.string.step_output).then(lines?.let { count(R.plurals.step_lines, it) })
        .then(if (exit != null) say(R.string.shells_exit, number(exit)) else if (runs) say(R.string.step_running) else null)

    /** Between the beginning and the end of a long output. */
    fun omitted(lines: Long?, bytes: Long?): Sentence {
        val many = lines?.takeIf { it > 0 }
        val size = bytes?.takeIf { it > 0 }?.let(::sized)
        return when {
            many != null && size != null -> count(R.plurals.card_lines_and_size_omitted, many, size)
            many != null -> count(R.plurals.card_lines_omitted, many)
            size != null -> say(R.string.card_omitted, size)
            else -> say(R.string.card_output_omitted)
        }
    }

    fun errors(): Sentence = say(R.string.card_error_output)
    fun nothingHeld(): Sentence = say(R.string.card_no_output)
    fun noLines(): Sentence = say(R.string.card_no_lines)
    fun fileDeleted(): Sentence = say(R.string.change_deleted)
    fun movedFrom(name: String): Sentence = say(R.string.card_moved, nameOf(name) ?: Filling.Time(name))
}

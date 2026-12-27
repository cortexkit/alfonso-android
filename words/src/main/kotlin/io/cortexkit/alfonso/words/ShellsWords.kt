package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.shells.Choice
import io.cortexkit.alfonso.bridge.shells.Commands
import io.cortexkit.alfonso.bridge.shells.How
import io.cortexkit.alfonso.bridge.shells.ListState
import io.cortexkit.alfonso.bridge.shells.Phase
import io.cortexkit.alfonso.bridge.shells.Place
import io.cortexkit.alfonso.bridge.shells.ShellOutput
import io.cortexkit.alfonso.bridge.shells.ShellPage
import io.cortexkit.alfonso.bridge.shells.ShellRow
import io.cortexkit.alfonso.bridge.shells.StopButton
import io.cortexkit.alfonso.bridge.shells.StopSaid
import io.cortexkit.alfonso.bridge.shells.Who

/**
 * The words for the commands that a Fonso and its workers run. What a command is called, the command itself and what it prints stand
 * on the page as they are. [StepWords] has the words for the lines of an output, and for "Copy" and "Share".
 */
object ShellsWords {
    fun choice(choice: Choice): Sentence = when (choice) {
        Choice.Own -> say(R.string.shells_own)
        Choice.WithWorkers -> say(R.string.shells_with_workers)
    }

    // ---- The list ----

    /**
     * What has to be said about the list as a whole: in its place when there are no rows, and above them when they may not be the
     * newest. Null when there's nothing to say.
     *
     * @param computer the one that the Fonso is on, or null while nobody knows it.
     */
    fun note(list: Commands?, computer: ComputerName?, fonso: String?): Sentence? = when {
        list == null -> say(R.string.shells_reading)
        list.computer == null -> say(R.string.shells_nowhere, calledFonso(fonso))
        list.isSilent -> say(if (list.runs == null) R.string.version_no_answer else R.string.shells_silent, computer.calledComputer())
        else -> when (list.state) {
            ListState.Reading -> say(R.string.shells_reading)
            ListState.Current -> if (list.rows.isEmpty()) say(R.string.shells_none) else null
            ListState.Older -> null
            ListState.Failed -> if (list.runs == null) say(R.string.shells_not_read, computer.calledComputer()) else say(R.string.shells_old)
            ListState.NotOffered -> say(R.string.shells_not_offered, computer.calledComputer())
        }
    }

    /** That there are more than the phone reads, below the last row. */
    fun cut(list: Commands): Sentence? = list.cut?.let { say(R.string.shells_cut, number(it)) }

    /**
     * How a command stands: "Running · 4m", "Quiet for 6m", "Exit 0". Null when this version has no word for it.
     *
     * @param seconds whether it says "4m 12s". In a list, that would draw a row anew each second.
     */
    fun how(how: How, now: Long, seconds: Boolean): Timed? = when (how) {
        is How.Running -> Spans.runs(how.since, now, seconds).let { ran ->
            Timed(say(R.string.step_running).then(ran.words), ran.changesAt)
        }
        is How.Quiet -> Spans.runs(how.since, now, seconds = false).let { quiet ->
            Timed(say(R.string.shells_quiet, Filling.Words(quiet.words)), quiet.changesAt)
        }
        How.Waiting -> say(R.string.shells_waiting).always()
        How.Open -> null
        is How.Exit -> say(R.string.shells_exit, number(how.number)).always()
        is How.Signal -> say(R.string.shells_signal, number(how.number)).always()
        How.Finished -> say(R.string.end_finished).always()
        How.TimedOut -> say(R.string.shells_timed_out).always()
        How.Stopped -> say(R.string.how_stopped).always()
        How.StoppedByYou -> say(R.string.shells_stopped_by_you).always()
        How.Lost -> say(R.string.shells_lost).always()
        How.Ended -> say(R.string.end_ended).always()
    }

    /** @param work what the work of the worker is called on the tab "Work", if it's there. */
    fun who(who: Who, fonso: String?, work: String?): Line = when (who) {
        Who.Fonso -> Line.Ours(fonsoName(fonso))
        is Who.Worker -> own(work) ?: Line.Ours(say(R.string.asker_worker))
    }

    /** Both in one line: "Draw the map for the handout · studio". */
    fun whoAndWhere(row: ShellRow, computer: ComputerName?, fonso: String?, work: String?): Sentence {
        val who = when (val who = who(row.who, fonso, work)) {
            is Line.Ours -> who.sentence
            // The title of a work is what it's called.
            is Line.Own -> nameOf(who.text)?.let { say(R.string.name_alone, it) }
        }
        val place = place(row.place, computer)
        return who?.then(place) ?: place
    }

    /** "studio", or "Build server · running". */
    fun place(place: Place, computer: ComputerName?): Sentence = when (place) {
        Place.Computer -> computerName(computer)
        is Place.BuildServer -> say(R.string.shells_build_server).then(
            when (place.phase) {
                null -> null
                Phase.Sending -> say(R.string.shells_sending)
                Phase.WaitsForServer -> say(R.string.shells_no_server)
                Phase.Queued -> say(R.string.shells_queued)
                Phase.Running -> say(R.string.shells_running)
                Phase.Done -> say(R.string.shells_phase_done)
            },
        )
    }

    // ---- The page of one command ----

    /** Below its title: "Quiet for 6m · since 13:52" while it runs, and then "Stopped by you · after 14m 20s". */
    fun head(row: ShellRow, now: Long, clock: Clock): Timed? {
        val how = how(row.how, now, seconds = true) ?: return null
        if (row.how is How.Running || row.how is How.Quiet) {
            val began = clock.near(row.began, now)
            return Timed(how.words.then(say(R.string.shells_since, Filling.Time(began.text))), earliest(how.changesAt, began.changesAt))
        }
        val took = took(row) ?: return how
        return Timed(how.words.then(say(R.string.shells_after, Filling.Words(took))), how.changesAt)
    }

    /** The line below the output of one that is over: "Finished · exit 0 · 2m 14s". Null while it isn't over. */
    fun end(row: ShellRow, now: Long, clock: Clock): Timed? = when (val how = row.how) {
        is How.Running, is How.Quiet, How.Waiting, How.Open -> null
        How.StoppedByYou -> row.ended?.let { at -> clock.near(at, now) }
            ?.let { Timed(say(R.string.shells_stopped_by_you).then(say(R.string.name_alone, Filling.Time(it.text))), it.changesAt) }
            ?: say(R.string.shells_stopped_by_you).always()
        is How.Exit -> {
            val word = words(if (how.number == 0L) R.string.end_finished else R.string.step_said_failed)
            say(R.string.end_exit, word, number(how.number)).then(took(row)).always()
        }
        is How.Signal -> say(R.string.end_signal, number(how.number)).then(took(row)).always()
        How.Finished -> say(R.string.end_finished).then(took(row)).always()
        How.TimedOut -> say(R.string.end_timeout).then(took(row)).always()
        // The core doesn't say by whom.
        How.Stopped -> say(R.string.how_stopped).then(took(row)).always()
        How.Lost -> say(R.string.end_lost).always()
        How.Ended -> say(R.string.end_ended).then(took(row)).always()
    }

    private fun took(row: ShellRow): Sentence? = row.ended?.takeIf { it >= row.began }?.let { Spans.took(row.began, it) }

    fun commandCut(page: ShellPage): Sentence? = if (page.isCommandCut) say(R.string.shells_command_cut) else null

    /** Beside the heading of the output: "9 lines so far". */
    fun output(output: ShellOutput, how: How): Sentence {
        if (output.isScreen) return say(R.string.step_screen)
        val lines = count(R.plurals.step_lines, output.text.lines)
        return if (isOver(how)) lines else say(R.string.step_so_far, Filling.Words(lines))
    }

    /** What was printed before the first line that is here. Null when nothing was. */
    fun earlier(output: ShellOutput): Sentence? = if (output.earlier > 0) say(R.string.step_earlier_gone, sized(output.earlier)) else null

    /** What stands in place of an output of which no line is there. */
    fun noOutput(page: ShellPage, computer: ComputerName?): Sentence = when {
        page.hasNoOutput -> say(R.string.shells_no_output, computer.calledComputer())
        isOver(page.row.how) -> say(R.string.shells_nothing_printed)
        else -> say(R.string.shells_no_output_yet)
    }

    private fun isOver(how: How): Boolean = when (how) {
        is How.Running, is How.Quiet, How.Waiting, How.Open -> false
        is How.Exit, is How.Signal, How.Finished, How.TimedOut, How.Stopped, How.StoppedByYou, How.Lost, How.Ended -> true
    }

    // ---- "Stop" ----

    /** What stands at the place of the button, or on it, and below that what it does. Null when there's nothing to stop. */
    fun stop(button: StopButton, computer: ComputerName?, fonso: String?): Heading? = when (button) {
        StopButton.Offered ->
            Heading(say(R.string.shells_hold), say(R.string.shells_stop_means, computer.calledComputer(), calledFonso(fonso)))
        StopButton.Stopping -> Heading(say(R.string.shells_stopping))
        StopButton.Silent -> Heading(say(R.string.shells_stop_silent, computer.calledComputer()))
        StopButton.OnlyLooks -> Heading(say(R.string.shells_only_looks, computer.calledComputer()))
        StopButton.Nothing -> null
    }

    /** What came of a stop, where the row doesn't say it. */
    fun said(said: StopSaid, computer: ComputerName?): Sentence = when (said) {
        StopSaid.AlreadyEnded -> say(R.string.shells_had_ended)
        StopSaid.NotConfirmed -> say(R.string.shells_not_confirmed, computer.calledComputer())
        StopSaid.NoAnswer -> say(R.string.shells_no_answer, computer.calledComputer())
        StopSaid.NotListed -> say(R.string.shells_not_listed)
    }
}

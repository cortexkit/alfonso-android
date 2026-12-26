package io.cortexkit.alfonso.fonso

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.WorkLine
import io.cortexkit.alfonso.bridge.features.Lines
import io.cortexkit.alfonso.bridge.features.OnShells
import io.cortexkit.alfonso.bridge.features.Part
import io.cortexkit.alfonso.bridge.features.ShellsPage
import io.cortexkit.alfonso.bridge.features.Whole
import io.cortexkit.alfonso.bridge.shells.Choice
import io.cortexkit.alfonso.bridge.shells.How
import io.cortexkit.alfonso.bridge.shells.ListState
import io.cortexkit.alfonso.bridge.shells.ShellPage
import io.cortexkit.alfonso.bridge.shells.ShellRow
import io.cortexkit.alfonso.bridge.shells.StepLine
import io.cortexkit.alfonso.bridge.shells.StopButton
import io.cortexkit.alfonso.bridge.shells.Who
import io.cortexkit.alfonso.ui.CardPiece
import io.cortexkit.alfonso.ui.Chips
import io.cortexkit.alfonso.ui.CodeBox
import io.cortexkit.alfonso.ui.FollowsTheEnd
import io.cortexkit.alfonso.ui.HoldButton
import io.cortexkit.alfonso.ui.JobRow
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Section
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Standing
import io.cortexkit.alfonso.ui.Stands
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.plus
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.ShellsWords
import io.cortexkit.alfonso.words.StepWords

/**
 * The commands that run for a Fonso now, or have run in the last half hour.
 *
 * @param work the work that is known on the tab beside this one. A command of a worker has only the id of its work, and its title stands there.
 */
internal fun PageScope.shells(page: ShellsPage?, work: List<WorkLine>, fonso: String?, does: (OnShells) -> Unit) {
    val list = page?.list
    if (list != null) item("whose") {
        Chips(Choice.entries.map { say(ShellsWords.choice(it)) }, setOf(list.choice.ordinal), { does(OnShells.Choose(Choice.entries[it])) }, isFilter = true)
    }
    ShellsWords.note(list, page?.computer, fonso)?.let { words ->
        item("shells note") {
            if (list == null || list.state == ListState.Reading && !list.isSilent && list.computer != null) RowsCard { Row(say(words), start = Start.AWheel) } else Note(say(words))
        }
    }
    val rows = list?.rows.orEmpty()
    // What still goes on and what is over are two cards. The core has them in this order.
    for ((name, some) in listOf("runs" to rows.filterNot { it.how.isOver }, "over" to rows.filter { it.how.isOver })) {
        rowsCard(some, { "$name ${it.task}" }) { row ->
            val stands = timed { now -> ShellsWords.how(row.how, now, seconds = false) }?.let { Standing(row.how.shown(), it) }
            JobRow(
                Sign.Terminal, own(row.title ?: row.command), stands, { does(OnShells.Open(row.task)) }, code = if (row.title == null) null else own(row.command),
                aside = whoAndWhere(row, page?.computer, work, fonso), isOver = row.how.isOver,
            )
        }
    }
    list?.let(ShellsWords::cut)?.let { note(say(it)) }
}

@Composable
private fun whoAndWhere(row: ShellRow, computer: ComputerName?, work: List<WorkLine>, fonso: String?): Words {
    val its = (row.who as? Who.Worker)?.execution
    val title = remember(its, work) { if (its == null) null else work.find { it.row.key.id == its }?.row?.title?.text }
    return say(ShellsWords.whoAndWhere(row, computer, fonso, title))
}

private val How.isOver get() = when (this) {
    is How.Running, is How.Quiet, How.Waiting, How.Open -> false
    is How.Exit, is How.Signal, How.Finished, How.TimedOut, How.Stopped, How.StoppedByYou, How.Lost, How.Ended -> true
}

private fun How.shown(): Stands = when (this) {
    is How.Running, is How.Quiet -> Stands.Well
    How.Waiting -> Stands.Waits
    How.Open -> Stands.Idle
    is How.Exit -> if (number == 0L) Stands.Idle else Stands.Wrong
    is How.Signal, How.TimedOut -> Stands.Wrong
    How.Finished, How.Stopped, How.StoppedByYou, How.Lost, How.Ended -> Stands.Off
}

/** One command: what it is, what it prints while it prints it, and the way to stop it. */
@Composable
internal fun ShellSheet(shell: ShellPage, page: ShellsPage, work: List<WorkLine>, fonso: String?, does: (OnShells) -> Unit) {
    val row = shell.row
    val clock = clock()
    val state = rememberPage(row.task)
    val lines = page.lines
    val all = lines?.lines?.lines.orEmpty()
    // The newest lines are only followed where they are shown. In an older part nothing new comes in below.
    if (lines?.part == Part.End) FollowsTheEnd(state, all.lastOrNull()?.number)
    ListSheet(
        { does(OnShells.Close) }, own(row.title ?: row.command),
        {
            if (lines != null && lines.part != Part.End) RoundButton(Sign.Down, say(R.string.shells_newest), { does(OnShells.LookAt(Part.End)) })
            RoundButton(Sign.Close, say(R.string.page_close), { does(OnShells.Close) })
        },
        state, isAboutOne = true,
        above = { Paragraphs(listOfNotNull(timed { now -> ShellsWords.head(row, now, clock) }), Letters.Small) },
        foot = { Stop(shell, page.computer, fonso, does) },
    ) {
        item("command") { Box(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 6.dp)) { CodeBox(shell.command, isWhole = true) } }
        ShellsWords.commandCut(shell)?.let { note(say(it)) }
        item("who") { Note(whoAndWhere(row, page.computer, work, fonso)) }
        val output = shell.output
        if (output != null) {
            item("output") { Section(say(R.string.step_output), figure = say(ShellsWords.output(output, row.how))) }
            ShellsWords.earlier(output)?.let { note(say(it)) }
        }
        all.forEachIndexed { at, line ->
            item("line ${line.number}", "line") {
                CardPiece(at == 0, at == all.lastIndex) { OfLine(line, at == 0, at == all.lastIndex) }
                if (lines != null) Moves(lines, at, all.size, line.number, does)
            }
        }
        if (all.isEmpty()) note(say(ShellsWords.noOutput(shell, page.computer)))
        item("end") { timed { now -> ShellsWords.end(row, now, clock) }?.let { Note(it) } }
        if (all.isNotEmpty()) item("copy") { Box(Modifier.padding(horizontal = 16.dp)) { SmallButton(say(R.string.copy), { does(OnShells.Copy) }, sign = Sign.Copy) } }
        (page.taken?.what as? Whole.Copied)?.let { StepWords.copied(it.copied) }?.let { note(say(it)) }
    }
}

/**
 * The page has only a part of a long output. Near one of its ends the next part is asked for, and half of it is what is here already, so that
 * the lines in sight stay where they are.
 */
@Composable
private fun Moves(lines: Lines, at: Int, count: Int, number: Long, does: (OnShells) -> Unit) {
    val now by rememberUpdatedState(does)
    val first = number - at
    val part = when {
        at == NEAR_AN_END && lines.lines.moreBefore -> Part.From(maxOf(1, first - PART / 2))
        at == count - NEAR_AN_END && lines.lines.moreBehind -> Part.From(first + PART / 2)
        else -> return
    }
    LaunchedEffect(part) { now(OnShells.LookAt(part)) }
}

private const val NEAR_AN_END = 10

/** So many lines come at most. */
private const val PART = 200

@Composable
private fun OfLine(line: StepLine, isFirst: Boolean, isLast: Boolean) =
    Box(Modifier.padding(start = 16.dp, end = 16.dp, top = if (isFirst) 12.dp else 0.dp, bottom = if (isLast) 12.dp else 0.dp)) {
        val instead = StepWords.line(line.what)
        val cut = StepWords.cut(line)
        val text = if (instead != null) say(instead) else own(line.text.ifEmpty { " " })
        Paragraph(if (cut == null) text else text + say(cut), Letters.Code, if (instead == null) Tone.Ink else Tone.Soft)
    }

/** "Stop" has to be held, because nobody can bring the command back. Where it can't be stopped from here, the reason stands in its place. */
@Composable
private fun Stop(shell: ShellPage, computer: ComputerName?, fonso: String?, does: (OnShells) -> Unit) {
    val said = shell.said?.let { say(ShellsWords.said(it, computer)) }
    if (said != null) Note(said)
    val button = shell.stop
    val words = ShellsWords.stop(button, computer, fonso) ?: return
    when (button) {
        StopButton.Offered, StopButton.Stopping -> HoldButton(
            say(words.title), { does(OnShells.Stop) }, if (button == StopButton.Stopping) Press.UnderWay else Press.Yes, sign = Sign.Stop,
        )
        StopButton.Silent, StopButton.OnlyLooks -> Note(say(words.title))
        StopButton.Nothing -> Unit
    }
    words.text?.let { Note(say(it)) }
}

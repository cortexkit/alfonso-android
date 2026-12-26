package io.cortexkit.alfonso.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.approval.Part
import io.cortexkit.alfonso.bridge.approval.PathStep
import io.cortexkit.alfonso.bridge.features.FoldersPage
import io.cortexkit.alfonso.bridge.features.OnFolders
import io.cortexkit.alfonso.bridge.folders.Sheet
import io.cortexkit.alfonso.bridge.folders.SheetState
import io.cortexkit.alfonso.bridge.folders.State
import io.cortexkit.alfonso.bridge.folders.Tapped
import io.cortexkit.alfonso.bridge.folders.Trouble
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.FoldersWords
import io.cortexkit.alfonso.words.PhoneWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.then

/**
 * The folders of a computer in which Fonsos may work.
 *
 * @param page null while the core has said nothing.
 */
@Composable
fun FoldersScreen(page: FoldersPage?, does: (OnFolders) -> Unit, back: () -> Unit) {
    val its = page?.its
    val hasRows = its != null && (its.workspaces.isNotEmpty() || its.projects.isNotEmpty() || its.tapped.isNotEmpty())
    val isComing = its == null || !hasRows && (its.isReading && its.trouble == null || its.trouble == Trouble.NotOffered && page.isStarting)
    Page(say(R.string.folders_title), back, say(R.string.page_back), hasCome = !isComing) {
        if (page == null || its == null || isComing) return@Page
        val words = FoldersWords(page)
        item("on") { OnComputer(say(PhoneWords.on(page.on))) }
        note(say(R.string.folders_warning))
        val notes = words.notes()
        if (its.nothing && its.unreadable <= 0 && !hasRows && notes.size == 1) return@Page item("nothing") { Empty(say(notes[0]), Sign.Folder) }
        if (notes.isNotEmpty()) item("notes") {
            Card {
                Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    for (note in notes) Paragraph(say(note), tone = Tone.Ink)
                    if (its.trouble.canBeTriedAgain) {
                        SmallButton(say(R.string.try_again), { does(OnFolders.Look) }, if (its.isReading) Press.UnderWay else Press.Yes)
                    }
                }
            }
        }
        if (its.tapped.isNotEmpty()) item("tapped") { RowsCard { for (one in its.tapped) TappedRow(one, words) } }
        for ((heading, rows) in listOf(R.string.folders_workspaces to its.workspaces, R.string.folders_projects to its.projects)) {
            if (rows.isEmpty()) continue
            section(say(heading))
            rowsCard(rows, { it.key.text }) { row -> FolderRow(row, words, does) }
        }
    }
    its?.sheet?.let { FolderSheet(it, FoldersWords(page), does) }
}

/** Below the title of a page about a computer: which one. */
@Composable
internal fun OnComputer(words: Words) = Box(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 8.dp)) { Paragraph(words, isCentered = true) }

/** When the computer is away, the list is read by itself as soon as it's back, and one that is too old can't say it. */
private val Trouble?.canBeTriedAgain get() = when (this) {
    null, Trouble.Away, Trouble.NotOffered -> false
    Trouble.NoAnswer, Trouble.Refused, Trouble.Unreadable -> true
}

@Composable
private fun FolderRow(row: io.cortexkit.alfonso.bridge.folders.Row, words: FoldersWords, does: (OnFolders) -> Unit) {
    val state = words.state(row)
    val why = row.why?.let(words::why)
    // Approved, to be approved and what is under way stand at the end. Why it can't be approved is a sentence and stands below.
    val isSentence = row.state == State.CannotVerify || row.state is State.NotNow
    val below = if (isSentence) why?.then(state) ?: state else why
    val end = state?.takeUnless { isSentence }?.let { End.Value(say(it), if (row.state == State.ToApprove) Tone.Link else Tone.Soft) }
    val path = path(row.path)
    val name = row.name.written()
    Row(
        if (name.isEmpty()) path else own(name), path.takeIf { name.isNotEmpty() }, Start.ASign(Sign.Folder, Tone.Soft), end,
        onTap = { does(OnFolders.Press(row.key)) }.takeIf { row.state == State.ToApprove }, note = below?.let { say(it) },
        noteTone = if (why == null) Tone.Soft else Tone.Amber,
    )
}

@Composable
private fun TappedRow(tapped: Tapped, words: FoldersWords) {
    val name = tapped.name.written()
    val path = path(tapped.path)
    Row(if (name.isEmpty()) path else own(name), path.takeIf { name.isNotEmpty() }, Start.ASign(Sign.Folder, Tone.Soft), note = say(words.tapped(tapped)))
}

/** The last question before Fonsos may work in a folder. The computer checks after it who says yes. */
@Composable
private fun FolderSheet(sheet: Sheet, words: FoldersWords, does: (OnFolders) -> Unit) {
    val closes = { does(OnFolders.Dismiss) }
    val noYes = words.noYes(sheet)?.let { say(it) }
    // Another folder stands there now, or one that nobody can be sure of. This sheet can never get a yes any more.
    val isOver = sheet.state == SheetState.Changed || sheet.state == SheetState.CannotVerify
    io.cortexkit.alfonso.ui.Sheet(
        closes, say(words.title(sheet)),
        foot = {
            val press = when {
                noYes == null -> Press.Yes
                sheet.state == SheetState.Reading -> Press.Unsure(noYes)
                else -> Press.Not(noYes)
            }
            MainButton(say(R.string.act_approve), { does(OnFolders.Approve(sheet.id)) }, press)
            MainButton(say(if (isOver) R.string.page_close else R.string.cancel), closes, look = ButtonLook.Plain)
        },
    ) {
        Card {
            if (sheet.name.isNotEmpty()) Paragraph(sheet.name.shown(), Letters.Title)
            Paragraph(sheet.path.flatMap { it.parts }.shown(), Letters.Body)
        }
        Box(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 16.dp)) { Paragraph(say(R.string.folders_warning)) }
    }
}

/** With a code for each character that nobody could see, so that two paths that aren't the same never look so. */
private fun List<Part>.written(): String = joinToString("") {
    when (it) {
        is Part.Words -> it.text
        is Part.Code -> it.text
        is Part.Lookalike -> it.text
    }
}

private fun path(steps: List<PathStep>): Words = exact(steps.joinToString("") { it.parts.written() })

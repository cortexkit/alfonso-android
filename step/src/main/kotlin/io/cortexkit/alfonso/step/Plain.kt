package io.cortexkit.alfonso.step

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.NonRestartableComposable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.key
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.CopyIs
import io.cortexkit.alfonso.bridge.OnStep
import io.cortexkit.alfonso.bridge.RowsFrom
import io.cortexkit.alfonso.bridge.chat.First
import io.cortexkit.alfonso.bridge.chat.Origin
import io.cortexkit.alfonso.bridge.chat.Printing
import io.cortexkit.alfonso.bridge.chat.Step
import io.cortexkit.alfonso.bridge.chat.Whole
import io.cortexkit.alfonso.bridge.shells.Copied
import io.cortexkit.alfonso.bridge.shells.Head
import io.cortexkit.alfonso.bridge.shells.Text
import io.cortexkit.alfonso.bridge.shells.What
import io.cortexkit.alfonso.ui.CardPiece
import io.cortexkit.alfonso.ui.Ground
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.PageState
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Section
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wheel
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.StepWords
import io.cortexkit.alfonso.written.BeforeLine
import io.cortexkit.alfonso.written.BringsLines
import io.cortexkit.alfonso.written.LineGround
import io.cortexkit.alfonso.written.LineInCard
import io.cortexkit.alfonso.written.LinesInCard
import io.cortexkit.alfonso.written.WordsOnPage
import io.cortexkit.alfonso.written.rememberLinesInCard
import io.cortexkit.alfonso.written.rememberWordsOnPage

// The page of a step as the app draws it itself: everything that went into the call and came out of it.

/** All that the page needs to put a text among its pieces. */
@Stable
private class TextPieces(val its: LinesInCard, val lines: LinesOfText, val on: WordsOnPage)

@Composable
internal fun plainPage(step: ShownStep, about: String, page: PageState, around: AroundStep, does: (OnStep) -> Unit, goes: (ToStep) -> Unit): Pieces {
    val its = step.step
    val texts = its.first.texts().associateWith { key(about, it.number) { rememberText(step, it, "$about ${it.number}", does) } }
    val pieces = Pieces()
    pieces.one("top") { Spacer(Modifier.height(9.dp)) }
    pieces.first(its, texts, around, step, does)
    StepWords.shortened(its)?.let { pieces.one("shortened") { Note(say(it)) } }
    pieces.Output(step, about, page, around, does)
    pieces.given(step, around, goes)
    pieces.whole(its, does)
    return pieces
}

private fun First.texts(): List<Text> = when (this) {
    First.Nothing, is First.Read -> emptyList()
    is First.Command -> listOfNotNull(about, command)
    is First.Change -> listOf(change.lines)
    is First.Fields -> list.map { it.value }
    is First.Arguments -> listOf(text)
}

/** A text that is there as a whole and only comes in pieces. */
@Composable
private fun rememberText(step: ShownStep, text: Text, about: String, does: (OnStep) -> Unit): TextPieces {
    val lines = remember { LinesOfText() }
    // While the page is made, and not after it: they have to be there when the list asks for them.
    remember(step) { lines.also { it.takes(text, step.linesOf(text)) } }
    val its = rememberLinesInCard(about, lines.source)
    BringsLines(its, text.all) { does(OnStep.Lines(text.number, RowsFrom.At(it))) }
    val on = rememberWordsOnPage()
    return remember(its, on) { TextPieces(its, lines, on) }
}

private fun Pieces.first(step: Step, texts: Map<Text, TextPieces>, around: AroundStep, all: ShownStep, does: (OnStep) -> Unit) {
    StepWords.nothingGiven(step)?.let { one("first") { Note(say(it)) } }
    when (val first = step.first) {
        First.Nothing -> Unit
        is First.Command -> {
            // The title is often the Fonso's own word for what the command is for, and then it has been said.
            first.about?.takeIf { it.whole != step.row.title }?.let { its -> text("about", its, texts.getValue(its), Ground.Plain) }
            text("command", first.command, texts.getValue(first.command), Ground.Code)
            first.folder?.let { folder -> one("folder") { Note(say(StepWords.folder(folder))) } }
        }
        is First.Change -> {
            if (step.row.detail.isNotEmpty()) one("folder") { Note(exact(step.row.detail)) }
            change(first.change.lines, texts.getValue(first.change.lines), first.change.files > 1)
        }
        is First.Read -> {
            one("file") { Note(exact(first.path)) }
            StepWords.first(first)?.let { one("lines") { Note(say(it)) } }
        }
        is First.Fields -> first.list.forEachIndexed { at, field ->
            one("field $at", "section") { Section(own(field.name)) }
            text("field $at", field.value, texts.getValue(field.value))
        }
        is First.Arguments -> {
            one("arguments", "section") { Section(say(StepWords.arguments(step))) }
            text("arguments", first.text, texts.getValue(first.text))
            copy("arguments", all, first.text, around, does)
        }
    }
}

/** A text as a card with its lines. */
private fun Pieces.text(key: String, text: Text, its: TextPieces, stand: Ground = Ground.Card) =
    many(text.lines.toInt(), { "$key ${text.number} ${text.first + it}" }, "line") { at -> OfText(its, text.first + at, at == 0, at == text.lines.toInt() - 1, stand) }

@Composable
private fun OfText(its: TextPieces, number: Long, isFirst: Boolean, isLast: Boolean, stand: Ground = Ground.Card) {
    val what = its.lines.what(number)
    val instead = what?.let(StepWords::line)
    if (instead == null) LineInCard(its.its, number, its.on, isFirst, isLast, stand = stand)
    else CardPiece(isFirst, isLast, stand) { Said(isFirst, isLast) { Paragraph(say(instead), Letters.Small) } }
}

/** Words of the app in the place of a line that isn't here. */
@Composable
private fun Said(isFirst: Boolean, isLast: Boolean, content: @Composable () -> Unit) =
    Box(Modifier.padding(start = 14.dp, end = 14.dp, top = if (isFirst) 12.dp else 2.dp, bottom = if (isLast) 12.dp else 2.dp)) { content() }

/** The changed lines: a card for each place in a file, with where it is above it. The text has a line of its own for that. */
private fun Pieces.change(text: Text, its: TextPieces, hasFiles: Boolean) {
    val last = text.first + text.lines - 1
    many(text.lines.toInt(), { "change ${text.number} ${text.first + it}" }, "line") { at ->
        val number = text.first + at
        val what = its.lines.what(number)
        if (what is What.Head) return@many Place(what.head, hasFiles)
        val isFirst = number == text.first || its.lines.what(number - 1) is What.Head
        val isLast = number == last || its.lines.what(number + 1) is What.Head
        val (old, new) = when (what) {
            is What.Same -> what.old to what.new
            is What.Gone -> what.line to null
            is What.New -> null to what.line
            else -> null to null
        }
        val ground = when (what) {
            is What.Gone -> LineGround.Gone
            is What.New -> LineGround.New
            else -> LineGround.None
        }
        val instead = what?.let(StepWords::line)
        if (instead != null) return@many CardPiece(isFirst, isLast) { Said(isFirst, isLast) { Paragraph(say(instead), Letters.Small) } }
        val highest = its.lines.highest
        LineInCard(its.its, number, its.on, isFirst, isLast, remember(old, new, highest) { BeforeLine.OldAndNew(old, new, highest) }, ground)
    }
}

@Composable
internal fun AddedAndRemoved(added: Long, removed: Long) = Row(horizontalArrangement = Arrangement.spacedBy(5.dp)) {
    StepWords.added(added)?.let { Paragraph(say(it), Letters.Meta, Tone.Moss) }
    StepWords.removed(removed)?.let { Paragraph(say(it), Letters.Meta, Tone.Brick) }
}

@Composable
private fun Place(head: Head, hasFiles: Boolean) {
    val words = StepWords.line(What.Head(head)) ?: return
    Section(say(words)) { AddedAndRemoved(head.added, head.removed) }
    if (hasFiles) Note(exact(listOfNotNull(head.path, head.to).joinToString(" → ")))
    StepWords.changed(head)?.let { Note(say(it)) }
}

/**
 * What the call has given back.
 *
 * It isn't restartable, because it only adds to the pieces of the page: when the output has another line, the whole page has to be put together anew. Alone it
 * would add its pieces once more to a list that nobody reads.
 */
@Composable
@NonRestartableComposable
internal fun Pieces.Output(step: ShownStep, about: String, page: PageState, around: AroundStep, does: (OnStep) -> Unit) {
    val its = step.step
    val printing = its.output
    val follows = rememberFollowing(about, its, page, does)
    val output = remember(about) { OutputOnPage() }
    if (printing != null) remember(output) { output.also { it.begins(printing, step.linesOf(printing.text)) } }
    if (printing == null || printing.text.lines == 0L) {
        // The core only gives the output of a change when it has failed. Otherwise the lines say it.
        // And where the result isn't stored, that is said below.
        val isExpected = when (its.whole) {
            Whole.Reading -> its.size != null
            Whole.NotStored -> StepWords.state(its.row.state) != null
            Whole.Here, Whole.Failed -> true
        } && its.first !is First.Change
        if (isExpected) one("no output") { Note(say(StepWords.noOutput(its))) }
        return
    }
    one("output", "section") { OutputHead(printing) }
    // Always there, so that the lines have the same place in the page with it and without it.
    one("earlier") { if (output.hasEarlier) StepWords.earlier(printing)?.let { Note(say(it)) } }
    val lines = output.lines
    val rows = output.rows
    val card = rememberLinesInCard("$about output", lines.source)
    BringsLines(card, rows.all, if (follows()) rows.all.last else rows.all.first) { does(OnStep.Lines(output.number, RowsFrom.At(it))) }
    val on = rememberWordsOnPage()
    val text = remember(card, on, lines) { TextPieces(card, lines, on) }
    val first = count
    many(rows.count, { "output ${rows.lineAt(it) ?: "gap"}" }, "line") { at ->
        val number = rows.lineAt(at) ?: return@many StepWords.earlier(printing)?.let { Note(say(it)) } ?: Unit
        OfText(text, number, number == rows.all.first || number == rows.kept?.first, number == rows.all.last || number == rows.kept?.last)
    }
    copy("output", step, printing.text, around, does)
    Follows(output, step, page, first, count, follows)
}

@Composable
private fun OutputHead(output: Printing) = Section(say(R.string.step_output)) {
    Paragraph(say(StepWords.output(output)), Letters.Meta, if (output.hasFailed && output.from == Origin.Stored) Tone.Brick else Tone.Soft)
}

/** "Copy" below a text, and "Share" when it's too large for that. */
private fun Pieces.copy(key: String, step: ShownStep, text: Text, around: AroundStep, does: (OnStep) -> Unit) = one("$key copy") {
    val tooLarge = around.tooLarge?.takeIf { (number, _) -> number == text.number }?.second
    if (tooLarge != null) StepWords.copied(Copied.TooLarge(tooLarge))?.let { Note(say(it)) }
    Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp), Arrangement.spacedBy(8.dp, Alignment.End)) {
        if (tooLarge != null) SmallButton(say(R.string.written_share), { does(OnStep.Share(text.number)) }, if (step.news.file == CopyIs.Coming) Press.UnderWay else Press.Yes, sign = Sign.Share)
        else SmallButton(say(R.string.copy), { does(OnStep.Copy(text.number)) }, sign = Sign.Copy)
    }
    if (tooLarge != null) StepWords.copy(step.news.file)?.let { Note(say(it)) }
}

/** What is still missing of the call. It stands below what is there, so that nothing moves when it goes. */
private fun Pieces.whole(step: Step, does: (OnStep) -> Unit) {
    val words = StepWords.whole(step.whole) ?: return
    // While it runs, the page says so at its top.
    if (step.whole == Whole.NotStored && StepWords.state(step.row.state) != null) return
    one("whole") {
        Row(Modifier.padding(start = if (step.whole == Whole.Reading) 22.dp else 0.dp), verticalAlignment = Alignment.CenterVertically) {
            if (step.whole == Whole.Reading) Box(Modifier.padding(bottom = 14.dp)) { Wheel() }
            Note(say(words))
        }
        if (step.whole == Whole.Failed) Box(Modifier.padding(horizontal = 16.dp)) { SmallButton(say(R.string.try_again), { does(OnStep.Again) }) }
    }
}

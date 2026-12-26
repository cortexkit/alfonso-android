package io.cortexkit.alfonso.step

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.OnStep
import io.cortexkit.alfonso.bridge.chat.CallState
import io.cortexkit.alfonso.bridge.chat.DetailState
import io.cortexkit.alfonso.bridge.chat.Origin
import io.cortexkit.alfonso.bridge.chat.Tone as ToneOfRemark
import io.cortexkit.alfonso.bridge.chat.Whole
import io.cortexkit.alfonso.bridge.display.Opens
import io.cortexkit.alfonso.bridge.display.PageCard
import io.cortexkit.alfonso.bridge.display.Shows
import io.cortexkit.alfonso.ui.CardPiece
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Ground
import io.cortexkit.alfonso.ui.InLine
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.PageState
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wheel
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.StepWords
import io.cortexkit.alfonso.written.BeforeLine
import io.cortexkit.alfonso.written.LineInCard

// The page that the maker of a tool has drawn, or that all of our apps have for a tool whose maker hasn't. Anybody can be a maker, so what stands here is shown and
// does nothing: no address opens, nothing can be typed or sent, and a tap only copies, or leads to a page of the app that the app itself has offered. Its cards
// have no line and no shadow, unlike the app's own.

/** What the parts need of the page around them. */
@Immutable
internal class OfMaker(val step: ShownStep, val tree: Tree, val around: AroundStep, val goes: (ToStep) -> Unit) {
    /** Null for what this app has no page for. */
    fun opens(what: Opens?): (() -> Unit)? = what?.takeIf(around.opens)?.let { { goes(ToStep.Thing(it)) } }

    /**
     * The head of the page says this already, and says it quietly: a call that was stopped, was refused or never ran hasn't failed. So what the page repeats of it
     * doesn't stand there in red either.
     */
    fun isSaidQuietly(words: String): Boolean {
        val remark = (step.step.row.state as? CallState.Ended)?.remark ?: return false
        return !step.step.row.failed && remark.tone == ToneOfRemark.Quiet && words.startsWith(remark.text)
    }
}

/**
 * The page that a tool has for its calls, drawn by its maker or the same in all of our apps.
 *
 * @param onDetails to the page that the app draws itself, with everything that went into the call and came out of it.
 * @return null while a very long page is still taken apart.
 */
@Composable
internal fun makersPage(
    step: ShownStep, card: PageCard, about: String, page: PageState, around: AroundStep, does: (OnStep) -> Unit, goes: (ToStep) -> Unit, onDetails: () -> Unit,
): Pieces? {
    val plan = rememberPlan(card) ?: return null
    val tree = plan.tree
    val of = remember(step, tree, around, goes) { OfMaker(step, tree, around, goes) }
    val codes = remember(plan, about) { plan.codes.associate { it.at to ComingCode("$about ${it.at}", it.code) } }
    // Which of the folded texts somebody has opened, by what stands in them: their places can be others when the page of a running call goes on.
    var open by rememberSaveable(about) { mutableStateOf(emptyList<Int>()) }
    val pieces = Pieces()
    pieces.one("top") { Spacer(Modifier.height(9.dp)) }
    fun put(root: Root) {
        when (root) {
            is Root.OfLines -> {
                val name = nameOf(tree, root)
                pieces.lines(codes.getValue(root.at), of, if (root.folded == null || name in open) null else root.folded) { open = open + name }
            }
            is Root.OfWords -> {
                val name = nameOf(tree, root)
                pieces.words(root, isOpen = root.beginning == null || name in open) { open = open + name }
            }
            is Root.OfRows -> pieces.rows(of, root)
            is Root.OfPrinting -> root.inner.forEach(::put)
            is Root.Whole -> pieces.whole(of, root.at)
        }
    }
    // Only one that is still running is followed. A page has one such part.
    val printing = step.step.output?.takeIf { it.from != Origin.Stored }
    for (root in plan.roots) if (root is Root.OfPrinting && printing != null) key(root.at) { pieces.Output(step, about, page, around, does) } else put(root)
    // A maker doesn't always name the pictures that came with the call, and the person still wants to see them.
    val unnamed = remember(step, tree) { tree.doesNotName(step.step.pictures).take(MOST_UNNAMED) }
    pieces.pictures(step, unnamed, around, goes)
    pieces.foot(step, does, onDetails)
    BringsCodes(remember(codes) { codes.values.toList() }, page)
    return pieces
}

private fun nameOf(tree: Tree, root: Root) = (tree.parts[root.at].shows as? Shows.Source)?.source?.text.hashCode()

/** As on the iPhone. All of them are behind "Details". */
private const val MOST_UNNAMED = 8

/** A part that is one piece of the page as it is. */
private fun Pieces.whole(of: OfMaker, at: Int) {
    val shows = of.tree.parts[at].shows
    when {
        shows is Shows.Opens -> of.opens(shows.opens)?.let { opens -> one("part $at") { WayRow(shows.label, opens) } }
        // It has its room at the sides itself, as every heading of the app.
        shows is Shows.Caption -> one("part $at", "section") { OfMakerPart(of, at, isInside = false) }
        else -> one("part $at") { OnPageItself(of, at) }
    }
}

@Composable
private fun OnPageItself(of: OfMaker, at: Int) {
    val shows = of.tree.parts[at].shows
    if (shows is Shows.Group && shows.group.card) return OfMakerPart(of, at, isInside = false)
    val side = if (shows.hasGround()) 16.dp else 20.dp
    Box(Modifier.padding(start = side, end = side, bottom = 12.dp).fillMaxWidth()) { OfMakerPart(of, at, isInside = true) }
}

/** It stands on a ground of its own, which begins further out than words do. */
private fun Shows.hasGround() = this is Shows.Callout || this is Shows.Slot

/** A row that leads somewhere, in the look of the maker's cards. */
@Composable
internal fun WayRow(words: String, onTap: () -> Unit, isInside: Boolean = false) =
    CardPiece(isFirst = true, isLast = true, Ground.Plain, isInside) { Row(own(words), end = End.Arrow, onTap = onTap) }

/** @param until so many lines are seen until somebody wants all of them. Null for all. */
private fun Pieces.lines(its: ComingCode, of: OfMaker, until: Int?, onOpen: () -> Unit) {
    val first = count
    val key = its.about
    its.code.chunks.forEachIndexed { at, chunk ->
        when (chunk) {
            is Chunk.AFile -> one("$key file $at") { OfFile(chunk) }
            is Chunk.Small -> one("$key small $at") { Note(say(chunk.words)) }
            is Chunk.ACard -> {
                val hasTitle = chunk.title.isNotEmpty()
                val all = (chunk.lines.last - chunk.lines.first + 1).toInt()
                val seen = minOf(all, until ?: all)
                if (hasTitle) one("$key title $at") { CardPiece(isFirst = true, isLast = seen == 0, Ground.Plain) { OfGroup(chunk, of.opens(chunk.opens)) } }
                many(seen, { "$key line ${chunk.lines.first + it}" }, "line") { nth -> ComingLine(its, chunk.lines.first + nth, isFirst = nth == 0 && !hasTitle, isLast = nth == seen - 1) }
                if (seen < all) showAll("$key all", onOpen)
            }
        }
    }
    its.pieces = first..<count
}

private fun Pieces.words(its: Root.OfWords, isOpen: Boolean, onOpen: () -> Unit) {
    val pieces = if (isOpen) its.pieces else listOf(its.beginning.orEmpty())
    // Markdown stands here as it was written: only the core can make blocks of it, and it gives none for a card.
    many(pieces.size, { "words ${its.at} $it" }, if (its.isCode) "code words" else "words") { nth ->
        val (isFirst, isLast) = (nth == 0) to (nth == pieces.lastIndex)
        if (its.isCode) CardPiece(isFirst, isLast, Ground.Plain) {
            Box(Modifier.padding(start = 14.dp, end = 14.dp, top = if (isFirst) 11.dp else 0.dp, bottom = if (isLast) 11.dp else 0.dp)) { Paragraph(own(pieces[nth]), Letters.Code) }
        } else Box(Modifier.padding(start = 20.dp, end = 20.dp, bottom = if (isLast) 12.dp else 0.dp)) { Paragraph(own(pieces[nth]), Letters.Body) }
    }
    if (!isOpen) showAll("words ${its.at} all", onOpen)
    StepWords.moreLines(its.leftOut)?.let { one("words ${its.at} more") { Note(say(it)) } }
}

private fun Pieces.showAll(key: String, onOpen: () -> Unit) = one(key) { Box(Modifier.padding(start = 20.dp, bottom = 6.dp)) { TextLink(say(R.string.history_show_all), onOpen) } }

private fun Pieces.rows(of: OfMaker, its: Root.OfRows) {
    val shows = of.tree.parts[its.at].shows
    many(its.count, { "row ${its.at} $it" }, "row") { nth -> CardPiece(nth == 0, nth == its.count - 1, Ground.Plain) { RowOfPart(of, shows, nth) } }
    StepWords.more(its.leftOut)?.let { one("row ${its.at} more") { Note(say(it)) } }
}

@Composable
internal fun CodeLineOf(made: CodeOnPage, number: Long, isFirst: Boolean, isLast: Boolean, ground: Ground = Ground.Plain, isInside: Boolean = false) {
    val line = made.code.lines[(number - 1).toInt()]
    val before = when (made.code.columns) {
        0 -> BeforeLine.Nothing
        1 -> BeforeLine.Number(line.new, made.code.highest)
        else -> BeforeLine.OldAndNew(line.old, line.new, made.code.highest)
    }
    LineInCard(made.its, number, made.on, isFirst, isLast, before, line.ground, ground, isInside)
}

/** The name of a place in which something was found, above its lines. */
@Composable
internal fun OfGroup(chunk: Chunk.ACard, onTap: (() -> Unit)?) {
    val detail = chunk.detail.takeIf { it.isNotEmpty() }
    if (onTap != null) return Row(own(chunk.title), detail?.let(::own), end = End.Arrow, onTap = onTap)
    Column(Modifier.padding(start = 14.dp, end = 14.dp, top = 11.dp, bottom = 2.dp)) {
        Paragraph(own(chunk.title), Letters.RowName)
        if (detail != null) Paragraph(own(detail), Letters.Small)
    }
}

@Composable
internal fun OfFile(file: Chunk.AFile) = Column(Modifier.padding(start = 20.dp, end = 20.dp, top = 4.dp, bottom = 8.dp)) {
    InLine {
        if (file.name.isNotEmpty()) Paragraph(own(file.name), Letters.RowName)
        AddedAndRemoved(file.added ?: 0, file.removed ?: 0)
    }
    if (file.folder.isNotEmpty()) Paragraph(exact(file.folder), Letters.Small)
    for (one in file.about) Paragraph(say(one), Letters.Small)
}

/** What stands below the maker's parts: what is still to come of them, and the way to everything that the app knows of the call. */
private fun Pieces.foot(step: ShownStep, does: (OnStep) -> Unit, onDetails: () -> Unit) {
    val its = step.step
    val isReading = its.detail == DetailState.Reading || its.whole == Whole.Reading
    val hasFailed = its.detail == DetailState.Failed || its.whole == Whole.Failed
    if (hasFailed) one("not read") {
        StepWords.whole(Whole.Failed)?.let { Note(say(it)) }
        Box(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp)) { SmallButton(say(R.string.try_again), { does(OnStep.Again) }) }
    } else if (isReading) one("comes") { Box(Modifier.padding(start = 22.dp, bottom = 14.dp)) { Wheel() } }
    one("details") { CardPiece(isFirst = true, isLast = true, Ground.Plain) { Row(say(R.string.details), end = End.Arrow, onTap = onDetails) } }
}

/** The color of a few words of the maker. There are only the app's own. */
internal fun io.cortexkit.alfonso.bridge.display.Tone.shown(quiet: Tone = Tone.Soft): Tone = when (this) {
    io.cortexkit.alfonso.bridge.display.Tone.Plain -> Tone.Ink
    io.cortexkit.alfonso.bridge.display.Tone.Quiet -> quiet
    io.cortexkit.alfonso.bridge.display.Tone.Info -> Tone.Link
    io.cortexkit.alfonso.bridge.display.Tone.Good -> Tone.Moss
    io.cortexkit.alfonso.bridge.display.Tone.Careful -> Tone.Amber
    io.cortexkit.alfonso.bridge.display.Tone.Bad -> Tone.Brick
}

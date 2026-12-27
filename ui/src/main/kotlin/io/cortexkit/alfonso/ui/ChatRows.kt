package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.Face as Typeface
import io.cortexkit.alfonso.design.R
import io.cortexkit.alfonso.design.TextLook
import kotlin.math.roundToInt

// The rows of a chat that aren't a message: what the Fonso did, what reached it, and what the app says.

/** Everything here is read in the person's own letters, so with large ones what stood beside something goes below it. */
internal val areLettersLarge: Boolean @Composable get() = LocalDensity.current.fontScale > 1.3f

/** One stop for TalkBack. A tap leads somewhere, if [onTap] says so, and what a long press on the row offers is among its actions. */
@Composable
private fun Modifier.asOne(corner: Dp, onTap: (() -> Unit)?): Modifier {
    val hold = LocalHold.current
    val offers = if (hold == null) this else semantics { hold.actions.takeIf { it.isNotEmpty() }?.let { customActions = it } }
    return if (onTap == null) offers.semantics(mergeDescendants = true) {} else offers.pressed(Press.Yes, corner, onPress = onTap)
}

/** A row of a chat that isn't a message. @param held what a long press on it offers. */
@Composable
fun HeldRow(held: List<MenuItem>, content: @Composable () -> Unit) = Held(held) { touch, _ -> Box(touch) { content() } }

// ---- A step of the work ----

/** How a step of a Fonso's work stands, at the end of its line. */
@Immutable
sealed interface WorkEnd {
    /**
     * @property says what TalkBack says of the wheel.
     * @property began since when, for the time that counts beside the wheel. Zero when nobody knows it.
     */
    data class Runs(val says: Words, val began: Long = 0) : WorkEnd

    /** A few words, such as how long it took. */
    data class Said(val words: Words, val tone: Tone = Tone.Soft) : WorkEnd

    /** New lines and lines that went. */
    data class Lines(val added: Words, val removed: Words) : WorkEnd

    /** Words in boxes, as the maker of the tool has them. */
    data class Boxes(val marks: List<CardMark>) : WorkEnd
}

/**
 * What stands below the line of a step. It's always as high as [lines] lines, whatever is in it, so that nothing moves when it comes.
 *
 * @property isCode the letters are those of code, and a line that is too long is cut.
 * @property hasGround it stands on a ground of its own.
 */
@Immutable
data class WorkBelow(val lines: Int, val isCode: Boolean, val hasGround: Boolean, val words: Words?)

/**
 * One step of the work, in a [TalkPiece] of [TalkGround.Work].
 *
 * The end of the line takes its room first. What stands behind the title has two fifths of the rest, and more if the title leaves it. The title has what is left.
 *
 * @param hasLine a line parts it from what stands above it in the same box.
 * @param isWrong it failed, so its sign is red.
 * @param isCode the title is a command or something else that a computer has written.
 * @param cutsMiddle a title that is too long is cut in its middle, so that its end stays.
 * @param dropped what TalkBack says of a step that has left what the Fonso keeps in mind. It's paler then. Null for all others.
 */
@Composable
fun WorkLine(
    sign: Sign, title: Words, detail: Words?, end: WorkEnd?, hasLine: Boolean, isWrong: Boolean = false, isCode: Boolean = false, cutsMiddle: Boolean = false, dropped: Words? = null,
    below: WorkBelow? = null, onTap: (() -> Unit)? = null,
) {
    val look = LocalLook.current
    val line = look.colors.hairline
    val touch = Modifier.semantics { standsClose = true }.asOne(8.dp, onTap)
    val says = if (dropped == null) Modifier else Modifier.semantics { stateDescription = dropped.said }
    val parts = if (!hasLine) Modifier else Modifier.drawBehind { drawRect(line, size = Size(size.width, 0.75.dp.toPx())) }
    val isLarge = areLettersLarge
    // Not as high as a finger wants it: many of them stand below each other, and Compose gives a touch between two to the nearer one.
    Column(says.then(touch).then(parts).fillMaxWidth().padding(vertical = 7.dp).then(if (dropped == null) Modifier else Modifier.alpha(0.55f)), Arrangement.Center) {
        Row(Modifier.heightIn(min = 24.dp), Arrangement.spacedBy(8.dp), if (isLarge) Alignment.Top else Alignment.CenterVertically) {
            Drawn(sign, 16.dp, if (isWrong) look.colors.brick else look.colors.soft, if (isLarge) Modifier.padding(top = 6.dp) else Modifier)
            if (isLarge) Column(Modifier.weight(1f)) {
                Titled(title, isCode, cutsMiddle, Int.MAX_VALUE)
                if (detail != null) Text(detail, TextLook.toolDetail, look.colors.soft)
                if (end != null) Ended(end, isBelow = true)
            } else {
                Layout({ Titled(title, isCode, cutsMiddle, 1); if (detail != null) Text(detail, TextLook.toolDetail, look.colors.soft, lines = 1) }, Modifier.weight(1f)) { its, constraints ->
                    val loose = constraints.copy(minWidth = 0, minHeight = 0)
                    val gap = 8.dp.roundToPx()
                    val second = its.getOrNull(1)?.let {
                        val left = constraints.maxWidth - gap - its[0].maxIntrinsicWidth(constraints.maxHeight)
                        it.measure(loose.copy(maxWidth = minOf(it.maxIntrinsicWidth(constraints.maxHeight), maxOf(constraints.maxWidth * 2 / 5, left))))
                    }
                    val first = its[0].measure(loose.copy(maxWidth = (constraints.maxWidth - if (second == null) 0 else second.width + gap).coerceAtLeast(0)))
                    val height = maxOf(first.height, second?.height ?: 0)
                    layout(constraints.maxWidth, height) {
                        first.placeRelative(0, (height - first.height) / 2)
                        second?.placeRelative(first.width + gap, (height - second.height) / 2)
                    }
                }
                if (end != null) Ended(end, isBelow = false)
            }
        }
        if (below != null && below.lines > 0) Below(below)
    }
}

/** A title that is code, as large as the others beside it. */
private val codeTitle = TextLook(Typeface.CODE, 400, R.dimen.text_code, R.dimen.line_code)

/** The small letters of what a tool has printed, in a row. */
private val rowCode = TextLook(Typeface.CODE, 400, R.dimen.text_code, R.dimen.line_code)

@Composable
private fun Titled(words: Words, isCode: Boolean, cutsMiddle: Boolean, lines: Int) = BasicText(
    words.shown, if (words.shown == words.said) Modifier else Modifier.semantics { contentDescription = words.said },
    LocalLook.current.style(if (isCode) codeTitle else TextLook.tool).merge(color = colors.ink, textDirection = words.direction), maxLines = lines,
    overflow = if (lines == Int.MAX_VALUE) TextOverflow.Clip else if (cutsMiddle) TextOverflow.MiddleEllipsis else TextOverflow.Ellipsis,
)

/** @param isBelow it has a line of its own below the title, as with large letters. */
@Composable
private fun Ended(end: WorkEnd, isBelow: Boolean) {
    val look = colors
    when (end) {
        is WorkEnd.Runs -> if (end.began <= 0) Runs(end.says) else Row(Modifier.roomForTime(isBelow), Arrangement.spacedBy(6.dp, if (isBelow) Alignment.Start else Alignment.End), Alignment.CenterVertically) {
            Runs(end.says)
            RunningTime(end.began)
        }
        is WorkEnd.Said -> Text(end.words, TextLook.meta, end.tone.color(look))
        is WorkEnd.Lines -> Row(horizontalArrangement = Arrangement.spacedBy(3.dp)) {
            Text(end.added, TextLook.meta, look.soft)
            Text(end.removed, TextLook.meta, look.soft)
        }
        is WorkEnd.Boxes -> FlowRow(horizontalArrangement = Arrangement.spacedBy(5.dp), verticalArrangement = Arrangement.spacedBy(3.dp)) { for (mark in end.marks) Badge(mark.words, mark.tone) }
    }
}

@Composable
private fun Runs(says: Words) = Box(Modifier.semantics { contentDescription = says.said }) { Wheel() }

/** TalkBack says it with the row, and isn't told that it changes: it would say each second. */
@Composable
private fun RunningTime(began: Long) {
    val words = runningSince(began) ?: return
    val text = remember(words) {
        buildAnnotatedString {
            // All digits are as wide as each other then, so the wheel stands still while the seconds count. It's only for them, because it would make the
            // spaces as wide as a digit, too.
            for (sign in words.shown) if (sign.isDigit()) withStyle(EVEN) { append(sign) } else append(sign)
        }
    }
    BasicText(text, style = LocalLook.current.style(TextLook.meta).merge(color = colors.soft), maxLines = 1)
}

/**
 * The room that the time will need is kept from the beginning, so that neither a title that is cut nor the row below moves when the number comes and grows.
 *
 * @param isBelow nothing stands beside it, so only its height counts.
 */
@Composable
private fun Modifier.roomForTime(isBelow: Boolean): Modifier {
    val style = LocalLook.current.style(TextLook.meta)
    return with(LocalDensity.current) {
        val high = this@roomForTime.heightIn(min = style.lineHeight.toDp())
        if (isBelow) high else high.widthIn(min = 22.dp + style.fontSize.toDp() * LONGEST_TIME)
    }
}

private val EVEN = SpanStyle(fontFeatureSettings = "tnum")

/** So wide is "59 m 59 s", counted in the size of its letters. */
private const val LONGEST_TIME = 4.6f

/** What doesn't fit is cut off: the page of the step has all of it. */
@Composable
private fun Below(below: WorkBelow) {
    val look = LocalLook.current
    val type = if (below.isCode) rowCode else TextLook.second
    val line = with(LocalDensity.current) { look.style(type).lineHeight.toDp() }
    val ground = if (below.hasGround) Modifier.box(look.colors.card, 6.dp) else Modifier
    Box(Modifier.padding(start = 24.dp, top = 5.dp).fillMaxWidth().then(ground).padding(if (below.hasGround) 9.dp else 0.dp, if (below.hasGround) 7.dp else 0.dp).height(line * below.lines).clipToBounds()) {
        if (below.words != null) BasicText(
            below.words.shown, style = look.style(type).merge(color = look.colors.soft, textDirection = below.words.direction), maxLines = below.lines, softWrap = !below.isCode,
            overflow = if (below.isCode) TextOverflow.Clip else TextOverflow.Ellipsis,
        )
    }
}

/** Below words that the model doesn't have. */
@Composable
fun TalkStopped(words: Words) = Text(words, TextLook.toolDetail, colors.soft, Modifier.fillMaxWidth().padding(start = TALK_SIDE + 2.dp, end = TALK_SIDE + 2.dp, top = 8.dp))

/**
 * Words beside a sign in a box of work: what a module has told the Fonso, or anything else that isn't a step.
 *
 * @param by who says it, before the words.
 */
@Composable
fun WorkWords(sign: Sign, by: Words?, words: Words) {
    val look = colors
    Row(Modifier.asOne(0.dp, null).fillMaxWidth().padding(vertical = 7.dp), Arrangement.spacedBy(8.dp)) {
        Drawn(sign, 16.dp, look.soft, Modifier.padding(top = 2.dp))
        Column(Modifier.weight(1f)) {
            if (by != null) Text(by, TextLook.meta, look.soft)
            Text(words, TextLook.second, look.soft)
        }
    }
}

/**
 * The line of a stretch of work: what was done in it. A tap opens and closes it.
 *
 * @param failed how many of its steps have failed.
 * @param took how long it was, and what it has cost.
 */
@Composable
fun StretchLine(done: Words, failed: Words?, took: Words?, isOpen: Boolean, onTurn: () -> Unit) = Box(Modifier.fillMaxWidth().padding(start = TALK_SIDE, end = TALK_SIDE, top = 6.dp)) {
    val look = colors
    // A finger finds it in 48, of which the ground takes 36.
    Row(
        Modifier.fillMaxWidth().folds(isOpen, onTurn).pressed(Press.Yes, 10.dp, inside = 6.dp, onPress = onTurn).heightIn(min = 48.dp).drawBehind {
            val free = 6.dp.toPx()
            drawRoundRect(look.reply, Offset(0f, free), Size(size.width, size.height - 2 * free), CornerRadius(10.dp.toPx()))
        }.padding(start = 12.dp, end = 10.dp, top = 13.dp, bottom = 13.dp),
        Arrangement.spacedBy(8.dp), Alignment.CenterVertically,
    ) {
        FlowRow(Modifier.weight(1f), Arrangement.spacedBy(8.dp), itemVerticalAlignment = Alignment.CenterVertically) {
            Text(done, TextLook.toolDetail, if (isOpen) look.ink else look.soft)
            if (failed != null) Text(failed, TextLook.toolDetail, look.brick)
        }
        if (took != null) Text(took, TextLook.meta, look.soft)
        Drawn(if (isOpen) Sign.Up else Sign.Down, 16.dp, look.soft)
    }
}

// ---- What the app says ----

/**
 * What the app says in the middle of a chat.
 *
 * @param more a second sentence.
 * @param details what somebody else has said about it, and who. It's folded, and [open] is the button for it.
 */
@Composable
fun ChatNote(words: Words, tone: Tone = Tone.Soft, more: Words? = null, details: Pair<Words, Words>? = null, open: Words? = null) {
    var isOpen by rememberSaveable { mutableStateOf(false) }
    Column(Modifier.fillMaxWidth().padding(start = 24.dp, end = 24.dp, top = 14.dp, bottom = 2.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        Column(Modifier.asOne(0.dp, null), horizontalAlignment = Alignment.CenterHorizontally) {
            Text(words, TextLook.toolDetail, tone.color(colors), align = TextAlign.Center)
            if (more != null) Text(more, TextLook.toolDetail, colors.soft, align = TextAlign.Center)
        }
        if (details == null || open == null) return@Column
        TextLink(open, { isOpen = !isOpen })
        if (isOpen) Column(Modifier.semantics(mergeDescendants = true) {}.fillMaxWidth().box(colors.card, 12.dp, colors.hairline).padding(horizontal = 13.dp, vertical = 10.dp), Arrangement.spacedBy(3.dp)) {
            Text(details.first, TextLook.meta, colors.soft)
            Text(details.second, TextLook.second, colors.ink)
        }
    }
}

// ---- Cards ----

/** Cards keep their distance to the next thing below them, and in a chat everything keeps it above. This moves it there. */
@Composable
fun InTalk(content: @Composable () -> Unit) = Box(
    Modifier.layout { its, constraints ->
        val placed = its.measure(constraints)
        layout(placed.width, placed.height) { placed.place(0, 12.dp.roundToPx()) }
    },
) { content() }

/** Who has sent something, or gets it. @property face null for somebody without one, and then [sign] stands there. */
@Immutable
data class Sender(val name: Words, val face: FaceOf?, val sign: Sign = Sign.Bell)

/**
 * Something that has reached a Fonso, or that it has sent to somebody else.
 *
 * @property time and [marks] stand at the end of the first line.
 * @property title what it's about, and [lead] what its words begin with, such as who has written it.
 * @property onTap where it leads. Null when it leads nowhere.
 */
@Immutable
class InLetter(
    val from: Sender, val to: Sender?, val time: Words?, val marks: List<CardMark>, val title: Words?, val lead: Words?, val words: Words?, val onTap: (() -> Unit)?,
)

/**
 * A card with one or several of them.
 *
 * @param how how they came: "Woken · 14:02".
 */
@Composable
fun LetterCard(letters: List<InLetter>, how: Words? = null) {
    val look = LocalLook.current
    Column(Modifier.fillMaxWidth().padding(start = TALK_SIDE, end = TALK_SIDE, top = 14.dp)) {
        if (how != null) Text(how, TextLook.meta, look.colors.soft, Modifier.padding(start = 14.dp, bottom = 5.dp))
        Column(Modifier.fillMaxWidth().cardBack(look)) {
            letters.forEachIndexed { at, letter ->
                if (at > 0) Spacer(Modifier.padding(horizontal = 14.dp).fillMaxWidth().height(0.75.dp).drawBehind { drawRect(look.colors.hairline) })
                Letter(letter)
            }
        }
    }
}

@Composable
private fun Letter(letter: InLetter) {
    val look = colors
    val touch = Modifier.asOne(18.dp, letter.onTap)
    Column(touch.fillMaxWidth().padding(start = 14.dp, end = 14.dp, top = 11.dp, bottom = 12.dp), Arrangement.spacedBy(4.dp)) {
        val names = @Composable {
            FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(2.dp), itemVerticalAlignment = Alignment.CenterVertically) {
                Named(letter.from)
                if (letter.to != null) {
                    Drawn(Sign.Go, 13.dp, look.faint)
                    Named(letter.to)
                }
                for (mark in letter.marks) Badge(mark.words, mark.tone)
            }
        }
        if (letter.time == null) names() else WordsAndEnd(names, { Text(letter.time, TextLook.meta, look.faint) }, isAtTop = true)
        if (letter.title != null) Text(letter.title, TextLook.option, look.ink)
        if (letter.lead != null || letter.words != null) Text(listOfNotNull(letter.lead, letter.words).reduce { one, other -> one + other }, TextLook.second, look.ink, lines = if (areLettersLarge) 6 else 3)
    }
}

@Composable
private fun Named(of: Sender) = Row(horizontalArrangement = Arrangement.spacedBy(5.dp), verticalAlignment = Alignment.CenterVertically) {
    if (of.face != null) Face(of.face, FaceSize.Line) else Drawn(of.sign, 15.dp, colors.soft)
    Text(of.name, TextLook.label, colors.soft)
}

/** A call that is over. @param onTap to what was said. Null when nothing of it was kept, and then there's no arrow. */
@Composable
fun CallCard(title: Words, under: Words, onTap: (() -> Unit)?) {
    val look = LocalLook.current
    val touch = Modifier.asOne(18.dp, onTap)
    Row(
        Modifier.padding(start = TALK_SIDE, end = TALK_SIDE, top = 14.dp).fillMaxWidth().cardBack(look).then(touch).padding(horizontal = 14.dp, vertical = 12.dp),
        Arrangement.spacedBy(12.dp), Alignment.CenterVertically,
    ) {
        Box(Modifier.size(38.dp).box(look.colors.chosen, 19.dp), Alignment.Center) { Drawn(Sign.HangUp, 20.dp, look.colors.ink) }
        Column(Modifier.weight(1f)) {
            Text(title, TextLook.option, look.colors.ink)
            Text(under, TextLook.toolDetail, look.colors.soft)
        }
        if (onTap != null) Drawn(Sign.Arrow, 20.dp, look.colors.faint)
    }
}

/** What a message is about when it wasn't written to the chat itself, above it: "You said on the call: «…»". */
@Composable
fun AboutLine(words: Words, sign: Sign) = Row(
    Modifier.semantics(mergeDescendants = true) {}.fillMaxWidth().padding(start = TALK_SIDE + 6.dp, end = TALK_SIDE + 6.dp, top = 16.dp, bottom = 2.dp), Arrangement.spacedBy(9.dp),
) {
    Drawn(sign, 17.dp, colors.faint, Modifier.padding(top = 1.dp))
    Text(words, TextLook.second, colors.soft, Modifier.weight(1f))
}

/** Words of somebody else that a message answers, above its own. */
@Composable
fun QuotedAbove(words: Words) {
    val soft = colors.soft
    Box(
        Modifier.semantics(mergeDescendants = true) {}.padding(bottom = 8.dp).drawBehind {
            val wide = 2.dp.toPx()
            drawRoundRect(soft, Offset(if (layoutDirection == LayoutDirection.Rtl) size.width - wide else 0f, 0f), Size(wide, size.height), CornerRadius(wide / 2))
        }.padding(start = 12.dp),
    ) { Text(words, TextLook.second, soft, lines = if (areLettersLarge) Int.MAX_VALUE else 4) }
}

/** An earlier card of something that stands further down once more: only its words, in one quiet line. */
@Composable
fun EarlierLine(sign: Sign, words: Words, onTap: (() -> Unit)?, oneLine: Boolean = false) = Row(
    Modifier.padding(horizontal = TALK_SIDE).fillMaxWidth().asOne(10.dp, onTap)
        .then(if (oneLine && onTap != null) Modifier.folds(false, onTap) else Modifier)
        .heightIn(min = 48.dp).padding(horizontal = 6.dp),
    Arrangement.spacedBy(8.dp), Alignment.CenterVertically,
) {
    Drawn(sign, 16.dp, colors.faint)
    Text(words, TextLook.toolDetail, colors.soft, Modifier.weight(1f), lines = if (oneLine) 1 else if (areLettersLarge) Int.MAX_VALUE else 2)
}

// ---- Changes ----

/** A file of a set of changes. @property how a letter for what happened to it. */
@Immutable
data class ChangedLine(val how: Words, val path: Words, val added: Words, val removed: Words)

/** A set of changes to a project: its first files, and how much of each is new. The whole card is one touch. */
@Composable
fun ChangesCard(title: Words, added: Words, removed: Words, files: List<ChangedLine>, more: Words?, onTap: (() -> Unit)?) {
    val look = LocalLook.current
    val touch = Modifier.asOne(18.dp, onTap)
    Column(Modifier.padding(start = TALK_SIDE, end = TALK_SIDE, top = 14.dp).fillMaxWidth().cardBack(look).then(touch).padding(horizontal = 14.dp, vertical = 11.dp), Arrangement.spacedBy(5.dp)) {
        WordsAndEnd({ Text(title, TextLook.option, look.colors.ink) }, { PlusMinus(added, removed) }, isAtTop = true)
        for (file in files) Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(file.how, rowCode, look.colors.faint)
            Text(file.path, TextLook.toolDetail, look.colors.soft, Modifier.weight(1f))
            PlusMinus(file.added, file.removed)
        }
        if (more != null) Text(more, TextLook.toolDetail, look.colors.faint)
    }
}

@Composable
private fun PlusMinus(added: Words, removed: Words) = Row(horizontalArrangement = Arrangement.spacedBy(5.dp)) {
    Text(added, TextLook.meta, colors.moss)
    Text(removed, TextLook.meta, colors.brick)
}

// ---- Pictures and files ----

/**
 * A picture or a video in a chat.
 *
 * @property picture null while it isn't there. Its place is there from the beginning.
 * @property ratio how wide it is for its height. 1 as long as nobody knows.
 * @property name what TalkBack says of it.
 * @property words what stands in its place when there will be no picture: its name, or how large it is.
 * @property length how long a video is.
 */
@Immutable
class InGrid(
    val picture: State<ImageBitmap?>?, val ratio: Float, val name: Words, val words: Words?, val isVideo: Boolean, val length: Words?, val isComing: Boolean, val onTap: (() -> Unit)?,
)

/** The longest side of a picture that stands alone, and the side of one among several. */
private val ALONE = 180.dp
private val AMONG = 90.dp

/** The pictures of one message: one in its own form, several as equal squares beside each other that go on in the next line. */
@Composable
fun ChatPictures(all: List<InGrid>, isOwn: Boolean, above: Dp = 12.dp) = Box(
    Modifier.fillMaxWidth().padding(start = TALK_SIDE, end = TALK_SIDE, top = above), if (isOwn) Alignment.CenterEnd else Alignment.CenterStart,
) {
    val one = all.singleOrNull()
    if (one != null) {
        val ratio = one.ratio.coerceIn(0.25f, 4f)
        return@Box InPlace(one, if (ratio >= 1f) Modifier.widthIn(max = ALONE).aspectRatio(ratio) else Modifier.height(ALONE).aspectRatio(ratio, matchHeightConstraintsFirst = true))
    }
    // Up to four stand in one line, however narrow it is.
    val beside = minOf(all.size, 4)
    BoxWithConstraints {
        val side = minOf(AMONG, (maxWidth - 6.dp * (beside - 1)) / beside - 0.5.dp)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp, if (isOwn) Alignment.End else Alignment.Start), verticalArrangement = Arrangement.spacedBy(6.dp), maxItemsInEachRow = beside) {
            for (picture in all) InPlace(picture, Modifier.size(side))
        }
    }
}

@Composable
private fun InPlace(its: InGrid, modifier: Modifier) {
    val look = colors
    val touch = Modifier.asOne(18.dp, its.onTap)
    val says = Modifier.semantics { contentDescription = listOfNotNull(its.name, its.length).joinToString(", ") { it.said } }
    Box(
        modifier.clip(RoundedCornerShape(18.dp)).then(says).then(touch).drawBehind {
            drawRect(look.chosen)
            val image = its.picture?.value ?: return@drawBehind
            // It fills its place, and what is too long is cut off at both sides.
            val scale = maxOf(size.width / image.width, size.height / image.height)
            val part = IntSize((size.width / scale).roundToInt().coerceAtMost(image.width), (size.height / scale).roundToInt().coerceAtMost(image.height))
            drawImage(
                image, IntOffset((image.width - part.width) / 2, (image.height - part.height) / 2), part, dstSize = IntSize(size.width.roundToInt(), size.height.roundToInt()),
                filterQuality = FilterQuality.Medium,
            )
        },
        Alignment.Center,
    ) {
        when {
            its.isVideo -> Box(Modifier.size(38.dp).box(Color.Black.copy(alpha = 0.5f), 19.dp), Alignment.Center) { Drawn(Sign.Film, 20.dp, Color.White) }
            its.isComing -> Wheel(18.dp)
            its.words != null -> Column(Modifier.padding(8.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                Drawn(Sign.Picture, 20.dp, look.soft)
                Text(its.words, TextLook.meta, look.soft, Modifier.padding(top = 4.dp), TextAlign.Center, lines = 2)
            }
        }
        if (its.length != null) Box(Modifier.fillMaxSize().padding(7.dp), Alignment.BottomEnd) {
            Box(Modifier.box(Color.Black.copy(alpha = 0.6f), 8.dp).padding(horizontal = 6.dp, vertical = 2.dp)) { Text(its.length, TextLook.meta, Color.White) }
        }
    }
}

/**
 * A file or a link in a chat.
 *
 * @param sent how much of it has gone out, from 0 to 1, while it's on its way.
 */
@Composable
fun ChatFile(sign: Sign, name: Words, about: Words?, isOwn: Boolean, onTap: (() -> Unit)?, sent: Float? = null, above: Dp = 12.dp) = Box(
    Modifier.fillMaxWidth().padding(start = TALK_SIDE, end = TALK_SIDE, top = above), if (isOwn) Alignment.CenterEnd else Alignment.CenterStart,
) {
    val look = colors
    val touch = Modifier.asOne(14.dp, onTap)
    Row(
        Modifier.box(if (isOwn) look.chosen else look.reply, 14.dp).then(touch).heightIn(min = 48.dp).padding(start = 12.dp, end = 14.dp, top = 6.dp, bottom = 6.dp), Arrangement.spacedBy(9.dp), Alignment.CenterVertically,
    ) {
        Drawn(sign, 19.dp, look.soft)
        Column(Modifier.weight(1f, fill = false)) {
            Text(name, TextLook.label, look.ink)
            if (about != null) Text(about, TextLook.meta, look.soft)
            if (sent != null) Box(Modifier.width(120.dp).padding(top = 4.dp)) { Meter(sent) }
        }
    }
}

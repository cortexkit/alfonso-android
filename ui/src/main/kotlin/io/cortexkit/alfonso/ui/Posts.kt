package io.cortexkit.alfonso.ui

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.tween
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.PointerEventTimeoutCancellationException
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.onPlaced
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook
import kotlinx.coroutines.delay

// The parts of a talk among several: who has said it, the post itself, and the quiet lines between the posts.

/** More than half of any height, so both ends are half circles with letters of every size. */
private val ROUND = 100.dp

/**
 * Who has written a group of posts. It stands above the first one.
 *
 * @property time when that one was written.
 */
@Immutable
data class PostBy(val name: Words, val face: FaceOf, val time: Words?)

/**
 * The place of one post in the talk. Those of others stand at the beginning of the line with room for the face, the person's own at its end.
 *
 * @param by null below the first post of a group, and for the person's own.
 * @param below small things below the post: when it was written, or why it hasn't left yet.
 * @param post a [PostCard].
 */
@Composable
fun PostPlace(by: PostBy?, isOwn: Boolean, isFirst: Boolean, below: (@Composable ColumnScope.() -> Unit)? = null, post: @Composable () -> Unit) {
    val above = if (isFirst) 12.dp else 0.dp
    if (isOwn) {
        BoxWithConstraints(Modifier.padding(start = 14.dp, end = 14.dp, top = above, bottom = 6.dp).fillMaxWidth(), Alignment.CenterEnd) {
            Column(Modifier.widthIn(max = maxWidth * 0.86f), horizontalAlignment = Alignment.End) {
                post()
                below?.invoke(this)
            }
        }
        return
    }
    Row(Modifier.padding(start = 14.dp, end = 14.dp, top = above, bottom = 6.dp).fillMaxWidth(), Arrangement.spacedBy(9.dp)) {
        if (by == null) Spacer(Modifier.width(32.dp)) else Face(by.face, FaceSize.Small)
        Column(Modifier.weight(1f)) {
            if (by != null) {
                FlowRow(Modifier.semantics(mergeDescendants = true) {}.padding(start = 2.dp, top = 1.dp, bottom = 4.dp), Arrangement.spacedBy(6.dp), itemVerticalAlignment = Alignment.CenterVertically) {
                    Text(by.name, TextLook.label, inkOf(by.face.color))
                    if (by.time != null) Text(by.time, TextLook.toolDetail, colors.faint)
                }
            }
            post()
            below?.invoke(this)
        }
    }
}

/**
 * One message between two others. The person who reads is neither of them, so each of the two has a side and their own color.
 *
 * @param isAtEnd it stands at the end of the line.
 * @param color of whoever has written it, as in [FaceOf.color].
 * @param isFirst of several by the same one below each other.
 * @param over a word above it, such as that it's urgent.
 * @param below small words below it, such as the time.
 * @param isMarked the page has opened because of this one. A line around it says so for a moment.
 */
@Composable
fun SidePost(
    isAtEnd: Boolean, color: Int?, isFirst: Boolean, over: (@Composable () -> Unit)? = null, below: (@Composable () -> Unit)? = null, isMarked: Boolean = false,
    post: @Composable () -> Unit,
) {
    val look = colors
    val mark = remember { Animatable(if (isMarked) 1f else 0f) }
    if (isMarked) LaunchedEffect(mark) {
        delay(MARKED_FOR)
        mark.animateTo(0f, tween(600))
    }
    val line = Modifier.drawWithContent {
        drawContent()
        val width = 1.5.dp.toPx()
        if (mark.value > 0f) drawRoundRect(look.amber, Offset(width / 2, width / 2), Size(size.width - width, size.height - width), CornerRadius(17.dp.toPx() - width / 2), Stroke(width), mark.value)
    }
    val ground = if (color == null) look.card else Color(color).copy(alpha = 0.15f).compositeOver(look.card)
    BoxWithConstraints(Modifier.padding(start = 14.dp, end = 14.dp, top = if (isFirst) 12.dp else 0.dp, bottom = 6.dp).fillMaxWidth(), if (isAtEnd) Alignment.CenterEnd else Alignment.CenterStart) {
        Column(Modifier.widthIn(max = maxWidth * 0.84f), horizontalAlignment = if (isAtEnd) Alignment.End else Alignment.Start) {
            if (over != null) Box(Modifier.padding(start = 4.dp, end = 4.dp, bottom = 4.dp)) { over() }
            Box(line.box(ground, 17.dp, look.hairline).padding(horizontal = 13.dp, vertical = 10.dp)) { post() }
            if (below != null) Box(Modifier.padding(start = 4.dp, end = 4.dp, top = 4.dp)) { below() }
        }
    }
}

/** In milliseconds: long enough to find the marked message after the page has come in. */
private const val MARKED_FOR = 1_500L

/**
 * What a long press on a card means for the parts inside of it. A part that has a meaning of its own for it, such as a link among words, says
 * [takes], and then the card does nothing. For TalkBack, which stops at the parts and not at the card, each of them offers [actions] with its own.
 */
@Stable
class Hold internal constructor() {
    internal var isTaken = false
    var actions: List<CustomAccessibilityAction> by mutableStateOf(emptyList())
        internal set

    fun takes() {
        isTaken = true
    }
}

/** Null where a long press means nothing. */
val LocalHold = staticCompositionLocalOf<Hold?> { null }

/**
 * A post: as wide as its longest line.
 *
 * @param held what can be done with it. It's a menu at the finger after a long press.
 * @param over what stands above the words and is as wide as the post: [Answered], [OwnWords].
 * @param words what somebody has written, and what belongs to it.
 */
@Composable
fun PostCard(isOwn: Boolean, held: List<MenuItem>, over: (@Composable () -> Unit)? = null, words: @Composable () -> Unit) {
    val look = colors
    val hold = remember { Hold() }
    hold.actions = remember(held) { held.filter { it.press == Press.Yes }.map { item -> CustomAccessibilityAction(item.words.said) { item.onPress(); true } } }
    val place = rememberMenuPlace()
    var isOpen by remember { mutableStateOf(false) }
    CompositionLocalProvider(LocalHold provides hold) {
        Layout(
            {
                Column { over?.invoke() }
                Column { words() }
            },
            Modifier.box(if (isOwn) look.chosen else look.card, 17.dp, if (isOwn) Color.Unspecified else look.hairline).then(if (held.isEmpty()) Modifier else Modifier.heldAt(hold, place) { isOpen = true })
                .padding(horizontal = 13.dp, vertical = 10.dp),
        ) { (above, below), constraints ->
            val loose = constraints.copy(minWidth = 0, minHeight = 0)
            val second = below.measure(loose)
            val width = maxOf(second.width, minOf(above.maxIntrinsicWidth(Constraints.Infinity), constraints.maxWidth))
            val first = above.measure(loose.copy(minWidth = width, maxWidth = width))
            layout(width, first.height + second.height) {
                first.placeRelative(0, 0)
                second.placeRelative(0, first.height)
            }
        }
    }
    if (isOpen && held.isNotEmpty()) Menu(held, place, { isOpen = false })
}

@Composable
internal fun Modifier.heldAt(hold: Hold, place: MenuPlace, onHeld: () -> Unit): Modifier {
    val ticks = LocalHapticFeedback.current
    val its = remember { arrayOfNulls<LayoutCoordinates>(1) }
    return onPlaced { its[0] = it }.pointerInput(hold, ticks) {
        awaitEachGesture {
            val down = awaitFirstDown(requireUnconsumed = false)
            hold.isTaken = false
            try {
                // A little longer than the parts inside wait, so that they have said by then whether it's theirs.
                withTimeout(viewConfiguration.longPressTimeoutMillis + 20) { waitForUpOrCancellation() }
            } catch (_: PointerEventTimeoutCancellationException) {
                val at = its[0]?.takeIf { it.isAttached }
                if (hold.isTaken || at == null) return@awaitEachGesture
                ticks.performHapticFeedback(HapticFeedbackType.LongPress)
                place.lies(Rect(at.localToRoot(down.position), 1f))
                onHeld()
                // The finger that has opened the menu is still down. Lifting it does nothing more, also not on something inside that a tap opens.
                do {
                    val event = awaitPointerEvent(PointerEventPass.Initial)
                    event.changes.forEach { it.consume() }
                } while (event.changes.any { it.pressed })
            }
        }
    }
}

/**
 * What a post answers, with a line in the color of whoever has written that. A tap leads there.
 *
 * @param name null when nothing is known of that post. Then [words] say so.
 * @param onTap null when it leads nowhere.
 */
@Composable
fun Answered(name: Words?, face: FaceOf?, words: Words, onTap: (() -> Unit)?) {
    val color = inkOf(face?.color)
    val line = Modifier.drawBehind {
        val width = 3.dp.toPx()
        val from = if (layoutDirection == LayoutDirection.Rtl) size.width - width else 0f
        drawRoundRect(color, Offset(from, 0f), Size(width, size.height), CornerRadius(2.dp.toPx()), alpha = 0.7f)
    }
    // Large letters get all the lines that they need. The core gives no more than the beginning of a post.
    val lines = if (LocalDensity.current.fontScale > 1.3f) Int.MAX_VALUE else 2
    Box(Modifier.padding(bottom = 8.dp)) {
        Column(
            (if (onTap == null) Modifier.semantics(mergeDescendants = true) {} else Modifier.pressed(Press.Yes, 6.dp, onPress = onTap)).then(line)
                .heightIn(min = if (onTap == null) 0.dp else 48.dp).padding(start = 11.dp),
            Arrangement.Center,
        ) {
            if (name != null) Row(horizontalArrangement = Arrangement.spacedBy(5.dp), verticalAlignment = Alignment.CenterVertically) {
                if (face != null) Face(face, FaceSize.Line)
                Text(name, TextLook.label, color)
            }
            Text(words, TextLook.toolDetail, colors.soft, lines = if (name == null) Int.MAX_VALUE else lines)
        }
    }
}

/**
 * The person's own words in a post of somebody else: their answer to a question, or what they have written. Its line has a color of its own, because
 * nobody but the computer can put such a box there.
 *
 * @param by where they have said it: "You answered on the phone".
 * @param onTap to the question. Null when there's none.
 */
@Composable
fun OwnWords(by: Words, onTap: (() -> Unit)?, content: @Composable ColumnScope.() -> Unit) {
    val look = colors
    val hold = LocalHold.current
    val actions = Modifier.semantics(mergeDescendants = true) { hold?.actions?.takeIf { it.isNotEmpty() }?.let { customActions = it } }
    Column(
        Modifier.padding(top = 2.dp, bottom = 8.dp).fillMaxWidth().then(if (onTap == null) actions else actions.pressed(Press.Yes, 10.dp, onPress = onTap))
            .box(look.chosen, 10.dp, look.hairline).drawBehind {
                val width = 2.dp.toPx()
                val from = if (layoutDirection == LayoutDirection.Rtl) size.width - width else 0f
                // Between the round corners, so that nothing has to be cut off.
                val edge = 5.dp.toPx()
                drawRoundRect(look.link, Offset(from, edge), Size(width, size.height - 2 * edge), CornerRadius(width / 2))
            }.heightIn(min = if (onTap == null) 0.dp else 48.dp).padding(horizontal = 12.dp, vertical = 9.dp),
        Arrangement.spacedBy(3.dp),
    ) {
        Text(by, TextLook.meta, look.soft)
        content()
    }
}

/** Who agrees to a post. @param isUnderWay the person has just said so, and the room doesn't have it yet. */
@Composable
fun Agreed(words: Words, isUnderWay: Boolean = false) {
    val look = colors
    Row(
        Modifier.semantics(mergeDescendants = true) {}.padding(top = 8.dp).box(Color.Transparent, ROUND, look.hairline).alpha(if (isUnderWay) 0.6f else 1f).padding(horizontal = 10.dp, vertical = 4.dp),
        Arrangement.spacedBy(7.dp), Alignment.CenterVertically,
    ) {
        if (isUnderWay) Wheel(14.dp) else Drawn(Sign.Agree, 17.dp, look.soft)
        Text(words, TextLook.toolDetail, look.soft, Modifier.weight(1f, fill = false))
    }
}

/** A new day begins. */
@Composable
fun DayLine(words: Words) = Box(Modifier.fillMaxWidth().padding(start = 14.dp, end = 14.dp, top = 12.dp, bottom = 2.dp), Alignment.Center) {
    Box(Modifier.semantics { heading() }.box(colors.chosen, ROUND).padding(horizontal = 11.dp, vertical = 5.dp)) { Text(words, TextLook.meta, colors.soft) }
}

/** What has happened between the posts: "Tally joined". @param more somebody's own words about it. */
@Composable
fun QuietLine(words: Words, more: Words? = null) = Column(
    Modifier.semantics(mergeDescendants = true) {}.fillMaxWidth().padding(start = 24.dp, end = 24.dp, top = 12.dp, bottom = 4.dp), horizontalAlignment = Alignment.CenterHorizontally,
) {
    Text(words, TextLook.toolDetail, colors.faint, align = TextAlign.Center)
    if (more != null) Text(more, TextLook.toolDetail, colors.soft, align = TextAlign.Center)
}

/** Everything below it is new to the person. */
@Composable
fun NewLine(words: Words) {
    val amber = colors.amber
    Row(Modifier.semantics(mergeDescendants = true) { heading() }.fillMaxWidth().padding(start = 18.dp, end = 18.dp, top = 10.dp, bottom = 2.dp), Arrangement.spacedBy(10.dp), Alignment.CenterVertically) {
        val line = Modifier.weight(1f).height(1.dp).drawBehind { drawRect(amber, alpha = 0.4f) }
        Spacer(line)
        Text(words, TextLook.badgeWords, amber)
        Spacer(line)
    }
}

/** There are rows here that aren't on the phone. @param isComing they are being read. */
@Composable
fun MissingRows(words: Words, isComing: Boolean, onTap: () -> Unit) = Box(Modifier.fillMaxWidth().padding(horizontal = 14.dp), Alignment.Center) {
    // Both are as high, so nothing moves when one becomes the other.
    if (isComing) Row(Modifier.semantics(mergeDescendants = true) {}.heightIn(min = 48.dp), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
        Wheel()
        Text(words, TextLook.toolDetail, colors.soft)
    } else TextLink(words, onTap)
}

/**
 * The sign of a room, in a color of its own.
 *
 * @property hue from 0 to 1.
 * @property isOver the room has ended. Then the color goes.
 */
@Immutable
data class RoomMark(val hue: Float, val isOver: Boolean = false)

/** The iPhone's colors for something that has no creature, so that a room looks the same on both phones. */
internal fun RoomMark.ink(isDark: Boolean) = if (isDark) color(hue, 0.425f, 0.82f) else color(hue, 0.50f, 0.60f)
internal fun RoomMark.ground(isDark: Boolean) = if (isDark) color(hue, 0.38f, 0.15f) else color(hue, 0.13f, 0.985f)

private fun color(hue: Float, saturation: Float, value: Float) = Color(android.graphics.Color.HSVToColor(floatArrayOf(hue * 360, saturation, value)))

/**
 * A room in a list.
 *
 * @param second what kind of room it is, and how it stands.
 * @param note one more line about something that isn't as it should be.
 * @param named how many posts name the person, and [count] how many are unread.
 * @param says the two numbers in words, for whoever hears them.
 */
@Composable
fun RoomCard(
    mark: RoomMark, title: Words, second: Words, note: Words?, named: Words?, count: Words?, says: Words?, onTap: (() -> Unit)?, isUnderWay: Boolean = false,
    noteTone: Tone = Tone.Brick,
) {
    val look = LocalLook.current
    val touch = if (onTap == null) Modifier.semantics(mergeDescendants = true) {} else Modifier.pressed(Press.Yes, 18.dp, onPress = onTap)
    Row(
        Modifier.padding(start = 16.dp, end = 16.dp, bottom = 9.dp).fillMaxWidth().cardBack(look).then(touch).padding(horizontal = 14.dp, vertical = 13.dp),
        Arrangement.spacedBy(13.dp), Alignment.CenterVertically,
    ) {
        val grey = look.colors.soft
        Box(Modifier.size(42.dp).box(if (mark.isOver) look.colors.chosen else mark.ground(look.isDark), 21.dp), Alignment.Center) {
            if (isUnderWay) Wheel(18.dp) else Drawn(Sign.Room, 21.dp, if (mark.isOver) grey else mark.ink(look.isDark))
        }
        val words = @Composable {
            Column {
                Text(title, TextLook.roomName, if (mark.isOver) grey else look.colors.ink)
                Text(second, TextLook.toolDetail, grey)
                if (note != null) Text(note, TextLook.toolDetail, noteTone.color(look.colors))
            }
        }
        Box(Modifier.weight(1f)) {
            if (named == null && count == null) words()
            else WordsAndEnd(words, {
                Row(if (says == null) Modifier else Modifier.clearAndSetSemantics { contentDescription = says.said }, Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
                    if (named != null) Pill(named, look.colors.amber, look.colors.onBadge)
                    if (count != null) Pill(count, look.colors.chosen, grey)
                }
            })
        }
    }
}

@Composable
private fun Pill(words: Words, ground: Color, ink: Color) = Box(Modifier.box(ground, ROUND).padding(horizontal = 9.dp, vertical = 5.dp)) { Text(words, TextLook.badgeWords, ink) }

/** A Fonso's color for its name. Somebody whose color nobody knows gets the one of small words. */
@Composable
private fun inkOf(color: Int?): Color {
    val look = colors
    return remember(look, color) { if (color == null) look.soft else look.forWords(Color(color)) }
}

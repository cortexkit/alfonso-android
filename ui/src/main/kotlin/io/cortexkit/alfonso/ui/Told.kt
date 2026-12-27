package io.cortexkit.alfonso.ui

import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.words.Sentence

/** How some of the words in a [Told] look. */
enum class PartLook { Strong, Slanted, Struck, Code, Link }

/**
 * Some of the words in a [Told].
 *
 * @property from the first letter of them, and [until] the one behind the last.
 * @property opens for a link: what TalkBack offers there, "Open “the tide table”".
 */
@Immutable
data class ToldPart(val from: Int, val until: Int, val look: PartLook, val opens: Sentence? = null)

/**
 * One line or a few that a Fonso has written, with links in them. `StyledText.told()` in `ui/things` makes one of the core's type. A text of several
 * paragraphs belongs into `WrittenWords`.
 *
 * A link can stand inside of something that is pressed itself, such as the head of a folded card: a finger on the link opens the link, and everywhere else
 * it presses the card. For TalkBack the links are further things that can be done with the whole.
 */
@Immutable
data class Told(val words: Words, val parts: List<ToldPart> = emptyList()) {
    internal val links get() = parts.filter { it.look == PartLook.Link }
}

/** Offers the links of these to TalkBack. It belongs on whatever TalkBack stops at. */
@Composable
internal fun Modifier.offers(vararg all: Pair<Told, (Int) -> Unit>): Modifier {
    if (all.all { (told, _) -> told.links.isEmpty() }) return this
    val texts = LocalLook.current.texts
    return semantics(mergeDescendants = true) {
        customActions = all.flatMap { (told, onLink) ->
            told.links.mapIndexedNotNull { at, link ->
                val opens = link.opens ?: return@mapIndexedNotNull null
                CustomAccessibilityAction(texts.write(opens)) {
                    onLink(at)
                    true
                }
            }
        }
    }
}

/** @param onLink the place of the link among the links of these words. */
@Composable
internal fun Text(told: Told, onLink: (Int) -> Unit, style: TextStyle, modifier: Modifier = Modifier, lines: Int = Int.MAX_VALUE, onLaid: (TextLayoutResult) -> Unit = {}) {
    val overflow = if (lines == Int.MAX_VALUE) TextOverflow.Clip else TextOverflow.Ellipsis
    if (told.parts.isEmpty()) return BasicText(told.words.shown, modifier.across(told.words), style.merge(textDirection = told.words.direction), onLaid, overflow, maxLines = lines)
    val link = colors.link
    val text = remember(told, link) { told.drawn(link) }
    val links = remember(told) { told.links }
    val laid = remember { arrayOfNulls<TextLayoutResult>(1) }
    val opens by rememberUpdatedState(onLink)
    val touch = if (links.isEmpty()) Modifier else Modifier.pointerInput(links) {
        val room = 8.dp.toPx()
        awaitEachGesture {
            val down = awaitFirstDown()
            val at = laid[0]?.linkAt(links, down.position, room) ?: return@awaitEachGesture
            // Whatever is around the words doesn't hear of this finger.
            down.consume()
            val up = waitForUpOrCancellation() ?: return@awaitEachGesture
            up.consume()
            opens(at)
        }
    }
    BasicText(
        // As wide as its room: a text in several colors is a little wider than it says beforehand, and its last letter would lose an edge.
        text, modifier.fillMaxWidth().then(touch), style.merge(textDirection = told.words.direction), maxLines = lines, overflow = overflow,
        onTextLayout = {
            laid[0] = it
            onLaid(it)
        },
    )
}

private fun Told.drawn(link: Color): AnnotatedString = buildAnnotatedString {
    append(words.shown)
    for (part in parts) {
        val look = when (part.look) {
            PartLook.Strong -> SpanStyle(fontWeight = strong)
            PartLook.Slanted -> SpanStyle(fontStyle = FontStyle.Italic)
            PartLook.Struck -> SpanStyle(textDecoration = TextDecoration.LineThrough)
            PartLook.Code -> SpanStyle(fontFamily = FontFamily.Monospace)
            PartLook.Link -> SpanStyle(color = link)
        }
        addStyle(look, part.from, part.until)
    }
}

/** A line is lower than a finger, so a link is also found a little beside its letters. One that is right below the finger comes first. */
private fun TextLayoutResult.linkAt(links: List<ToldPart>, finger: Offset, room: Float): Int? {
    fun at(room: Float) = links.indexOfFirst { link -> placesOf(link).any { it.inflate(room).contains(finger) } }.takeIf { it >= 0 }
    return at(0f) ?: at(room)
}

/** Where the letters of a link stand, one place for each of its lines that is seen. */
private fun TextLayoutResult.placesOf(link: ToldPart): List<Rect> {
    val lines = getLineForOffset(link.from)..getLineForOffset(maxOf(link.from, link.until - 1))
    return lines.filter { it < lineCount }.mapNotNull { line ->
        val from = maxOf(link.from, getLineStart(line))
        val until = minOf(link.until, getLineEnd(line, visibleEnd = true))
        if (from >= until) return@mapNotNull null
        // The boxes of the first and the last letter, so that words from right to left have the same.
        val first = getBoundingBox(from)
        val last = getBoundingBox(until - 1)
        Rect(minOf(first.left, last.left), getLineTop(line), maxOf(first.right, last.right), getLineBottom(line))
    }
}

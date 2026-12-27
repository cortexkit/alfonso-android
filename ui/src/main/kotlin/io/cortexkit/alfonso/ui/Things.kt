package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

/**
 * Words in which a search has found something.
 *
 * @property places where it stands, in the units of a [String]. [Mark] looks for words by itself and takes the first ones, and here the core says
 *   exactly which they are.
 */
@Immutable
data class Found(val words: Words, val places: List<IntRange> = emptyList())

/** Several of them one behind the other, exactly as they are, such as the texts and times of a name. */
fun together(parts: List<Found>): Found {
    if (parts.size == 1) return parts.single()
    var length = 0
    val places = ArrayList<IntRange>()
    for (part in parts) {
        part.places.mapTo(places) { it.first + length..it.last + length }
        length += part.words.shown.length
    }
    return Found(Words(parts.joinToString("") { it.words.shown }, parts.joinToString("") { it.words.said }, isOwn = parts.all { it.words.isOwn }), places)
}

/** One small line at the end of a [ThingCard]: that a new version waits, or who may do something with it. */
@Immutable
data class CardLine(val words: Words, val tone: Tone = Tone.Soft)

/**
 * A card about one thing among others of its sort that can do something: a flow, a template, a package. The whole card is one touch and one
 * sentence.
 *
 * @param start a face stands beside all of the words, and everything else beside the title alone.
 * @param end small words at the end of the title: "12 made".
 * @param leads there's a page behind it, and an arrow says so.
 * @param marks words in small boxes, and [beside] stands behind the first of them: "Template 12".
 * @param standing how it stands, with its dot. What has failed is written in that color, too.
 */
@Composable
fun ThingCard(
    title: Found, onTap: (() -> Unit)?, start: Start? = null, end: Words? = null, leads: Boolean = false, words: Found? = null,
    marks: List<CardMark> = emptyList(), beside: Words? = null, standing: Standing? = null, lines: List<CardLine> = emptyList(),
) {
    val look = LocalLook.current
    val touch = if (onTap == null) Modifier.semantics(mergeDescendants = true) {} else Modifier.pressed(Press.Yes, 18.dp, onPress = onTap)
    val hasFace = start is Start.AFace
    Row(
        Modifier.padding(start = 16.dp, end = 16.dp, bottom = 10.dp).fillMaxWidth().cardBack(look).then(touch).padding(horizontal = 14.dp, vertical = 13.dp),
    ) {
        if (hasFace) {
            Started(start)
            Spacer(Modifier.width(11.dp))
        }
        Column(Modifier.weight(1f)) {
            val name = @Composable {
                Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(9.dp)) {
                    if (!hasFace && start != null) Started(start)
                    Marked(title, TextLook.cardTitle, look.colors.ink, 3, Modifier.weight(1f))
                    if (leads) Drawn(Sign.Arrow, 16.dp, look.colors.faint, Modifier.padding(top = 3.dp))
                }
            }
            if (end == null) name() else WordsAndEnd(name, { Text(end, TextLook.meta, look.colors.soft, Modifier.padding(top = 2.dp)) }, isAtTop = true)
            if (words != null) Marked(words, TextLook.second, look.colors.soft, 6, Modifier.padding(top = if (hasFace) 2.dp else 5.dp))
            if (marks.isNotEmpty() || beside != null) {
                FlowRow(Modifier.padding(top = 8.dp), Arrangement.spacedBy(8.dp), Arrangement.spacedBy(5.dp), Alignment.CenterVertically) {
                    marks.forEachIndexed { at, mark ->
                        Badge(mark.words, mark.tone)
                        if (at == 0 && beside != null) Text(beside, TextLook.meta, look.colors.soft)
                    }
                    if (marks.isEmpty() && beside != null) Text(beside, TextLook.meta, look.colors.soft)
                }
            }
            if (standing != null) Stood(standing, Modifier.padding(top = 6.dp))
            for (line in lines) Text(line.words, TextLook.toolDetail, line.tone.color(look.colors), Modifier.padding(top = if (hasFace) 4.dp else 6.dp))
        }
    }
}

/** How something stands, in the small letters of a card. The dot stays at the first line when the words need more of them. */
@Composable
fun StandingLine(standing: Standing) = Stood(standing, Modifier.semantics(mergeDescendants = true) {})

@Composable
private fun Stood(standing: Standing, modifier: Modifier) = Row(modifier, Arrangement.spacedBy(8.dp)) {
    val isWrong = standing.stands == Stands.Wrong
    AtFirstLine { Dot(standing.stands) }
    Text(standing.words, TextLook.meta, if (isWrong) colors.brick else colors.soft)
}

/** A place as high as the first line of small letters, however large those are. */
@Composable
private fun AtFirstLine(content: @Composable () -> Unit) = Box(contentAlignment = Alignment.Center) {
    BasicText(" ", Modifier.clearAndSetSemantics {}, LocalLook.current.style(TextLook.meta))
    content()
}

@Composable
private fun Marked(found: Found, look: TextLook, color: Color, lines: Int, modifier: Modifier) {
    if (found.places.isEmpty()) return Text(found.words, look, color, modifier, lines = lines)
    val ink = colors.ink
    val text = remember(found, ink, look) {
        buildAnnotatedString {
            val words = found.words.shown
            append(words)
            // A title is strong already, so what was found in it is the strongest there is.
            val stronger = SpanStyle(color = ink, fontWeight = if (look.weight >= 600) FontWeight.Black else FontWeight.Bold)
            for (place in found.places) {
                val from = place.first.coerceIn(0, words.length)
                addStyle(stronger, from, (place.last + 1).coerceIn(from, words.length))
            }
        }
    }
    BasicText(text, modifier, LocalLook.current.style(look).merge(color = color, textDirection = found.words.direction), maxLines = lines, overflow = TextOverflow.Ellipsis)
}

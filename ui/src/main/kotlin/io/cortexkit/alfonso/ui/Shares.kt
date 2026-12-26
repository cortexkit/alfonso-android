package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

// What something is made of, in numbers: a total, a bar in several colors, the names of the colors, and a few figures beside each other.

/**
 * One color of a [SharesBar].
 *
 * @property share how much of the whole bar it is, from 0 to 1.
 * @property strength how strong the color is, from 0 to 1, so that related parts can have one color in several strengths.
 */
@Immutable
data class Share(val share: Float, val tone: Tone, val strength: Float = 1f)

/** A large number with the words that belong to it: "124k of 200k usable tokens", and at the end how much that is. */
@Composable
fun Total(number: Words, words: Words, part: Words? = null) = Total(number, words, part, Modifier.semantics(mergeDescendants = true) {})

@Composable
internal fun Total(number: Words, words: Words, part: Words?, modifier: Modifier) = WordsAndEnd(
    // The number is larger than the words, so they stand on one line of writing and not in one middle.
    words = {
        Row(modifier, Arrangement.spacedBy(6.dp)) {
            Text(number, TextLook.sheetTitle, colors.ink, Modifier.alignByBaseline())
            Text(words, TextLook.toolDetail, colors.soft, Modifier.weight(1f, fill = false).alignByBaseline())
        }
    },
    end = { if (part != null) Text(part, TextLook.state, colors.soft) },
)

/**
 * A bar in several colors. What is missing to the whole stays empty. TalkBack passes over it, because the [ShareLine]s or the words beside it say
 * the same.
 */
@Composable
fun SharesBar(parts: List<Share>) {
    val look = colors
    Spacer(
        Modifier.padding(top = 8.dp, bottom = 11.dp).fillMaxWidth().height(9.dp).drawWithCache {
            val whole = Path().apply { addRoundRect(RoundRect(0f, 0f, size.width, size.height, CornerRadius(size.height / 2))) }
            val gap = 1.5.dp.toPx()
            onDrawBehind {
                clipPath(whole) {
                    drawRect(look.ink, alpha = 0.06f)
                    var from = 0f
                    for (part in parts) {
                        val width = size.width * part.share.coerceIn(0f, 1f)
                        val seen = (width - gap).coerceAtLeast(minOf(width, 1.dp.toPx()))
                        val x = if (layoutDirection == LayoutDirection.Rtl) size.width - from - seen else from
                        if (width > 0f) drawRect(part.tone.color(look), Offset(x, 0f), Size(seen, size.height), alpha = part.strength)
                        from += width
                    }
                }
            }
        },
    )
}

/** What a color of the bar stands for, and how much that is. */
@Composable
fun ShareLine(of: Share, name: Words, value: Words) = Row(
    Modifier.semantics(mergeDescendants = true) {}.fillMaxWidth().heightIn(min = 25.dp), Arrangement.spacedBy(9.dp), Alignment.CenterVertically,
) {
    val look = colors
    Spacer(Modifier.size(9.dp).drawBehind { drawRoundRect(of.tone.color(look), cornerRadius = CornerRadius(3.dp.toPx()), alpha = of.strength) })
    Box(Modifier.weight(1f)) { WordsAndEnd({ Text(name, TextLook.second, look.ink) }, { Text(value, TextLook.value, look.soft) }) }
}

/** One of a few numbers beside each other. @property name what it counts. */
@Immutable
data class Figure(val value: Words, val name: Words, val tone: Tone = Tone.Ink)

/** Up to three numbers that are looked at together, in a card of their own. With large letters each gets a line. */
@Composable
fun Figures(figures: List<Figure>) = Card {
    val look = colors
    EqualOrBelow {
        for (figure in figures) Column(Modifier.semantics(mergeDescendants = true) {}.padding(horizontal = 4.dp, vertical = 2.dp), horizontalAlignment = Alignment.CenterHorizontally) {
            Text(figure.value, TextLook.sheetTitle, figure.tone.color(look), align = TextAlign.Center)
            Text(figure.name, TextLook.meta, look.soft, align = TextAlign.Center)
        }
    }
}

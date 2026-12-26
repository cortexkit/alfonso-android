package io.cortexkit.alfonso.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.TextMeasurer
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.yield

/**
 * The paragraphs of a text for [PageScope.textCard], with the very long ones cut into pieces: one of 20,000 letters, such as a command for a
 * database, would freeze the page of a slow phone while its lines are measured, if that happened in one go. Each piece ends where a line ends
 * anyway, so nobody sees the cut.
 *
 * @param state the page on which it will stand.
 * @return null until the pieces are there. Without a long paragraph that's never the case.
 */
@Composable
fun rememberPieces(text: List<Revealed>, state: PageState, letters: Letters = Letters.Code): List<Revealed>? {
    val isLong = remember(text) { text.any { it.length > MOST } }
    if (!isLong) return text
    val style = LocalLook.current.style(letters.look)
    val density = LocalDensity.current
    val measurer = rememberTextMeasurer(cacheSize = 0)
    var pieces by remember(text, state.width, style, density) { mutableStateOf<List<Revealed>?>(null) }
    val width = state.width - with(density) { 32.dp.roundToPx() * 2 }
    LaunchedEffect(text, width, style, density) {
        if (width > 0) pieces = text.flatMap { if (it.length <= MOST) listOf(it) else measurer.cut(it, style, width) }
    }
    return pieces
}

private suspend fun TextMeasurer.cut(whole: Revealed, style: TextStyle, width: Int): List<Revealed> = buildList {
    // As it's drawn, or a line would end at another letter.
    var rest = Revealed(whole.parts.map { it.copy(text = it.text.replace("\t", "    ")) })
    while (rest.length > MOST) {
        val some = rest.part(0, MOST)
        val set = measure(some.text(style.color), style, constraints = Constraints(maxWidth = width))
        // The last line may go on, so it belongs to the next piece.
        val end = if (set.lineCount > 1) set.getLineStart(set.lineCount - 1) else MOST
        add(rest.part(0, end))
        rest = rest.part(end, rest.length)
        // A frame can be drawn between two of them.
        yield()
    }
    add(rest)
}

private val Revealed.length get() = parts.sumOf { it.text.length }

private fun Revealed.part(from: Int, to: Int): Revealed {
    var at = 0
    return Revealed(
        parts.mapNotNull { part ->
            val start = at
            at += part.text.length
            val inside = part.text.substring((from - start).coerceIn(0, part.text.length), (to - start).coerceIn(0, part.text.length))
            if (inside.isEmpty()) null else Revealed.Part(inside, part.isCode)
        },
    )
}

/** So many letters are set in one go. That's about forty lines. */
private const val MOST = 1_500

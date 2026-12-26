package io.cortexkit.alfonso.ui.things

import androidx.compose.runtime.Immutable
import io.cortexkit.alfonso.bridge.words.Style
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.ui.PartLook
import io.cortexkit.alfonso.ui.Told
import io.cortexkit.alfonso.ui.ToldPart
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.words.ReadingWords

/**
 * Words of the core as the parts take them.
 *
 * @property targets where the links lead, in the order in which `Told` has them. The parts say only which one was meant.
 */
@Immutable
data class ToldWords(val told: Told, val targets: List<Target>)

/** One line or a few with links, such as a step on the board. */
fun StyledText.shown(): ToldWords {
    val text = StringBuilder(text.length)
    // Where each letter has gone, because a sign that stands for something without words is left out.
    val now = IntArray(this.text.length + 1)
    for ((at, letter) in this.text.withIndex()) {
        now[at] = text.length
        if (letter == OBJECT) styles.firstOrNull { it.letters.from.toInt() == at && it.style is Style.Badge }?.let { text.append((it.style as Style.Badge).words) }
        else text.append(letter)
    }
    now[this.text.length] = text.length
    val targets = ArrayList<Target>()
    val parts = styles.mapNotNull { styled ->
        val from = now[styled.letters.from.toInt().coerceIn(now.indices)]
        val until = now[styled.letters.until.toInt().coerceIn(now.indices)]
        if (from >= until) return@mapNotNull null
        when (val style = styled.style) {
            Style.Strong -> ToldPart(from, until, PartLook.Strong)
            Style.Emphasis -> ToldPart(from, until, PartLook.Slanted)
            Style.Strikethrough -> ToldPart(from, until, PartLook.Struck)
            Style.Code -> ToldPart(from, until, PartLook.Code)
            is Style.Link -> {
                targets += style.target
                ToldPart(from, until, PartLook.Link, ReadingWords.open(text.substring(from, until)))
            }
            // They need no look of their own in one line of a list.
            is Style.Mention, is Style.Badge, is Style.Toned, Style.ToolOutput, Style.Source, is Style.Ink -> null
        }
    }
    return ToldWords(Told(own(text.toString()), parts), targets)
}

/** Stands in the words for something that has none. */
private const val OBJECT = '\uFFFC'

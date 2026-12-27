package io.cortexkit.alfonso.ui

import android.text.TextDirectionHeuristics
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextDirection

// A page goes in the direction of the app's own language, whatever the phone is set to. Only words that somebody else has written go by themselves:
// each paragraph begins at the side of its first letter.

/** Whether a text begins with a letter that is written from the right to the left. One without any letter doesn't. */
internal fun isFromRight(text: CharSequence): Boolean = TextDirectionHeuristics.FIRSTSTRONG_LTR.isRtl(text, 0, text.length)

/** The app's own sentences go as the page does. */
internal val Words.direction: TextDirection get() = if (isOwn) TextDirection.Content else TextDirection.Unspecified

/** For words that somebody has written, or is just writing. */
internal fun TextStyle.byFirstLetter(): TextStyle = merge(textDirection = TextDirection.Content)

/** For a paragraph: one from the right begins at the right edge, also when it's shorter than a line. */
internal fun Modifier.across(words: Words) = across(words.isOwn && isFromRight(words.shown))
internal fun Modifier.across(isFromRight: Boolean) = if (isFromRight) fillMaxWidth() else this

/**
 * What is typed into a field. As soon as one of its paragraphs is from the right, it has the whole width of the field, for the same reason.
 *
 * @param letters what the field draws.
 */
@Composable
internal fun TypedLetters(state: TextFieldState, modifier: Modifier = Modifier, letters: @Composable () -> Unit) {
    val isFromRight by remember(state) { derivedStateOf { state.text.splitToSequence('\n').any(::isFromRight) } }
    Box(modifier.across(isFromRight), propagateMinConstraints = true) { letters() }
}

/** Small words that stand behind a title in one text. A title from the right would turn "5 min ago" into "ago 5 min". */
internal fun Words.behind(title: Words): String = if (title.isOwn && isFromRight(title.shown)) isolated(shown) else shown

/** Keeps the text together in a line that goes the other way. The two signs can't be seen. */
internal fun isolated(text: String) = "$ISOLATE$text$ISOLATE_ENDS"

internal const val ISOLATE = '\u2068'
internal const val ISOLATE_ENDS = '\u2069'

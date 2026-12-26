package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

/**
 * All pages of the app, with a strip above them that concerns the whole app and that nobody can close.
 *
 * @param strip a [Strip], or null. The pages stay the same ones when it comes or goes, with everything that was typed in them.
 */
@Composable
fun WithStrip(strip: (@Composable () -> Unit)?, pages: @Composable () -> Unit) = Column(Modifier.fillMaxSize()) {
    strip?.invoke()
    // The strip stands behind the clock already.
    Box(Modifier.weight(1f).then(if (strip == null) Modifier else Modifier.consumeWindowInsets(WindowInsets.statusBars))) { pages() }
}

/** One sentence and one button, below the clock. */
@Composable
fun Strip(words: Words, button: Words, onPress: () -> Unit) {
    val (paper, line) = colors.wash to colors.washLine
    Box(
        Modifier.fillMaxWidth().drawBehind {
            drawRect(paper)
            val thin = 0.75.dp.toPx()
            drawRect(line, Offset(0f, size.height - thin), Size(size.width, thin))
        }.windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Top + WindowInsetsSides.Horizontal)).padding(horizontal = 16.dp, vertical = 4.dp),
    ) {
        WordsAndEnd({ Text(words, TextLook.second, colors.ink, Modifier.semantics { liveRegion = LiveRegionMode.Polite }) }, { SmallButton(button, onPress, look = ButtonLook.Dark) })
    }
}

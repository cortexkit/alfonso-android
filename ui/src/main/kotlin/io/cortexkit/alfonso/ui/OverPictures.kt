package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

/** Some words in the middle of a [BlackPage], in place of the picture: that it's coming, or why it can't be shown. */
@Composable
fun WordsOnBlack(words: Words?, isUnderWay: Boolean = false, second: Words? = null, button: (@Composable () -> Unit)? = null) =
    Box(Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.safeDrawing).padding(horizontal = 32.dp, vertical = 64.dp), Alignment.Center) {
        Column(Modifier.widthIn(max = 420.dp).semantics { liveRegion = LiveRegionMode.Polite }, Arrangement.spacedBy(14.dp), Alignment.CenterHorizontally) {
            if (isUnderWay) Wheel(24.dp, Color(0x33ffffff), Color.White)
            if (words != null) Text(words, TextLook.body, Color.White, align = TextAlign.Center)
            if (second != null) Text(second, TextLook.second, Color(0xffb8b4ab), align = TextAlign.Center)
            button?.invoke()
        }
    }

/** A few words that lie over a picture for a moment: on which sheet of a PDF somebody is. */
@Composable
fun OnPicture(words: Words) = Box(Modifier.box(Color(0xa8000000), 15.dp).padding(horizontal = 13.dp, vertical = 7.dp)) { Text(words, TextLook.state, Color.White, align = TextAlign.Center) }

/** The name of a video over its own picture. */
@Composable
fun NameOnBlack(words: Words) = Text(words, TextLook.option, Color.White)

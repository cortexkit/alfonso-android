package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

/**
 * A page that is only there to find something: its bar is the way back and the field. The cursor stands in the field when the page is opened, and not when
 * somebody comes back to it from something that was found.
 *
 * @param hint stands in the empty field.
 */
@Composable
fun FindPage(hint: Words, text: String, onType: (String) -> Unit, onBack: () -> Unit, back: Words, state: PageState = rememberPage(), content: PageScope.() -> Unit) {
    val texts = LocalLook.current.texts
    val field = remember { FocusRequester() }
    val isNew = rememberSaveable { booleanArrayOf(true) }
    LaunchedEffect(Unit) {
        if (isNew[0]) field.requestFocus()
        isNew[0] = false
    }
    Frame(
        bar = {
            Row(Modifier.widthIn(max = WIDEST).fillMaxWidth().padding(start = 14.dp, end = 16.dp, top = 4.dp, bottom = 8.dp), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
                RoundButton(Sign.Back, back, onBack)
                Box(Modifier.weight(1f).focusRequester(field)) { Searching(hint, text, onType, Int.MAX_VALUE) }
            }
        },
        foot = null, last = null, fades = { fadesOf(state.list) }, onDrawn = null,
    ) { bottom ->
        val room = remember(bottom, state) { InTheMiddle(top = 4.dp, bottom) { state.width = it } }
        LazyColumn(Modifier.fillMaxSize().then(room.measures), state.list, room) { OnPage(this, texts).content() }
    }
}

/**
 * Something that was found: who has said it, when, and the words around it.
 *
 * @param found which letters of [words] were looked for.
 */
@Composable
fun FoundCard(who: Words, time: Words, words: String, found: List<IntRange>, onTap: () -> Unit) {
    val look = LocalLook.current
    val ground = look.colors.ink.copy(alpha = 0.1f)
    val marked = remember(words, found, ground) {
        buildAnnotatedString {
            append(words)
            // What another program says about these words can't be trusted to lie inside of them.
            for (part in found) if (part.first in words.indices && part.last in words.indices) addStyle(SpanStyle(fontWeight = strong, background = ground), part.first, part.last + 1)
        }
    }
    Column(
        Modifier.padding(start = 16.dp, end = 16.dp, bottom = 10.dp).fillMaxWidth().cardBack(look).pressed(Press.Yes, 18.dp, onPress = onTap).padding(horizontal = 16.dp, vertical = 14.dp),
        Arrangement.spacedBy(7.dp),
    ) {
        WordsAndEnd({ Text(who, TextLook.option, look.colors.ink) }, { Text(time, TextLook.meta, look.colors.soft) })
        BasicText(marked, Modifier.across(isFromRight(words)), look.style(TextLook.body).merge(color = look.colors.ink).byFirstLetter())
    }
}

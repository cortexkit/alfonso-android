package io.cortexkit.alfonso.fonso

import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.runtime.remember
import io.cortexkit.alfonso.bridge.features.MakeupPreviewPage
import io.cortexkit.alfonso.bridge.features.OnMakeupPreview
import io.cortexkit.alfonso.bridge.features.PreviewState
import io.cortexkit.alfonso.bridge.makeup.PreviewTab
import io.cortexkit.alfonso.bridge.makeup.Tab
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tabs
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.MakeupWords
import io.cortexkit.alfonso.words.R

private val PreviewTab.shown get() = when (this) {
    PreviewTab.Tools -> Tab.Tools
    PreviewTab.Flows -> Tab.Flows
    PreviewTab.Skills -> Tab.Skills
}

/** What a Fonso with this persona would be made of, before anybody is hired. The same rows as in [MakeupScreen], and nothing can be changed. */
@Composable
fun PersonaScreen(page: MakeupPreviewPage?, does: (OnMakeupPreview) -> Unit, back: () -> Unit) {
    val words = remember(page?.computer) { MakeupWords(null, page?.computer) }
    val states = PreviewTab.entries.map { key(it) { rememberPage() } }
    val hand = rememberTurned()
    val rows = page?.rows
    val blocks = remember(rows) { rows?.let { blocksOf(it.lines) }.orEmpty() }
    Page(
        say(R.string.hire_made_of), back, say(R.string.page_back), state = states[page?.tab?.ordinal ?: 0], hasCome = page != null,
        above = {
            if (page != null) {
                words.persona(page.persona)?.let { Persona(say(it)) }
                Tabs(PreviewTab.entries.map { say(words.tab(it.shown)) }, page.tab.ordinal, { does(OnMakeupPreview.Shows(PreviewTab.entries[it])) })
            }
        },
    ) {
        if (page == null) return@Page
        words.preview(page.state)?.let { said ->
            if (page.state == PreviewState.Reading) item("reading") { RowsCard { Row(say(said), start = Start.AWheel) } } else note(say(said))
        }
        if (page.state == PreviewState.NotRead) item("again") { MainButton(say(R.string.try_again), { does(OnMakeupPreview.TryAgain) }, look = ButtonLook.Plain) }
        tab(blocks, null, page.tab.shown, words, hand, {}, {})
    }
}

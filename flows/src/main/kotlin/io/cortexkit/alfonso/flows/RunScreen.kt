package io.cortexkit.alfonso.flows

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.details.Transcript
import io.cortexkit.alfonso.bridge.features.OnRun
import io.cortexkit.alfonso.bridge.features.RunPage
import io.cortexkit.alfonso.bridge.run.Shown
import io.cortexkit.alfonso.bridge.run.Stands
import io.cortexkit.alfonso.bridge.run.State
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.FloatingButton
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.RoomPage
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.colors
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.Line
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.RunWords
import kotlin.math.roundToInt

/** Where the picture of a run leads. */
sealed interface ToRun {
    data object Back : ToRun

    /** @property title what the step is called. It's the title of its chat. */
    data class Chat(val transcript: Transcript, val title: Line) : ToRun
}

/** How large the person reads, in percent, as `OpenRun` wants to have it. Then the first picture is arranged only once. */
@Composable
fun textInPercent(): Long = (LocalDensity.current.fontScale * 100).roundToInt().toLong()

/**
 * How a consult or a campaign ran: its steps from top to bottom, with a line from each to those that it needed.
 *
 * @param page null until the core has said something.
 */
@Composable
fun RunScreen(page: RunPage?, does: (OnRun) -> Unit, goes: (ToRun) -> Unit) {
    val percent = textInPercent()
    // The page was opened with the size of before.
    var told by rememberSaveable { mutableLongStateOf(percent) }
    LaunchedEffect(percent) {
        if (told != percent) does(OnRun.TextSize(percent))
        told = percent
    }
    val shown = page?.shown
    val note = page?.let(RunWords::note)
    // It's kept for as long as the page is open, also when Android makes the activity anew.
    val hand = rememberSaveable(saver = RunHand.Saver) { RunHand() }
    RoomPage(
        shown?.let { say(RunWords.title(it)) }, { goes(ToRun.Back) }, say(R.string.page_back), hasCome = page != null,
        above = {
            when {
                shown != null -> About(shown, page, note?.let { say(it) })
                note == null -> Unit
                // It's read, or tried again. Only a computer that doesn't show it at all is asked no more.
                page.stands is Stands.Over || page.computer == null -> Empty(say(note), Sign.Flow)
                else -> Waiting(say(note))
            }
        },
        content = if (shown == null) null else ({
            val lower = WindowInsets.navigationBars.asPaddingValues().calculateBottomPadding().value + 24
            RunSurface(shown.picture, hand, page.by?.face?.shown()?.color, lower, { does(OnRun.Finger(it)) }) { card ->
                card.opens?.let { goes(ToRun.Chat(it, RunWords.name(card))) }
            }
            if (hand.offersWhatsRunning) FloatingButton(say(R.string.run_whats_running), { hand.goesToRunning() }, isUnderWay = true)
        }),
    )
}

/** What is said about the whole run, and whether it's still true. */
@Composable
private fun About(shown: Shown, page: RunPage, note: Words?) = Column(Modifier.fillMaxWidth().padding(start = 24.dp, end = 24.dp, bottom = 6.dp)) {
    val whole = timed { now -> RunWords.whole(shown.whole, page.stands, now) } ?: own("")
    val tone = when (shown.whole.state) {
        State.Failed -> Tone.Brick
        State.WaitsForAnswer -> Tone.Amber
        else -> Tone.Soft
    }
    val runs = shown.whole.state == State.Running && page.stands == Stands.Good && note == null
    Paragraph(whole, Letters.Small, if (note == null) tone else Tone.Soft, isCentered = true, color = if (runs) page.by?.face?.shown()?.color ?: colors.moss.toArgb() else null)
    RunWords.cut(shown.whole)?.let { Paragraph(say(it), Letters.Small, isCentered = true) }
    if (note != null) Column(Modifier.padding(top = 4.dp)) { Paragraph(note, Letters.Small, Tone.Amber, isCentered = true) }
}

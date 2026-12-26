package io.cortexkit.alfonso.step

import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import io.cortexkit.alfonso.bridge.OnStep
import io.cortexkit.alfonso.bridge.chat.CallState
import io.cortexkit.alfonso.bridge.chat.Step
import io.cortexkit.alfonso.bridge.chat.StepPage as DrawnPage
import io.cortexkit.alfonso.ui.ComesLater
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Mark
import io.cortexkit.alfonso.ui.MarkLook
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.PageState
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.SheetTop
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Walk
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.StepWords
import io.cortexkit.alfonso.written.rememberLetters

/**
 * One step of a Fonso's work, as a sheet over the chat: what a tool was asked to do, and what came of it. The arrows at its foot lead through all steps of
 * the chat, and the sheet stays while its content changes.
 *
 * When the tool has a page for its calls, that one is shown first, and "Details" at its end leads to the one with everything that the app knows.
 *
 * A finished voice call has a page of its own, which isn't a sheet (`StepPage.VoiceCall`), and so has a thing of the app that a call stands for
 * (`StepPage.Goes`). Whoever shows this looks at both first. Here such a step has the plain page, so that the arrows can pass it.
 *
 * @param step null while the core has said nothing.
 */
@Composable
fun StepScreen(step: ShownStep?, around: AroundStep, does: (OnStep) -> Unit, goes: (ToStep) -> Unit) {
    val its = step?.step
    // Each call begins at its beginning. The one that is running begins at its end, see `Following`.
    val about = "${step?.opening} ${its?.call}"
    val page = rememberPage(about)
    // Long words are measured before they're shown, and for that somebody has to know how wide the sheet is.
    var width by remember { mutableStateOf<Int?>(null) }
    val wide = width?.let { with(LocalDensity.current) { it.toDp() } }
    val card = (its?.page as? DrawnPage.Card)?.pageCard
    var hasDetails by rememberSaveable(about) { mutableStateOf(false) }
    val isBehind = card != null && hasDetails
    val back = {
        page.beginsAnew()
        hasDetails = false
    }
    // What the page of the tool is made from is still on its way. The page takes the place of the wheel by itself.
    val comes = its?.page == DrawnPage.Comes && !hasDetails
    val pieces = when {
        step == null || comes -> null
        card == null || hasDetails -> key("plain") { plainPage(step, "$about plain", page, around, does, goes) }
        else -> key("card") {
            makersPage(step, card, wide, "$about card", page, around, does, goes) {
                page.beginsAnew()
                hasDetails = true
            }
        }
    }
    ListSheet(
        { goes(ToStep.Close) }, if (its == null) say(R.string.details) else own(its.row.title), state = page,
        above = { Spacer(Modifier.fillMaxWidth().onSizeChanged { width = it.width }) },
        top = { Top(its, if (isBehind) back else null) { goes(ToStep.Close) } },
        foot = { if (its != null) Arrows(its, does) },
        onBack = if (isBehind) back else null,
    ) {
        if (pieces == null) item("later") { ComesLater(atOnce = comes) } else pieces.onto(this)
    }
}

/** So much of the title is seen. It can be a whole command, and that stands below once more. */
private const val LINES_OF_TITLE = 3

/** @param onBack to the page of the tool's maker, from the app's own behind it. */
@Composable
private fun Top(step: Step?, onBack: (() -> Unit)?, onClose: () -> Unit) = SheetTop(
    if (step == null) say(R.string.details) else own(step.row.title),
    { if (onBack == null) RoundButton(Sign.Close, say(R.string.page_close), onClose) else RoundButton(Sign.Back, say(R.string.page_back), onBack) }, lines = LINES_OF_TITLE,
    below = if (step == null) null else ({ Stands(step) }),
)

@Composable
private fun Stands(step: Step) {
    val clock = clock()
    val words = timed { now -> StepWords.stands(step, now, clock) } ?: return
    val wrong = remember(step) { StepWords.wrong(step) }
    Paragraph(words, Letters.Small, marks = listOfNotNull(wrong?.let { Mark(say(it), MarkLook.Wrong) }))
}

@Composable
private fun Arrows(step: Step, does: (OnStep) -> Unit) {
    val place = StepWords.place(step) ?: return
    Walk(say(place), say(R.string.step_before), step.hasBefore, { does(OnStep.Before) }, say(R.string.step_next), step.hasNext) { does(OnStep.Next) }
}

/**
 * The pieces of the sheet from the top to the bottom. They are counted, because the page has to know at which place the lines of an output begin.
 *
 * @property hasLater nothing below the last piece is known yet.
 */
internal class Pieces {
    private class Some(val count: Int, val puts: PageScope.() -> Unit)

    private val all = ArrayList<Some>()
    var count = 0
        private set

    fun one(key: String, sort: String = "piece", content: @Composable () -> Unit) = some(1) { item(key, sort, content) }
    fun many(count: Int, key: (Int) -> Any, sort: String, content: @Composable (Int) -> Unit) = some(count) { items(count, key, sort, content) }

    private fun some(count: Int, puts: PageScope.() -> Unit) {
        all += Some(count, puts)
        this.count += count
    }

    fun onto(page: PageScope) = all.forEach { it.puts(page) }
}

/** The end of a running output stays in sight for as long as it's there. Only a finger decides whether it is: new lines push it out of sight, too. */
@Composable
internal fun rememberFollowing(about: String, step: Step, page: PageState, does: (OnStep) -> Unit): () -> Boolean {
    var follows by remember(about) { mutableStateOf(step.row.state == CallState.Runs || step.row.state == CallState.RunsBehind) }
    val hears by rememberUpdatedState(does)
    LaunchedEffect(about, page) {
        snapshotFlow { page.isAtRest to page.isAtEnd }.collect { (isAtRest, isAtEnd) ->
            if (!isAtRest && follows != isAtEnd) {
                follows = isAtEnd
                hears(OnStep.Follows(isAtEnd))
            }
        }
    }
    return remember(about) { { follows } }
}

/** Follows what the call gives back while the page is open, and keeps in its place what somebody reads. */
@Composable
internal fun Follows(output: OutputOnPage, step: ShownStep, page: PageState, first: Int, count: Int, follows: () -> Boolean) {
    val letters = rememberLetters()
    val newest by rememberUpdatedState(step)
    LaunchedEffect(output, page, letters) {
        snapshotFlow { newest to page.isAtRest }.collect { (now, _) -> now.step.output?.let { output.goesOn(it, now.linesOf(it.text), page, follows, letters) } }
    }
    val rows = output.rows
    val hasEarlier = output.hasEarlier
    SideEffect {
        output.first = first
        val held = output.held
        output.held = null
        if (held != null) page.holds(first + rows.placeOf(held.line), held.at)
        else if (output.isNew(rows, hasEarlier, count) && follows() && page.isAtRest) page.holdsEnd(count)
    }
}

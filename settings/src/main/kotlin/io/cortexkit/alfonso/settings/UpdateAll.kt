package io.cortexkit.alfonso.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.PairedRow
import io.cortexkit.alfonso.bridge.computers.NotStored
import io.cortexkit.alfonso.bridge.computers.OnUpdate
import io.cortexkit.alfonso.bridge.computers.TickRow
import io.cortexkit.alfonso.bridge.computers.UpdateSheet
import io.cortexkit.alfonso.bridge.computers.UpdatesAll
import io.cortexkit.alfonso.bridge.computers.UpdatesPage
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.Button44
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.OnlyThisWindow
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.rememberSheet
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.named
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.applicationSentence
import kotlinx.coroutines.launch

// One press updates several computers, one after the other. Who can be updated, in which order and when one of them begins, the core decides.

/** How many pieces of the page [updatesAll] makes. */
internal val UpdatesPage.belowTheComputers get() = (if (notStored == null) 0 else 1) + if (forAll == UpdatesAll.Nothing) 0 else 1

/** Below the computers: the button for all of them, or how far that is, or what the person has to say before it goes on. */
internal fun PageScope.updatesAll(page: UpdatesPage, does: (OnUpdate) -> Unit) {
    page.notStored?.let { why ->
        item("not stored") { Wash(null) { Paragraph(say(if (why == NotStored.Full) R.string.refused_storage_full else R.string.refused_storage), tone = Tone.Ink) } }
    }
    when (val all = page.forAll) {
        UpdatesAll.Nothing -> Unit
        is UpdatesAll.Offered -> item("all") { MainButton(say(all.button), { does(OnUpdate.Opens) }, look = ButtonLook.Plain) }
        is UpdatesAll.GoesOn -> note(say(all.mayClose.applicationSentence()))
        // A finger that went down on the last question hasn't said yes to this one.
        is UpdatesAll.AsksToGoOn -> item("goes on") { key(all.stamp) { Asks(all.question, all.button) { does(OnUpdate.GoesOn(all.about, all.then, all.stamp)) } } }
        is UpdatesAll.AsksAgain -> item("again") { Asks(all.question, all.button) { does(OnUpdate.Opens) } }
    }
}

/** The run waits for the person here. */
@Composable
private fun Asks(question: Sentence, button: Sentence, onPress: () -> Unit) = Wash(null) {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Paragraph(say(question), tone = Tone.Ink)
        Button44(say(button), onPress, look = ButtonLook.Dark)
    }
}

/**
 * Which computers are updated. One check of the person signs exactly what stands here, so until the last row was seen the button only leads to it.
 *
 * @param computers as the phone calls them.
 * @param means how this phone checks the person. Null as long as nobody knows it.
 */
@Composable
internal fun UpdateAllSheet(sheet: UpdateSheet, computers: List<PairedRow>, means: Means?, does: (OnUpdate) -> Unit) {
    OnlyThisWindow()
    val rows = sheet.computers.mapNotNull { one -> computers.find { it.key == one.computer }?.let { one to it } }
    // A computer that comes along can stand below the edge, so then it's read anew.
    val state = rememberSheet(sheet.id to sheet.computers.map { it.computer })
    var isRead by remember(state) { mutableStateOf(false) }
    val scope = rememberCoroutineScope()
    val closes = { does(OnUpdate.Cancels(sheet.id)) }
    Sheet(
        closes, say(sheet.title), say(sheet.whatHappens), state = state, onEnd = { isRead = true },
        foot = {
            val button = sheet.button
            // Something else would be signed by now than what stood here when the finger came down, and then the finger counts for nothing.
            if (button != null) key(sheet.stamp, isRead) {
                if (isRead || sheet.isChecking) {
                    val press = if (sheet.isChecking) Press.UnderWay else Press.Yes
                    MainButton(say(button), { does(OnUpdate.Presses(sheet.id, sheet.stamp)) }, press, check = means)
                } else MainButton(say(R.string.update_scroll), { scope.launch { state.goOn() } }, look = ButtonLook.Quiet)
            }
            MainButton(say(R.string.cancel), closes, look = ButtonLook.Plain)
        },
    ) {
        RowsCard {
            for ((one, computer) in rows) key(one.computer) {
                OneToTick(one, computer, sheet.isChecking) { does(OnUpdate.Ticks(sheet.id, one.computer, !one.isTicked)) }
            }
        }
        if (sheet.couldntSign) Wash(null) { Paragraph(say(R.string.perm_sheet_not_signed), tone = Tone.Ink) }
    }
}

@Composable
private fun OneToTick(one: TickRow, computer: PairedRow, isChecking: Boolean, turns: () -> Unit) {
    val box = Start.ACheck(one.isTicked)
    val name = say(computer.named().name)
    if (one.canBeTicked) Row(name, one.asksFirst?.let { say(it) }, box, End.Value(say(one.words)), onTap = if (isChecking) null else turns)
    // Why it can't be ticked can be a long sentence, so it stands below the name.
    else Row(name, say(one.words), box, onTap = {}, press = Press.Not(), more = listOfNotNull(one.served?.asMarked()))
}

package io.cortexkit.alfonso.pairing

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.OnJoining
import io.cortexkit.alfonso.bridge.join.OfferRow
import io.cortexkit.alfonso.bridge.join.OfferSheet
import io.cortexkit.alfonso.bridge.join.OfferState
import io.cortexkit.alfonso.bridge.join.OfferStep
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Came
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.OnlyThisWindow
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Seen
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberSettled
import io.cortexkit.alfonso.ui.rememberSheet
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.BatchWords
import io.cortexkit.alfonso.words.R
import kotlinx.coroutines.launch

/**
 * A paired computer offers to pair the phone with others, too. It comes by itself over whatever is open and leaves it as it is, so it hangs in
 * the frame of the app and not in one page.
 */
@Composable
fun OfferOver(offer: OfferSheet, does: (OnJoining) -> Unit) = key(offer.id) {
    OnlyThisWindow()
    Seen(offer) { seen -> Offered(offer, seen, does) }
}

@Composable
private fun Offered(offer: OfferSheet, seen: () -> OfferSheet, does: (OnJoining) -> Unit) {
    val asks = offer.step == OfferStep.Asks
    // When the computers of the offer change, the person has to read them anew before a yes counts.
    val keys = offer.computers.map { it.computer }
    val isSettled by rememberSettled(asks to keys)
    val state = rememberSheet(keys)
    var wasRead by remember(keys) { mutableStateOf(false) }
    val scope = rememberCoroutineScope()
    val closes = { if (isSettled || !asks) does(OnJoining.CloseOffer(offer.id)) }
    val heading = BatchWords.offer(offer)
    Sheet(
        closes, say(heading.title), heading.text?.let { say(it) }, isHeld = offer.step == OfferStep.Pairs, state = state, onEnd = { wasRead = true },
        foot = when (offer.step) {
            OfferStep.Pairs -> null
            OfferStep.Asks -> ({
                // A button of its own, so that a finger that went down on it isn't lifted on the yes.
                if (isSettled && !wasRead) key("goes on") { MainButton(say(R.string.batch_scroll), { scope.launch { state.goOn() } }, look = ButtonLook.Quiet) }
                else MainButton(say(BatchWords.yes(offer)), {
                    val read = seen()
                    if (isSettled && wasRead && read.step == OfferStep.Asks) does(OnJoining.AcceptOffer(read.id, read.computers.map { it.computer }))
                })
                MainButton(say(R.string.not_now), closes, look = ButtonLook.Plain)
            })
            is OfferStep.Over, OfferStep.Ended, OfferStep.NothingToPair -> ({ MainButton(say(R.string.done), closes) })
        },
    ) {
        for (warning in BatchWords.warnings(offer)) Wash(null) { Paragraph(say(warning), tone = Tone.Ink) }
        // An offer that ended before the person had answered has paired nothing, so its computers would only confuse.
        if (offer.step != OfferStep.Ended && offer.computers.isNotEmpty()) RowsCard { for (row in offer.computers) key(row.computer) { InOffer(row, offer, asks) } }
        if (asks) Box(Modifier.padding(bottom = 2.dp)) { Note(say(R.string.batch_access)) }
    }
}

@Composable
private fun InOffer(row: OfferRow, offer: OfferSheet, asks: Boolean) {
    val state = BatchWords.state(row.state)?.takeUnless { asks }?.let { say(it) }
    val end = when {
        state == null -> null
        row.state == OfferState.Paired -> End.HowItCame(Came.There, state)
        else -> End.Value(state)
    }
    Row(own(row.name), BatchWords.why(row, offer.from)?.takeUnless { asks }?.let { say(it) }, end = end)
}

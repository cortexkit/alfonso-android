package io.cortexkit.alfonso.approvals

import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.runtime.rememberCoroutineScope
import io.cortexkit.alfonso.bridge.approval.Offer
import io.cortexkit.alfonso.bridge.approval.Page
import io.cortexkit.alfonso.bridge.approval.TicksAllow
import io.cortexkit.alfonso.bridge.approvalwords.Shown
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.rememberSheet
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.things.Allowed
import io.cortexkit.alfonso.words.R
import kotlinx.coroutines.launch

/**
 * All that a yes with this option allows for good, when it's more than fits on the card. The yes stands at its foot and waits until the last row was
 * on the screen. When the person ticks other Fonsos, other rows are allowed: then the sheet begins at its top and has to be read again.
 */
@Composable
internal fun AllowedSheet(page: Page, offer: Offer, foot: Foot, taps: Taps, words: Shown, onClose: () -> Unit) {
    val signed = offer.signs?.rows ?: return
    val state = rememberSheet(signed.id)
    val scope = rememberCoroutineScope()
    val rows = listOfNotNull(offer.signs?.choice) + (page.ticksAllow as? TicksAllow.These)?.permissions.orEmpty()
    val choice = words.options.getOrNull(page.options.indexOf(offer))
    val sharedRows = listOfNotNull(choice?.permission) + words.ticks?.permissions.orEmpty()
    Sheet(
        onClose, words.ticks?.title?.let { say(it) } ?: say(R.string.install_you_allow), state = state, onEnd = { if (!signed.wasRead) taps.rowsWereRead(signed.id) },
        foot = {
            choice?.waits?.let { Noted(Sign.Down, say(it), Tone.Soft) }
            if (signed.wasRead) foot.YesOnSheet(offer)
            else key("goes on") { MainButton(say(R.string.text_scroll), { scope.launch { state.goOn() } }, look = ButtonLook.Quiet) }
            MainButton(say(R.string.cancel), onClose, look = ButtonLook.Plain)
        },
    ) { Card { Allowed(rows, sharedRows) } }
}

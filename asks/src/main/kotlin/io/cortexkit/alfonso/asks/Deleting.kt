package io.cortexkit.alfonso.asks

import io.cortexkit.alfonso.bridge.devices.Cancelled
import io.cortexkit.alfonso.bridge.devices.Deletion
import io.cortexkit.alfonso.bridge.devices.DeletionStands
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Failure
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.ValueLine
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.DeviceWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.bridge.devices.Row as DeviceRow

/**
 * The account is being deleted, because somebody has asked for it on this or on another device. Whoever sees it on any device can stop it, so it stands
 * above everything else, with its button.
 */
internal fun PageScope.deletion(deletion: Deletion, does: (OnBell) -> Unit) {
    val stands = deletion.stands
    if (stands is DeletionStands.Cancelled) return item("deletion") {
        // Who has cancelled it is only said when it wasn't somebody on this phone: they have just pressed the button.
        val who = if (stands.by == Cancelled.ByThisPhone) null else DeviceWords.stands(deletion)
        RowsCard { Row(say(R.string.del_cancelled), who?.let { say(it) }, Start.ASign(Sign.Good, Tone.Moss)) }
    }
    item("deletion") {
        val clock = clock()
        Wash(null) {
            Paragraph(say(DeviceWords.title(DeviceRow.Deletion)), Letters.Large)
            timed { DeviceWords.starts(deletion, it, clock) }?.let { Paragraph(it) }
        }
    }
    item("deletion facts") {
        val clock = clock()
        RowsCard {
            ValueLine(say(R.string.sign_in_label), say(DeviceWords.way(deletion.signIn)))
            timed { DeviceWords.asked(deletion, it, clock) }?.let { ValueLine(say(R.string.del_asked), it) }
        }
    }
    item("deletion stops") {
        MainButton(say(R.string.del_cancel), { does(OnBell.CancelDeletion(deletion.id)) }, if (stands == DeletionStands.BeingCancelled) Press.UnderWay else Press.Yes)
    }
    if (stands == DeletionStands.Unsure) item("deletion again") { MainButton(say(R.string.device_check_again), { does(OnBell.CheckAccount) }, look = ButtonLook.Plain) }
    item("deletion told") { Failure((DeviceWords.line(deletion) ?: DeviceWords.stands(deletion))?.let { say(it) }) }
}

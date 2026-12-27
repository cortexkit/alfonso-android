// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.approval.Allow as AllowOfApproval
import io.cortexkit.alfonso.bridge.approval.Checked as CheckedOfApproval
import io.cortexkit.alfonso.bridge.approval.Tap as TapOfApproval
import io.cortexkit.alfonso.bridge.flat.InApprovalAllow as FlatInApprovalAllow
import io.cortexkit.alfonso.bridge.flat.InApprovalChecked as FlatInApprovalChecked
import io.cortexkit.alfonso.bridge.flat.InApprovalCheckedVariant as FlatInApprovalCheckedVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalTap as FlatInApprovalTap

/** Each function puts one value into the buffer and returns its place there. */
internal class ApprovalWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inApprovalTap(from: TapOfApproval): Int {
        val option = text(from.option)
        FlatInApprovalTap.startInApprovalTap(to)
        FlatInApprovalTap.addVersion(to, from.version.number)
        FlatInApprovalTap.addChoices(to, from.choices.number)
        FlatInApprovalTap.addOption(to, option)
        return FlatInApprovalTap.endInApprovalTap(to)
    }

    fun inApprovalAllow(from: AllowOfApproval): Int {
        val length = text(from.length)
        val things = places(from.things) { text(it) }
        FlatInApprovalAllow.startInApprovalAllow(to)
        FlatInApprovalAllow.addVersion(to, from.version.number)
        FlatInApprovalAllow.addLength(to, length)
        FlatInApprovalAllow.addThings(to, things)
        return FlatInApprovalAllow.endInApprovalAllow(to)
    }

    fun inApprovalChecked(from: CheckedOfApproval): Int = when (from) {
        CheckedOfApproval.Verified -> {
            FlatInApprovalChecked.startInApprovalChecked(to)
            FlatInApprovalChecked.addVariant(to, FlatInApprovalCheckedVariant.Verified)
            FlatInApprovalChecked.endInApprovalChecked(to)
        }
        CheckedOfApproval.Cancelled -> {
            FlatInApprovalChecked.startInApprovalChecked(to)
            FlatInApprovalChecked.addVariant(to, FlatInApprovalCheckedVariant.Cancelled)
            FlatInApprovalChecked.endInApprovalChecked(to)
        }
        is CheckedOfApproval.NotPossible -> {
            FlatInApprovalChecked.startInApprovalChecked(to)
            FlatInApprovalChecked.addVariant(to, FlatInApprovalCheckedVariant.NotPossible)
            FlatInApprovalChecked.addWhy(to, from.why.ordinal)
            FlatInApprovalChecked.endInApprovalChecked(to)
        }
    }
}

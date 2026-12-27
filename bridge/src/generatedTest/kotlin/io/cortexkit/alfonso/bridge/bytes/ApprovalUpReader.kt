// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.approval.Allow as AllowOfApproval
import io.cortexkit.alfonso.bridge.approval.Checked as CheckedOfApproval
import io.cortexkit.alfonso.bridge.approval.ChoicesVersion as ChoicesVersionOfApproval
import io.cortexkit.alfonso.bridge.approval.NoCheck as NoCheckOfApproval
import io.cortexkit.alfonso.bridge.approval.Tap as TapOfApproval
import io.cortexkit.alfonso.bridge.approval.Version as VersionOfApproval
import io.cortexkit.alfonso.bridge.flat.InApprovalAllow as FlatInApprovalAllow
import io.cortexkit.alfonso.bridge.flat.InApprovalChecked as FlatInApprovalChecked
import io.cortexkit.alfonso.bridge.flat.InApprovalCheckedVariant as FlatInApprovalCheckedVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalTap as FlatInApprovalTap

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ApprovalUpReader(private val all: UpReader) {

    fun inApprovalNoCheck(number: Int): NoCheckOfApproval = NoCheckOfApproval.entries[number]

    fun inApprovalTap(from: FlatInApprovalTap): TapOfApproval = TapOfApproval(
        version = VersionOfApproval(from.version()),
        choices = ChoicesVersionOfApproval(from.choices()),
        option = from.option(),
    )

    fun inApprovalAllow(from: FlatInApprovalAllow): AllowOfApproval = AllowOfApproval(
        version = VersionOfApproval(from.version()),
        length = from.length(),
        things = list(from.thingsLength()) { from.things(it) },
    )

    fun inApprovalChecked(from: FlatInApprovalChecked): CheckedOfApproval = when (val variant = from.variant()) {
        FlatInApprovalCheckedVariant.Verified -> CheckedOfApproval.Verified
        FlatInApprovalCheckedVariant.Cancelled -> CheckedOfApproval.Cancelled
        FlatInApprovalCheckedVariant.NotPossible -> CheckedOfApproval.NotPossible(why = inApprovalNoCheck(from.why()))
        else -> throw BadBytes("CheckedOfApproval $variant")
    }
}

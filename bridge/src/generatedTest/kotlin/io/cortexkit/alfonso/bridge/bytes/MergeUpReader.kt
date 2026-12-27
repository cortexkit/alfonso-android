// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.ApprovalKey
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.flat.ApprovalKey as FlatApprovalKey

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class MergeUpReader(private val all: UpReader) {

    fun approvalKey(from: FlatApprovalKey): ApprovalKey = ApprovalKey(
        computer = ComputerKey(from.computer()),
        id = ApprovalId(from.id()),
    )
}

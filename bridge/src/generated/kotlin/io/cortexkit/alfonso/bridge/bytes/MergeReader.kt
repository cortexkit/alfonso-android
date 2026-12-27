// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.ApprovalKey
import io.cortexkit.alfonso.bridge.Badge
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.MemberComputer
import io.cortexkit.alfonso.bridge.flat.ApprovalKey as FlatApprovalKey
import io.cortexkit.alfonso.bridge.flat.Badge as FlatBadge
import io.cortexkit.alfonso.bridge.flat.MemberComputer as FlatMemberComputer

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class MergeReader(private val all: DownReader) {

    fun approvalKey(from: FlatApprovalKey): ApprovalKey = ApprovalKey(
        computer = ComputerKey(from.computer()),
        id = ApprovalId(from.id()),
    )

    fun badge(from: FlatBadge): Badge = Badge(
        waiting = from.waiting(),
        stopping = from.stopping(),
        exact = from.exact(),
    )

    fun memberComputer(from: FlatMemberComputer): MemberComputer = MemberComputer(
        id = from.id(),
        paired = from.paired()?.let { ComputerKey(it) },
        name = from.name(),
    )
}

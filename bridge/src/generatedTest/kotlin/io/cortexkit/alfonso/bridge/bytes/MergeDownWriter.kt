// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.ApprovalKey
import io.cortexkit.alfonso.bridge.Badge
import io.cortexkit.alfonso.bridge.MemberComputer
import io.cortexkit.alfonso.bridge.flat.ApprovalKey as FlatApprovalKey
import io.cortexkit.alfonso.bridge.flat.Badge as FlatBadge
import io.cortexkit.alfonso.bridge.flat.MemberComputer as FlatMemberComputer

/** Each function puts one value into the buffer and returns its place there. */
internal class MergeDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun approvalKey(from: ApprovalKey): Int {
        val computer = text(from.computer.text)
        val id = text(from.id.text)
        FlatApprovalKey.startApprovalKey(to)
        FlatApprovalKey.addComputer(to, computer)
        FlatApprovalKey.addId(to, id)
        return FlatApprovalKey.endApprovalKey(to)
    }

    fun badge(from: Badge): Int {
        FlatBadge.startBadge(to)
        FlatBadge.addWaiting(to, from.waiting)
        FlatBadge.addStopping(to, from.stopping)
        FlatBadge.addExact(to, from.exact)
        return FlatBadge.endBadge(to)
    }

    fun memberComputer(from: MemberComputer): Int {
        val id = text(from.id)
        val paired = from.paired?.let { text(it.text) } ?: 0
        val name = from.name?.let { text(it) } ?: 0
        FlatMemberComputer.startMemberComputer(to)
        FlatMemberComputer.addId(to, id)
        FlatMemberComputer.addPaired(to, paired)
        FlatMemberComputer.addName(to, name)
        return FlatMemberComputer.endMemberComputer(to)
    }
}

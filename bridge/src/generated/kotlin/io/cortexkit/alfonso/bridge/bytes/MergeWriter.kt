// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.ApprovalKey
import io.cortexkit.alfonso.bridge.flat.ApprovalKey as FlatApprovalKey

/** Each function puts one value into the buffer and returns its place there. */
internal class MergeWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun approvalKey(from: ApprovalKey): Int {
        val computer = text(from.computer.text)
        val id = text(from.id.text)
        FlatApprovalKey.startApprovalKey(to)
        FlatApprovalKey.addComputer(to, computer)
        FlatApprovalKey.addId(to, id)
        return FlatApprovalKey.endApprovalKey(to)
    }
}

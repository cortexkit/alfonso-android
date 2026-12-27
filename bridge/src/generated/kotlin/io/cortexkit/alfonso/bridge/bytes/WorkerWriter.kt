// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InWorkerLoss as FlatInWorkerLoss
import io.cortexkit.alfonso.bridge.worker.Loss as LossOfWorker

/** Each function puts one value into the buffer and returns its place there. */
internal class WorkerWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inWorkerLoss(from: LossOfWorker): Int {
        FlatInWorkerLoss.startInWorkerLoss(to)
        FlatInWorkerLoss.addCommits(to, from.commits)
        FlatInWorkerLoss.addUncommitted(to, from.uncommitted)
        return FlatInWorkerLoss.endInWorkerLoss(to)
    }
}

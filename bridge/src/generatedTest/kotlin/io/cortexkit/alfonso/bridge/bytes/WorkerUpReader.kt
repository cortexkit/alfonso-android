// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InWorkerLoss as FlatInWorkerLoss
import io.cortexkit.alfonso.bridge.worker.Action as ActionOfWorker
import io.cortexkit.alfonso.bridge.worker.Loss as LossOfWorker

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class WorkerUpReader(private val all: UpReader) {

    fun inWorkerAction(number: Int): ActionOfWorker = ActionOfWorker.entries[number]

    fun inWorkerLoss(from: FlatInWorkerLoss): LossOfWorker = LossOfWorker(
        commits = from.commits(),
        uncommitted = from.uncommitted(),
    )
}

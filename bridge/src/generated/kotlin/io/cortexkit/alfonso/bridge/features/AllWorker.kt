// Made by rust/phone-mirror from rust/phone-all/src/worker.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.details.WorkKey
import io.cortexkit.alfonso.bridge.worker.Action
import io.cortexkit.alfonso.bridge.worker.Loss
import io.cortexkit.alfonso.bridge.worker.View

/** A work's card has opened on this Fonso's details. */
data class OpenWorker(
    /** Whose card it is. */
    val fonso: FonsoId,
    /** What it is about. The core supplies the execution separately, from the current card. */
    val work: WorkKey,
)

/** A tap on the work's controls or its question. */
sealed interface OnWorker {
    /** Ask to stop, or press pause or resume. */
    data class Press(
        /** Which control was pressed. */
        val action: Action,
        /** Which execution's controls were shown. */
        val mark: Long,
    ) : OnWorker

    /** Don't stop. */
    data object Dismiss : OnWorker

    /** Stop with the loss as shown in the question. */
    data class Confirm(
        /** Which question was shown. */
        val mark: Long,
        /** The loss that was shown, which may have changed meanwhile. */
        val loss: Loss?,
    ) : OnWorker
}

/** The controls alongside the open work card. */
data class WorkerPage(
    /** This card, rather than one that's since opened in its place. */
    val about: OpenWorker,
    /** The computer's name, for the app's own sentences. */
    val computer: ComputerName?,
    /** What can be drawn and pressed. */
    val controls: View,
)

// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.deletion.Line as LineOfDeletion
import io.cortexkit.alfonso.bridge.deletion.Page as PageOfDeletion
import io.cortexkit.alfonso.bridge.deletion.Step as StepOfDeletion
import io.cortexkit.alfonso.bridge.flat.InDeletionLine as FlatInDeletionLine
import io.cortexkit.alfonso.bridge.flat.InDeletionLineVariant as FlatInDeletionLineVariant
import io.cortexkit.alfonso.bridge.flat.InDeletionPage as FlatInDeletionPage
import io.cortexkit.alfonso.bridge.flat.InDeletionStep as FlatInDeletionStep
import io.cortexkit.alfonso.bridge.flat.InDeletionStepVariant as FlatInDeletionStepVariant

/** Each function puts one value into the buffer and returns its place there. */
internal class DeletionDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inDeletionPage(from: PageOfDeletion): Int {
        val step = inDeletionStep(from.step)
        val line = from.line?.let { inDeletionLine(it) } ?: 0
        FlatInDeletionPage.startInDeletionPage(to)
        FlatInDeletionPage.addStep(to, step)
        FlatInDeletionPage.addLine(to, line)
        return FlatInDeletionPage.endInDeletionPage(to)
    }

    fun inDeletionStep(from: StepOfDeletion): Int = when (from) {
        StepOfDeletion.Overview -> {
            FlatInDeletionStep.startInDeletionStep(to)
            FlatInDeletionStep.addVariant(to, FlatInDeletionStepVariant.Overview)
            FlatInDeletionStep.endInDeletionStep(to)
        }
        is StepOfDeletion.SignIn -> {
            val page = all.join.inJoinAgainPage(from.page)
            FlatInDeletionStep.startInDeletionStep(to)
            FlatInDeletionStep.addVariant(to, FlatInDeletionStepVariant.SignIn)
            FlatInDeletionStep.addPage(to, page)
            FlatInDeletionStep.addWhat(to, from.what.ordinal)
            FlatInDeletionStep.endInDeletionStep(to)
        }
        is StepOfDeletion.Hold -> {
            FlatInDeletionStep.startInDeletionStep(to)
            FlatInDeletionStep.addVariant(to, FlatInDeletionStepVariant.Hold)
            FlatInDeletionStep.addHold(to, from.hold.number)
            FlatInDeletionStep.addWay(to, from.way.ordinal)
            FlatInDeletionStep.addUntil(to, from.until)
            FlatInDeletionStep.addWhat(to, from.what.ordinal)
            FlatInDeletionStep.endInDeletionStep(to)
        }
        is StepOfDeletion.Sending -> {
            FlatInDeletionStep.startInDeletionStep(to)
            FlatInDeletionStep.addVariant(to, FlatInDeletionStepVariant.Sending)
            FlatInDeletionStep.addWhat(to, from.what.ordinal)
            FlatInDeletionStep.endInDeletionStep(to)
        }
        is StepOfDeletion.Unsure -> {
            FlatInDeletionStep.startInDeletionStep(to)
            FlatInDeletionStep.addVariant(to, FlatInDeletionStepVariant.Unsure)
            FlatInDeletionStep.addIsChecking(to, from.isChecking)
            FlatInDeletionStep.endInDeletionStep(to)
        }
        StepOfDeletion.OnlyAdmin -> {
            FlatInDeletionStep.startInDeletionStep(to)
            FlatInDeletionStep.addVariant(to, FlatInDeletionStepVariant.OnlyAdmin)
            FlatInDeletionStep.endInDeletionStep(to)
        }
        is StepOfDeletion.Asked -> {
            FlatInDeletionStep.startInDeletionStep(to)
            FlatInDeletionStep.addVariant(to, FlatInDeletionStepVariant.Asked)
            FlatInDeletionStep.addApple(to, from.apple.ordinal)
            FlatInDeletionStep.endInDeletionStep(to)
        }
        StepOfDeletion.Finished -> {
            FlatInDeletionStep.startInDeletionStep(to)
            FlatInDeletionStep.addVariant(to, FlatInDeletionStepVariant.Finished)
            FlatInDeletionStep.endInDeletionStep(to)
        }
    }

    fun inDeletionLine(from: LineOfDeletion): Int = when (from) {
        LineOfDeletion.OtherAccount -> {
            FlatInDeletionLine.startInDeletionLine(to)
            FlatInDeletionLine.addVariant(to, FlatInDeletionLineVariant.OtherAccount)
            FlatInDeletionLine.endInDeletionLine(to)
        }
        is LineOfDeletion.AddressHasAccount -> {
            val ways = ordinals(from.ways.list) { it.ordinal }
            FlatInDeletionLine.startInDeletionLine(to)
            FlatInDeletionLine.addVariant(to, FlatInDeletionLineVariant.AddressHasAccount)
            FlatInDeletionLine.addWays(to, ways)
            FlatInDeletionLine.endInDeletionLine(to)
        }
        LineOfDeletion.TookTooLong -> {
            FlatInDeletionLine.startInDeletionLine(to)
            FlatInDeletionLine.addVariant(to, FlatInDeletionLineVariant.TookTooLong)
            FlatInDeletionLine.endInDeletionLine(to)
        }
        LineOfDeletion.SignInAgain -> {
            FlatInDeletionLine.startInDeletionLine(to)
            FlatInDeletionLine.addVariant(to, FlatInDeletionLineVariant.SignInAgain)
            FlatInDeletionLine.endInDeletionLine(to)
        }
        LineOfDeletion.NotArrived -> {
            FlatInDeletionLine.startInDeletionLine(to)
            FlatInDeletionLine.addVariant(to, FlatInDeletionLineVariant.NotArrived)
            FlatInDeletionLine.endInDeletionLine(to)
        }
        LineOfDeletion.CancelledMeanwhile -> {
            FlatInDeletionLine.startInDeletionLine(to)
            FlatInDeletionLine.addVariant(to, FlatInDeletionLineVariant.CancelledMeanwhile)
            FlatInDeletionLine.endInDeletionLine(to)
        }
        LineOfDeletion.NotAvailable -> {
            FlatInDeletionLine.startInDeletionLine(to)
            FlatInDeletionLine.addVariant(to, FlatInDeletionLineVariant.NotAvailable)
            FlatInDeletionLine.endInDeletionLine(to)
        }
        is LineOfDeletion.TooManyRequests -> {
            FlatInDeletionLine.startInDeletionLine(to)
            FlatInDeletionLine.addVariant(to, FlatInDeletionLineVariant.TooManyRequests)
            FlatInDeletionLine.addAgainAt(to, from.againAt)
            FlatInDeletionLine.endInDeletionLine(to)
        }
        is LineOfDeletion.NotNow -> {
            FlatInDeletionLine.startInDeletionLine(to)
            FlatInDeletionLine.addVariant(to, FlatInDeletionLineVariant.NotNow)
            FlatInDeletionLine.addWaitS(to, from.waitS)
            FlatInDeletionLine.endInDeletionLine(to)
        }
        LineOfDeletion.AppTooOld -> {
            FlatInDeletionLine.startInDeletionLine(to)
            FlatInDeletionLine.addVariant(to, FlatInDeletionLineVariant.AppTooOld)
            FlatInDeletionLine.endInDeletionLine(to)
        }
        LineOfDeletion.Refused -> {
            FlatInDeletionLine.startInDeletionLine(to)
            FlatInDeletionLine.addVariant(to, FlatInDeletionLineVariant.Refused)
            FlatInDeletionLine.endInDeletionLine(to)
        }
    }
}

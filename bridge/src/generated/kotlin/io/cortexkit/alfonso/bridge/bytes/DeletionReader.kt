// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.deletion.Apple as AppleOfDeletion
import io.cortexkit.alfonso.bridge.deletion.For as ForOfDeletion
import io.cortexkit.alfonso.bridge.deletion.HoldId as HoldIdOfDeletion
import io.cortexkit.alfonso.bridge.deletion.Line as LineOfDeletion
import io.cortexkit.alfonso.bridge.deletion.Page as PageOfDeletion
import io.cortexkit.alfonso.bridge.deletion.Step as StepOfDeletion
import io.cortexkit.alfonso.bridge.flat.InDeletionLine as FlatInDeletionLine
import io.cortexkit.alfonso.bridge.flat.InDeletionLineVariant as FlatInDeletionLineVariant
import io.cortexkit.alfonso.bridge.flat.InDeletionPage as FlatInDeletionPage
import io.cortexkit.alfonso.bridge.flat.InDeletionStep as FlatInDeletionStep
import io.cortexkit.alfonso.bridge.flat.InDeletionStepVariant as FlatInDeletionStepVariant
import io.cortexkit.alfonso.bridge.flat.InJoinAgainPage as FlatInJoinAgainPage
import io.cortexkit.alfonso.bridge.join.AccountWays as AccountWaysOfJoin

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class DeletionReader(private val all: DownReader) {
    private val inDeletionPageLine = FlatInDeletionLine()
    private val inDeletionPageStep = FlatInDeletionStep()
    private val inDeletionStepSignInPage = FlatInJoinAgainPage()

    fun inDeletionPage(from: FlatInDeletionPage): PageOfDeletion = PageOfDeletion(
        step = inDeletionStep(from.step(inDeletionPageStep)),
        line = from.line(inDeletionPageLine)?.let { inDeletionLine(it) },
    )

    fun inDeletionStep(from: FlatInDeletionStep): StepOfDeletion = when (val variant = from.variant()) {
        FlatInDeletionStepVariant.Overview -> StepOfDeletion.Overview
        FlatInDeletionStepVariant.SignIn -> StepOfDeletion.SignIn(
            page = all.join.inJoinAgainPage(from.page(inDeletionStepSignInPage)),
            what = inDeletionFor(from.what()),
        )
        FlatInDeletionStepVariant.Hold -> StepOfDeletion.Hold(
            hold = HoldIdOfDeletion(from.hold()),
            way = all.join.inJoinWay(from.way()),
            until = from.until(),
            what = inDeletionFor(from.what()),
        )
        FlatInDeletionStepVariant.Sending -> StepOfDeletion.Sending(what = inDeletionFor(from.what()))
        FlatInDeletionStepVariant.Unsure -> StepOfDeletion.Unsure(isChecking = from.isChecking())
        FlatInDeletionStepVariant.OnlyAdmin -> StepOfDeletion.OnlyAdmin
        FlatInDeletionStepVariant.Asked -> StepOfDeletion.Asked(apple = inDeletionApple(from.apple()))
        FlatInDeletionStepVariant.Finished -> StepOfDeletion.Finished
        else -> throw BadBytes("StepOfDeletion $variant")
    }

    fun inDeletionFor(number: Int): ForOfDeletion = ForOfDeletion.entries[number]

    fun inDeletionApple(number: Int): AppleOfDeletion = AppleOfDeletion.entries[number]

    fun inDeletionLine(from: FlatInDeletionLine): LineOfDeletion = when (val variant = from.variant()) {
        FlatInDeletionLineVariant.OtherAccount -> LineOfDeletion.OtherAccount
        FlatInDeletionLineVariant.AddressHasAccount -> LineOfDeletion.AddressHasAccount(
            ways = AccountWaysOfJoin(list(from.waysLength()) { all.join.inJoinWay(from.ways(it)) }),
        )
        FlatInDeletionLineVariant.TookTooLong -> LineOfDeletion.TookTooLong
        FlatInDeletionLineVariant.SignInAgain -> LineOfDeletion.SignInAgain
        FlatInDeletionLineVariant.NotArrived -> LineOfDeletion.NotArrived
        FlatInDeletionLineVariant.CancelledMeanwhile -> LineOfDeletion.CancelledMeanwhile
        FlatInDeletionLineVariant.NotAvailable -> LineOfDeletion.NotAvailable
        FlatInDeletionLineVariant.TooManyRequests -> LineOfDeletion.TooManyRequests(againAt = from.againAt())
        FlatInDeletionLineVariant.NotNow -> LineOfDeletion.NotNow(waitS = from.waitS())
        FlatInDeletionLineVariant.AppTooOld -> LineOfDeletion.AppTooOld
        FlatInDeletionLineVariant.Refused -> LineOfDeletion.Refused
        else -> throw BadBytes("LineOfDeletion $variant")
    }
}

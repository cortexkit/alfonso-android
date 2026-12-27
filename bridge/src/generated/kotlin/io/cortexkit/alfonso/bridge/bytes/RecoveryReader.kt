// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.RecoveryWords
import io.cortexkit.alfonso.bridge.flat.InApprovalNotHere as FlatInApprovalNotHere
import io.cortexkit.alfonso.bridge.flat.InRecoveryAskPasskey as FlatInRecoveryAskPasskey
import io.cortexkit.alfonso.bridge.flat.InRecoveryCode as FlatInRecoveryCode
import io.cortexkit.alfonso.bridge.flat.InRecoveryCodeVariant as FlatInRecoveryCodeVariant
import io.cortexkit.alfonso.bridge.flat.InRecoveryEnd as FlatInRecoveryEnd
import io.cortexkit.alfonso.bridge.flat.InRecoveryEndVariant as FlatInRecoveryEndVariant
import io.cortexkit.alfonso.bridge.flat.InRecoveryFacts as FlatInRecoveryFacts
import io.cortexkit.alfonso.bridge.flat.InRecoveryLine as FlatInRecoveryLine
import io.cortexkit.alfonso.bridge.flat.InRecoveryLineVariant as FlatInRecoveryLineVariant
import io.cortexkit.alfonso.bridge.flat.InRecoveryMake as FlatInRecoveryMake
import io.cortexkit.alfonso.bridge.flat.InRecoveryMakeVariant as FlatInRecoveryMakeVariant
import io.cortexkit.alfonso.bridge.flat.InRecoveryNoMake as FlatInRecoveryNoMake
import io.cortexkit.alfonso.bridge.flat.InRecoveryNoMakeVariant as FlatInRecoveryNoMakeVariant
import io.cortexkit.alfonso.bridge.flat.InRecoveryOpeningPage as FlatInRecoveryOpeningPage
import io.cortexkit.alfonso.bridge.flat.InRecoveryOpeningPageVariant as FlatInRecoveryOpeningPageVariant
import io.cortexkit.alfonso.bridge.flat.InRecoveryPage as FlatInRecoveryPage
import io.cortexkit.alfonso.bridge.flat.InRecoveryRefusal as FlatInRecoveryRefusal
import io.cortexkit.alfonso.bridge.flat.InRecoveryStage as FlatInRecoveryStage
import io.cortexkit.alfonso.bridge.flat.InRecoveryStageVariant as FlatInRecoveryStageVariant
import io.cortexkit.alfonso.bridge.flat.InRecoveryTrouble as FlatInRecoveryTrouble
import io.cortexkit.alfonso.bridge.flat.InRecoveryTroubleVariant as FlatInRecoveryTroubleVariant
import io.cortexkit.alfonso.bridge.flat.InRecoveryWhich as FlatInRecoveryWhich
import io.cortexkit.alfonso.bridge.flat.InRecoveryWhichVariant as FlatInRecoveryWhichVariant
import io.cortexkit.alfonso.bridge.recovery.AskPasskey as AskPasskeyOfRecovery
import io.cortexkit.alfonso.bridge.recovery.Code as CodeOfRecovery
import io.cortexkit.alfonso.bridge.recovery.End as EndOfRecovery
import io.cortexkit.alfonso.bridge.recovery.Facts as FactsOfRecovery
import io.cortexkit.alfonso.bridge.recovery.Line as LineOfRecovery
import io.cortexkit.alfonso.bridge.recovery.Make as MakeOfRecovery
import io.cortexkit.alfonso.bridge.recovery.NoMake as NoMakeOfRecovery
import io.cortexkit.alfonso.bridge.recovery.NotOpened as NotOpenedOfRecovery
import io.cortexkit.alfonso.bridge.recovery.OpeningPage as OpeningPageOfRecovery
import io.cortexkit.alfonso.bridge.recovery.Page as PageOfRecovery
import io.cortexkit.alfonso.bridge.recovery.PageId as PageIdOfRecovery
import io.cortexkit.alfonso.bridge.recovery.PasskeyId as PasskeyIdOfRecovery
import io.cortexkit.alfonso.bridge.recovery.Refusal as RefusalOfRecovery
import io.cortexkit.alfonso.bridge.recovery.Stage as StageOfRecovery
import io.cortexkit.alfonso.bridge.recovery.Trouble as TroubleOfRecovery
import io.cortexkit.alfonso.bridge.recovery.Which as WhichOfRecovery

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class RecoveryReader(private val all: DownReader) {
    private val inRecoveryAskPasskeyWhich = FlatInRecoveryWhich()
    private val inRecoveryEndRefusedRefusal = FlatInRecoveryRefusal()
    private val inRecoveryLineNoFileYetRefusal = FlatInRecoveryRefusal()
    private val inRecoveryMakeNotWhy = FlatInRecoveryNoMake()
    private val inRecoveryNoMakeNotHereWhy = FlatInApprovalNotHere()
    private val inRecoveryOpeningPageStartTrouble = FlatInRecoveryTrouble()
    private val inRecoveryPageFacts = FlatInRecoveryFacts()
    private val inRecoveryPageLine = FlatInRecoveryLine()
    private val inRecoveryPageMake = FlatInRecoveryMake()
    private val inRecoveryPageStage = FlatInRecoveryStage()
    private val inRecoveryRefusalCode = FlatInRecoveryCode()
    private val inRecoveryStageOverEnd = FlatInRecoveryEnd()

    fun inRecoveryAskPasskey(from: FlatInRecoveryAskPasskey): AskPasskeyOfRecovery = AskPasskeyOfRecovery(
        id = PasskeyIdOfRecovery(from.id()),
        which = inRecoveryWhich(from.which(inRecoveryAskPasskeyWhich)),
        input = bytes(from.inputAsByteBuffer()),
    )

    fun inRecoveryWhich(from: FlatInRecoveryWhich): WhichOfRecovery = when (val variant = from.variant()) {
        FlatInRecoveryWhichVariant.AnyHere -> WhichOfRecovery.AnyHere
        FlatInRecoveryWhichVariant.New -> WhichOfRecovery.New(shownAs = from.shownAs())
        FlatInRecoveryWhichVariant.This -> WhichOfRecovery.This(
            credential = bytes(from.credentialAsByteBuffer()),
            onlyHere = from.onlyHere(),
        )
        else -> throw BadBytes("WhichOfRecovery $variant")
    }

    fun inRecoveryPage(from: FlatInRecoveryPage): PageOfRecovery = PageOfRecovery(
        id = PageIdOfRecovery(from.id()),
        computer = from.computer(),
        card = from.card(),
        facts = from.facts(inRecoveryPageFacts)?.let { inRecoveryFacts(it) },
        endsAt = if (from.hasEndsAt()) from.endsAt() else null,
        stage = inRecoveryStage(from.stage(inRecoveryPageStage)),
        make = inRecoveryMake(from.make(inRecoveryPageMake)),
        declines = from.declines(),
        line = from.line(inRecoveryPageLine)?.let { inRecoveryLine(it) },
        passkeyIsLeft = from.passkeyIsLeft(),
        mayExist = from.mayExist(),
        asksToLeave = from.asksToLeave(),
        worksFrom = from.worksFrom(),
    )

    fun inRecoveryFacts(from: FlatInRecoveryFacts): FactsOfRecovery = FactsOfRecovery(
        key = from.key(),
        askedAtMs = from.askedAtMs(),
    )

    fun inRecoveryStage(from: FlatInRecoveryStage): StageOfRecovery = when (val variant = from.variant()) {
        FlatInRecoveryStageVariant.Asked -> StageOfRecovery.Asked
        FlatInRecoveryStageVariant.Passkey -> StageOfRecovery.Passkey
        FlatInRecoveryStageVariant.CannotLock -> StageOfRecovery.CannotLock
        FlatInRecoveryStageVariant.Approval -> StageOfRecovery.Approval
        FlatInRecoveryStageVariant.Sealing -> StageOfRecovery.Sealing
        FlatInRecoveryStageVariant.Again -> StageOfRecovery.Again
        FlatInRecoveryStageVariant.NeedsPasskey -> StageOfRecovery.NeedsPasskey
        FlatInRecoveryStageVariant.Unsaved -> StageOfRecovery.Unsaved(name = from.name(), wasClosed = from.wasClosed())
        FlatInRecoveryStageVariant.Saving -> StageOfRecovery.Saving(name = from.name())
        FlatInRecoveryStageVariant.Saved -> StageOfRecovery.Saved(name = from.name())
        FlatInRecoveryStageVariant.Declining -> StageOfRecovery.Declining
        FlatInRecoveryStageVariant.Over -> StageOfRecovery.Over(end = inRecoveryEnd(from.end(inRecoveryStageOverEnd)))
        else -> throw BadBytes("StageOfRecovery $variant")
    }

    fun inRecoveryEnd(from: FlatInRecoveryEnd): EndOfRecovery = when (val variant = from.variant()) {
        FlatInRecoveryEndVariant.Expired -> EndOfRecovery.Expired
        FlatInRecoveryEndVariant.Withdrawn -> EndOfRecovery.Withdrawn
        FlatInRecoveryEndVariant.AnsweredElsewhere -> EndOfRecovery.AnsweredElsewhere
        FlatInRecoveryEndVariant.Declined -> EndOfRecovery.Declined
        FlatInRecoveryEndVariant.NoLongerOpen -> EndOfRecovery.NoLongerOpen
        FlatInRecoveryEndVariant.Refused -> EndOfRecovery.Refused(
            refusal = inRecoveryRefusal(from.refusal(inRecoveryEndRefusedRefusal)),
        )
        FlatInRecoveryEndVariant.WrongFile -> EndOfRecovery.WrongFile
        FlatInRecoveryEndVariant.NoAnswer -> EndOfRecovery.NoAnswer
        FlatInRecoveryEndVariant.Left -> EndOfRecovery.Left
        FlatInRecoveryEndVariant.WasApproved -> EndOfRecovery.WasApproved
        else -> throw BadBytes("EndOfRecovery $variant")
    }

    fun inRecoveryRefusal(from: FlatInRecoveryRefusal): RefusalOfRecovery = RefusalOfRecovery(
        code = inRecoveryCode(from.code(inRecoveryRefusalCode)),
        remedy = from.remedy(),
    )

    fun inRecoveryCode(from: FlatInRecoveryCode): CodeOfRecovery = when (val variant = from.variant()) {
        FlatInRecoveryCodeVariant.CarrierRequired -> CodeOfRecovery.CarrierRequired
        FlatInRecoveryCodeVariant.NotFound -> CodeOfRecovery.NotFound
        FlatInRecoveryCodeVariant.PhoneNotAttested -> CodeOfRecovery.PhoneNotAttested
        FlatInRecoveryCodeVariant.InvalidParams -> CodeOfRecovery.InvalidParams
        FlatInRecoveryCodeVariant.PairingUnavailable -> CodeOfRecovery.PairingUnavailable
        FlatInRecoveryCodeVariant.PhoneNotRegistered -> CodeOfRecovery.PhoneNotRegistered
        FlatInRecoveryCodeVariant.ApprovalKeyUnproven -> CodeOfRecovery.ApprovalKeyUnproven
        FlatInRecoveryCodeVariant.HomeElsewhere -> CodeOfRecovery.HomeElsewhere
        FlatInRecoveryCodeVariant.SetupIncomplete -> CodeOfRecovery.SetupIncomplete
        FlatInRecoveryCodeVariant.ApprovalInvalid -> CodeOfRecovery.ApprovalInvalid
        FlatInRecoveryCodeVariant.RequestUnknown -> CodeOfRecovery.RequestUnknown
        FlatInRecoveryCodeVariant.InProgress -> CodeOfRecovery.InProgress
        FlatInRecoveryCodeVariant.TransportInvalid -> CodeOfRecovery.TransportInvalid
        FlatInRecoveryCodeVariant.ChangeUnfinished -> CodeOfRecovery.ChangeUnfinished
        FlatInRecoveryCodeVariant.NoRecoveryKey -> CodeOfRecovery.NoRecoveryKey
        FlatInRecoveryCodeVariant.KeyChanged -> CodeOfRecovery.KeyChanged
        FlatInRecoveryCodeVariant.KeyUnreadable -> CodeOfRecovery.KeyUnreadable
        FlatInRecoveryCodeVariant.StoreError -> CodeOfRecovery.StoreError
        FlatInRecoveryCodeVariant.NoAnswerInTime -> CodeOfRecovery.NoAnswerInTime
        FlatInRecoveryCodeVariant.ProviderUnavailable -> CodeOfRecovery.ProviderUnavailable
        FlatInRecoveryCodeVariant.Warming -> CodeOfRecovery.Warming
        FlatInRecoveryCodeVariant.Reloading -> CodeOfRecovery.Reloading
        FlatInRecoveryCodeVariant.TargetUnavailable -> CodeOfRecovery.TargetUnavailable
        FlatInRecoveryCodeVariant.Other -> CodeOfRecovery.Other(word = from.word())
        else -> throw BadBytes("CodeOfRecovery $variant")
    }

    fun inRecoveryMake(from: FlatInRecoveryMake): MakeOfRecovery = when (val variant = from.variant()) {
        FlatInRecoveryMakeVariant.Works -> MakeOfRecovery.Works
        FlatInRecoveryMakeVariant.Not -> MakeOfRecovery.Not(why = inRecoveryNoMake(from.why(inRecoveryMakeNotWhy)))
        FlatInRecoveryMakeVariant.Past -> MakeOfRecovery.Past
        else -> throw BadBytes("MakeOfRecovery $variant")
    }

    fun inRecoveryNoMake(from: FlatInRecoveryNoMake): NoMakeOfRecovery = when (val variant = from.variant()) {
        FlatInRecoveryNoMakeVariant.CannotBeRead -> NoMakeOfRecovery.CannotBeRead
        FlatInRecoveryNoMakeVariant.Over -> NoMakeOfRecovery.Over(clock = all.signed.inSignedClock(from.clock()))
        FlatInRecoveryNoMakeVariant.MayBeDeclined -> NoMakeOfRecovery.MayBeDeclined
        FlatInRecoveryNoMakeVariant.NoPasskeys -> NoMakeOfRecovery.NoPasskeys
        FlatInRecoveryNoMakeVariant.NotHere -> NoMakeOfRecovery.NotHere(
            why = all.approval.inApprovalNotHere(from.why(inRecoveryNoMakeNotHereWhy)),
        )
        else -> throw BadBytes("NoMakeOfRecovery $variant")
    }

    fun inRecoveryLine(from: FlatInRecoveryLine): LineOfRecovery = when (val variant = from.variant()) {
        FlatInRecoveryLineVariant.PasskeyFailed -> LineOfRecovery.PasskeyFailed
        FlatInRecoveryLineVariant.CouldNotLock -> LineOfRecovery.CouldNotLock
        FlatInRecoveryLineVariant.NotApproved -> LineOfRecovery.NotApproved
        FlatInRecoveryLineVariant.NoCheck -> LineOfRecovery.NoCheck(why = all.approval.inApprovalNoCheck(from.why()))
        FlatInRecoveryLineVariant.WrongSignature -> LineOfRecovery.WrongSignature
        FlatInRecoveryLineVariant.NotStored -> LineOfRecovery.NotStored
        FlatInRecoveryLineVariant.NoFileYet -> LineOfRecovery.NoFileYet(
            refusal = from.refusal(inRecoveryLineNoFileYetRefusal)?.let { inRecoveryRefusal(it) },
        )
        FlatInRecoveryLineVariant.NotDeclined -> LineOfRecovery.NotDeclined
        else -> throw BadBytes("LineOfRecovery $variant")
    }

    fun inRecoveryOpeningPage(from: FlatInRecoveryOpeningPage): OpeningPageOfRecovery = when (val variant = from.variant()) {
        FlatInRecoveryOpeningPageVariant.Start -> OpeningPageOfRecovery.Start(
            trouble = from.trouble(inRecoveryOpeningPageStartTrouble)?.let { inRecoveryTrouble(it) },
            isBusy = from.isBusy(),
        )
        FlatInRecoveryOpeningPageVariant.Words -> OpeningPageOfRecovery.Words(
            words = RecoveryWords(bytes(from.wordsAsByteBuffer())),
            shortKey = from.shortKey(),
        )
        else -> throw BadBytes("OpeningPageOfRecovery $variant")
    }

    fun inRecoveryTrouble(from: FlatInRecoveryTrouble): TroubleOfRecovery = when (val variant = from.variant()) {
        FlatInRecoveryTroubleVariant.NotAFile -> TroubleOfRecovery.NotAFile
        FlatInRecoveryTroubleVariant.NotOpened -> TroubleOfRecovery.NotOpened(notOpened = inRecoveryNotOpened(from.notOpened()))
        else -> throw BadBytes("TroubleOfRecovery $variant")
    }

    fun inRecoveryNotOpened(number: Int): NotOpenedOfRecovery = NotOpenedOfRecovery.entries[number]
}

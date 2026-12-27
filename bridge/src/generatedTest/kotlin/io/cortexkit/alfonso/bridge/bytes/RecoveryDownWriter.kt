// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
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
import io.cortexkit.alfonso.bridge.recovery.OpeningPage as OpeningPageOfRecovery
import io.cortexkit.alfonso.bridge.recovery.Page as PageOfRecovery
import io.cortexkit.alfonso.bridge.recovery.Refusal as RefusalOfRecovery
import io.cortexkit.alfonso.bridge.recovery.Stage as StageOfRecovery
import io.cortexkit.alfonso.bridge.recovery.Trouble as TroubleOfRecovery
import io.cortexkit.alfonso.bridge.recovery.Which as WhichOfRecovery

/** Each function puts one value into the buffer and returns its place there. */
internal class RecoveryDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inRecoveryAskPasskey(from: AskPasskeyOfRecovery): Int {
        val which = inRecoveryWhich(from.which)
        val input = bytes(from.input)
        FlatInRecoveryAskPasskey.startInRecoveryAskPasskey(to)
        FlatInRecoveryAskPasskey.addId(to, from.id.number)
        FlatInRecoveryAskPasskey.addWhich(to, which)
        FlatInRecoveryAskPasskey.addInput(to, input)
        return FlatInRecoveryAskPasskey.endInRecoveryAskPasskey(to)
    }

    fun inRecoveryWhich(from: WhichOfRecovery): Int = when (from) {
        WhichOfRecovery.AnyHere -> {
            FlatInRecoveryWhich.startInRecoveryWhich(to)
            FlatInRecoveryWhich.addVariant(to, FlatInRecoveryWhichVariant.AnyHere)
            FlatInRecoveryWhich.endInRecoveryWhich(to)
        }
        is WhichOfRecovery.New -> {
            val shownAs = text(from.shownAs)
            FlatInRecoveryWhich.startInRecoveryWhich(to)
            FlatInRecoveryWhich.addVariant(to, FlatInRecoveryWhichVariant.New)
            FlatInRecoveryWhich.addShownAs(to, shownAs)
            FlatInRecoveryWhich.endInRecoveryWhich(to)
        }
        is WhichOfRecovery.This -> {
            val credential = bytes(from.credential)
            FlatInRecoveryWhich.startInRecoveryWhich(to)
            FlatInRecoveryWhich.addVariant(to, FlatInRecoveryWhichVariant.This)
            FlatInRecoveryWhich.addCredential(to, credential)
            FlatInRecoveryWhich.addOnlyHere(to, from.onlyHere)
            FlatInRecoveryWhich.endInRecoveryWhich(to)
        }
    }

    fun inRecoveryPage(from: PageOfRecovery): Int {
        val computer = text(from.computer)
        val card = text(from.card)
        val facts = from.facts?.let { inRecoveryFacts(it) } ?: 0
        val stage = inRecoveryStage(from.stage)
        val make = inRecoveryMake(from.make)
        val line = from.line?.let { inRecoveryLine(it) } ?: 0
        FlatInRecoveryPage.startInRecoveryPage(to)
        FlatInRecoveryPage.addId(to, from.id.number)
        FlatInRecoveryPage.addComputer(to, computer)
        FlatInRecoveryPage.addCard(to, card)
        FlatInRecoveryPage.addFacts(to, facts)
        from.endsAt?.let { present { FlatInRecoveryPage.addEndsAt(to, it) } }
        FlatInRecoveryPage.addStage(to, stage)
        FlatInRecoveryPage.addMake(to, make)
        FlatInRecoveryPage.addDeclines(to, from.declines)
        FlatInRecoveryPage.addLine(to, line)
        FlatInRecoveryPage.addPasskeyIsLeft(to, from.passkeyIsLeft)
        FlatInRecoveryPage.addMayExist(to, from.mayExist)
        FlatInRecoveryPage.addAsksToLeave(to, from.asksToLeave)
        FlatInRecoveryPage.addWorksFrom(to, from.worksFrom)
        return FlatInRecoveryPage.endInRecoveryPage(to)
    }

    fun inRecoveryFacts(from: FactsOfRecovery): Int {
        val key = text(from.key)
        FlatInRecoveryFacts.startInRecoveryFacts(to)
        FlatInRecoveryFacts.addKey(to, key)
        FlatInRecoveryFacts.addAskedAtMs(to, from.askedAtMs)
        return FlatInRecoveryFacts.endInRecoveryFacts(to)
    }

    fun inRecoveryStage(from: StageOfRecovery): Int = when (from) {
        StageOfRecovery.Asked -> {
            FlatInRecoveryStage.startInRecoveryStage(to)
            FlatInRecoveryStage.addVariant(to, FlatInRecoveryStageVariant.Asked)
            FlatInRecoveryStage.endInRecoveryStage(to)
        }
        StageOfRecovery.Passkey -> {
            FlatInRecoveryStage.startInRecoveryStage(to)
            FlatInRecoveryStage.addVariant(to, FlatInRecoveryStageVariant.Passkey)
            FlatInRecoveryStage.endInRecoveryStage(to)
        }
        StageOfRecovery.CannotLock -> {
            FlatInRecoveryStage.startInRecoveryStage(to)
            FlatInRecoveryStage.addVariant(to, FlatInRecoveryStageVariant.CannotLock)
            FlatInRecoveryStage.endInRecoveryStage(to)
        }
        StageOfRecovery.Approval -> {
            FlatInRecoveryStage.startInRecoveryStage(to)
            FlatInRecoveryStage.addVariant(to, FlatInRecoveryStageVariant.Approval)
            FlatInRecoveryStage.endInRecoveryStage(to)
        }
        StageOfRecovery.Sealing -> {
            FlatInRecoveryStage.startInRecoveryStage(to)
            FlatInRecoveryStage.addVariant(to, FlatInRecoveryStageVariant.Sealing)
            FlatInRecoveryStage.endInRecoveryStage(to)
        }
        StageOfRecovery.Again -> {
            FlatInRecoveryStage.startInRecoveryStage(to)
            FlatInRecoveryStage.addVariant(to, FlatInRecoveryStageVariant.Again)
            FlatInRecoveryStage.endInRecoveryStage(to)
        }
        StageOfRecovery.NeedsPasskey -> {
            FlatInRecoveryStage.startInRecoveryStage(to)
            FlatInRecoveryStage.addVariant(to, FlatInRecoveryStageVariant.NeedsPasskey)
            FlatInRecoveryStage.endInRecoveryStage(to)
        }
        is StageOfRecovery.Unsaved -> {
            val name = text(from.name)
            FlatInRecoveryStage.startInRecoveryStage(to)
            FlatInRecoveryStage.addVariant(to, FlatInRecoveryStageVariant.Unsaved)
            FlatInRecoveryStage.addName(to, name)
            FlatInRecoveryStage.addWasClosed(to, from.wasClosed)
            FlatInRecoveryStage.endInRecoveryStage(to)
        }
        is StageOfRecovery.Saving -> {
            val name = text(from.name)
            FlatInRecoveryStage.startInRecoveryStage(to)
            FlatInRecoveryStage.addVariant(to, FlatInRecoveryStageVariant.Saving)
            FlatInRecoveryStage.addName(to, name)
            FlatInRecoveryStage.endInRecoveryStage(to)
        }
        is StageOfRecovery.Saved -> {
            val name = text(from.name)
            FlatInRecoveryStage.startInRecoveryStage(to)
            FlatInRecoveryStage.addVariant(to, FlatInRecoveryStageVariant.Saved)
            FlatInRecoveryStage.addName(to, name)
            FlatInRecoveryStage.endInRecoveryStage(to)
        }
        StageOfRecovery.Declining -> {
            FlatInRecoveryStage.startInRecoveryStage(to)
            FlatInRecoveryStage.addVariant(to, FlatInRecoveryStageVariant.Declining)
            FlatInRecoveryStage.endInRecoveryStage(to)
        }
        is StageOfRecovery.Over -> {
            val end = inRecoveryEnd(from.end)
            FlatInRecoveryStage.startInRecoveryStage(to)
            FlatInRecoveryStage.addVariant(to, FlatInRecoveryStageVariant.Over)
            FlatInRecoveryStage.addEnd(to, end)
            FlatInRecoveryStage.endInRecoveryStage(to)
        }
    }

    fun inRecoveryEnd(from: EndOfRecovery): Int = when (from) {
        EndOfRecovery.Expired -> {
            FlatInRecoveryEnd.startInRecoveryEnd(to)
            FlatInRecoveryEnd.addVariant(to, FlatInRecoveryEndVariant.Expired)
            FlatInRecoveryEnd.endInRecoveryEnd(to)
        }
        EndOfRecovery.Withdrawn -> {
            FlatInRecoveryEnd.startInRecoveryEnd(to)
            FlatInRecoveryEnd.addVariant(to, FlatInRecoveryEndVariant.Withdrawn)
            FlatInRecoveryEnd.endInRecoveryEnd(to)
        }
        EndOfRecovery.AnsweredElsewhere -> {
            FlatInRecoveryEnd.startInRecoveryEnd(to)
            FlatInRecoveryEnd.addVariant(to, FlatInRecoveryEndVariant.AnsweredElsewhere)
            FlatInRecoveryEnd.endInRecoveryEnd(to)
        }
        EndOfRecovery.Declined -> {
            FlatInRecoveryEnd.startInRecoveryEnd(to)
            FlatInRecoveryEnd.addVariant(to, FlatInRecoveryEndVariant.Declined)
            FlatInRecoveryEnd.endInRecoveryEnd(to)
        }
        EndOfRecovery.NoLongerOpen -> {
            FlatInRecoveryEnd.startInRecoveryEnd(to)
            FlatInRecoveryEnd.addVariant(to, FlatInRecoveryEndVariant.NoLongerOpen)
            FlatInRecoveryEnd.endInRecoveryEnd(to)
        }
        is EndOfRecovery.Refused -> {
            val refusal = inRecoveryRefusal(from.refusal)
            FlatInRecoveryEnd.startInRecoveryEnd(to)
            FlatInRecoveryEnd.addVariant(to, FlatInRecoveryEndVariant.Refused)
            FlatInRecoveryEnd.addRefusal(to, refusal)
            FlatInRecoveryEnd.endInRecoveryEnd(to)
        }
        EndOfRecovery.WrongFile -> {
            FlatInRecoveryEnd.startInRecoveryEnd(to)
            FlatInRecoveryEnd.addVariant(to, FlatInRecoveryEndVariant.WrongFile)
            FlatInRecoveryEnd.endInRecoveryEnd(to)
        }
        EndOfRecovery.NoAnswer -> {
            FlatInRecoveryEnd.startInRecoveryEnd(to)
            FlatInRecoveryEnd.addVariant(to, FlatInRecoveryEndVariant.NoAnswer)
            FlatInRecoveryEnd.endInRecoveryEnd(to)
        }
        EndOfRecovery.Left -> {
            FlatInRecoveryEnd.startInRecoveryEnd(to)
            FlatInRecoveryEnd.addVariant(to, FlatInRecoveryEndVariant.Left)
            FlatInRecoveryEnd.endInRecoveryEnd(to)
        }
        EndOfRecovery.WasApproved -> {
            FlatInRecoveryEnd.startInRecoveryEnd(to)
            FlatInRecoveryEnd.addVariant(to, FlatInRecoveryEndVariant.WasApproved)
            FlatInRecoveryEnd.endInRecoveryEnd(to)
        }
    }

    fun inRecoveryRefusal(from: RefusalOfRecovery): Int {
        val code = inRecoveryCode(from.code)
        val remedy = from.remedy?.let { text(it) } ?: 0
        FlatInRecoveryRefusal.startInRecoveryRefusal(to)
        FlatInRecoveryRefusal.addCode(to, code)
        FlatInRecoveryRefusal.addRemedy(to, remedy)
        return FlatInRecoveryRefusal.endInRecoveryRefusal(to)
    }

    fun inRecoveryCode(from: CodeOfRecovery): Int = when (from) {
        CodeOfRecovery.CarrierRequired -> {
            FlatInRecoveryCode.startInRecoveryCode(to)
            FlatInRecoveryCode.addVariant(to, FlatInRecoveryCodeVariant.CarrierRequired)
            FlatInRecoveryCode.endInRecoveryCode(to)
        }
        CodeOfRecovery.NotFound -> {
            FlatInRecoveryCode.startInRecoveryCode(to)
            FlatInRecoveryCode.addVariant(to, FlatInRecoveryCodeVariant.NotFound)
            FlatInRecoveryCode.endInRecoveryCode(to)
        }
        CodeOfRecovery.PhoneNotAttested -> {
            FlatInRecoveryCode.startInRecoveryCode(to)
            FlatInRecoveryCode.addVariant(to, FlatInRecoveryCodeVariant.PhoneNotAttested)
            FlatInRecoveryCode.endInRecoveryCode(to)
        }
        CodeOfRecovery.InvalidParams -> {
            FlatInRecoveryCode.startInRecoveryCode(to)
            FlatInRecoveryCode.addVariant(to, FlatInRecoveryCodeVariant.InvalidParams)
            FlatInRecoveryCode.endInRecoveryCode(to)
        }
        CodeOfRecovery.PairingUnavailable -> {
            FlatInRecoveryCode.startInRecoveryCode(to)
            FlatInRecoveryCode.addVariant(to, FlatInRecoveryCodeVariant.PairingUnavailable)
            FlatInRecoveryCode.endInRecoveryCode(to)
        }
        CodeOfRecovery.PhoneNotRegistered -> {
            FlatInRecoveryCode.startInRecoveryCode(to)
            FlatInRecoveryCode.addVariant(to, FlatInRecoveryCodeVariant.PhoneNotRegistered)
            FlatInRecoveryCode.endInRecoveryCode(to)
        }
        CodeOfRecovery.ApprovalKeyUnproven -> {
            FlatInRecoveryCode.startInRecoveryCode(to)
            FlatInRecoveryCode.addVariant(to, FlatInRecoveryCodeVariant.ApprovalKeyUnproven)
            FlatInRecoveryCode.endInRecoveryCode(to)
        }
        CodeOfRecovery.HomeElsewhere -> {
            FlatInRecoveryCode.startInRecoveryCode(to)
            FlatInRecoveryCode.addVariant(to, FlatInRecoveryCodeVariant.HomeElsewhere)
            FlatInRecoveryCode.endInRecoveryCode(to)
        }
        CodeOfRecovery.SetupIncomplete -> {
            FlatInRecoveryCode.startInRecoveryCode(to)
            FlatInRecoveryCode.addVariant(to, FlatInRecoveryCodeVariant.SetupIncomplete)
            FlatInRecoveryCode.endInRecoveryCode(to)
        }
        CodeOfRecovery.ApprovalInvalid -> {
            FlatInRecoveryCode.startInRecoveryCode(to)
            FlatInRecoveryCode.addVariant(to, FlatInRecoveryCodeVariant.ApprovalInvalid)
            FlatInRecoveryCode.endInRecoveryCode(to)
        }
        CodeOfRecovery.RequestUnknown -> {
            FlatInRecoveryCode.startInRecoveryCode(to)
            FlatInRecoveryCode.addVariant(to, FlatInRecoveryCodeVariant.RequestUnknown)
            FlatInRecoveryCode.endInRecoveryCode(to)
        }
        CodeOfRecovery.InProgress -> {
            FlatInRecoveryCode.startInRecoveryCode(to)
            FlatInRecoveryCode.addVariant(to, FlatInRecoveryCodeVariant.InProgress)
            FlatInRecoveryCode.endInRecoveryCode(to)
        }
        CodeOfRecovery.TransportInvalid -> {
            FlatInRecoveryCode.startInRecoveryCode(to)
            FlatInRecoveryCode.addVariant(to, FlatInRecoveryCodeVariant.TransportInvalid)
            FlatInRecoveryCode.endInRecoveryCode(to)
        }
        CodeOfRecovery.ChangeUnfinished -> {
            FlatInRecoveryCode.startInRecoveryCode(to)
            FlatInRecoveryCode.addVariant(to, FlatInRecoveryCodeVariant.ChangeUnfinished)
            FlatInRecoveryCode.endInRecoveryCode(to)
        }
        CodeOfRecovery.NoRecoveryKey -> {
            FlatInRecoveryCode.startInRecoveryCode(to)
            FlatInRecoveryCode.addVariant(to, FlatInRecoveryCodeVariant.NoRecoveryKey)
            FlatInRecoveryCode.endInRecoveryCode(to)
        }
        CodeOfRecovery.KeyChanged -> {
            FlatInRecoveryCode.startInRecoveryCode(to)
            FlatInRecoveryCode.addVariant(to, FlatInRecoveryCodeVariant.KeyChanged)
            FlatInRecoveryCode.endInRecoveryCode(to)
        }
        CodeOfRecovery.KeyUnreadable -> {
            FlatInRecoveryCode.startInRecoveryCode(to)
            FlatInRecoveryCode.addVariant(to, FlatInRecoveryCodeVariant.KeyUnreadable)
            FlatInRecoveryCode.endInRecoveryCode(to)
        }
        CodeOfRecovery.StoreError -> {
            FlatInRecoveryCode.startInRecoveryCode(to)
            FlatInRecoveryCode.addVariant(to, FlatInRecoveryCodeVariant.StoreError)
            FlatInRecoveryCode.endInRecoveryCode(to)
        }
        CodeOfRecovery.NoAnswerInTime -> {
            FlatInRecoveryCode.startInRecoveryCode(to)
            FlatInRecoveryCode.addVariant(to, FlatInRecoveryCodeVariant.NoAnswerInTime)
            FlatInRecoveryCode.endInRecoveryCode(to)
        }
        CodeOfRecovery.ProviderUnavailable -> {
            FlatInRecoveryCode.startInRecoveryCode(to)
            FlatInRecoveryCode.addVariant(to, FlatInRecoveryCodeVariant.ProviderUnavailable)
            FlatInRecoveryCode.endInRecoveryCode(to)
        }
        CodeOfRecovery.Warming -> {
            FlatInRecoveryCode.startInRecoveryCode(to)
            FlatInRecoveryCode.addVariant(to, FlatInRecoveryCodeVariant.Warming)
            FlatInRecoveryCode.endInRecoveryCode(to)
        }
        CodeOfRecovery.Reloading -> {
            FlatInRecoveryCode.startInRecoveryCode(to)
            FlatInRecoveryCode.addVariant(to, FlatInRecoveryCodeVariant.Reloading)
            FlatInRecoveryCode.endInRecoveryCode(to)
        }
        CodeOfRecovery.TargetUnavailable -> {
            FlatInRecoveryCode.startInRecoveryCode(to)
            FlatInRecoveryCode.addVariant(to, FlatInRecoveryCodeVariant.TargetUnavailable)
            FlatInRecoveryCode.endInRecoveryCode(to)
        }
        is CodeOfRecovery.Other -> {
            val word = text(from.word)
            FlatInRecoveryCode.startInRecoveryCode(to)
            FlatInRecoveryCode.addVariant(to, FlatInRecoveryCodeVariant.Other)
            FlatInRecoveryCode.addWord(to, word)
            FlatInRecoveryCode.endInRecoveryCode(to)
        }
    }

    fun inRecoveryMake(from: MakeOfRecovery): Int = when (from) {
        MakeOfRecovery.Works -> {
            FlatInRecoveryMake.startInRecoveryMake(to)
            FlatInRecoveryMake.addVariant(to, FlatInRecoveryMakeVariant.Works)
            FlatInRecoveryMake.endInRecoveryMake(to)
        }
        is MakeOfRecovery.Not -> {
            val why = inRecoveryNoMake(from.why)
            FlatInRecoveryMake.startInRecoveryMake(to)
            FlatInRecoveryMake.addVariant(to, FlatInRecoveryMakeVariant.Not)
            FlatInRecoveryMake.addWhy(to, why)
            FlatInRecoveryMake.endInRecoveryMake(to)
        }
        MakeOfRecovery.Past -> {
            FlatInRecoveryMake.startInRecoveryMake(to)
            FlatInRecoveryMake.addVariant(to, FlatInRecoveryMakeVariant.Past)
            FlatInRecoveryMake.endInRecoveryMake(to)
        }
    }

    fun inRecoveryNoMake(from: NoMakeOfRecovery): Int = when (from) {
        NoMakeOfRecovery.CannotBeRead -> {
            FlatInRecoveryNoMake.startInRecoveryNoMake(to)
            FlatInRecoveryNoMake.addVariant(to, FlatInRecoveryNoMakeVariant.CannotBeRead)
            FlatInRecoveryNoMake.endInRecoveryNoMake(to)
        }
        is NoMakeOfRecovery.Over -> {
            FlatInRecoveryNoMake.startInRecoveryNoMake(to)
            FlatInRecoveryNoMake.addVariant(to, FlatInRecoveryNoMakeVariant.Over)
            FlatInRecoveryNoMake.addClock(to, from.clock.ordinal)
            FlatInRecoveryNoMake.endInRecoveryNoMake(to)
        }
        NoMakeOfRecovery.MayBeDeclined -> {
            FlatInRecoveryNoMake.startInRecoveryNoMake(to)
            FlatInRecoveryNoMake.addVariant(to, FlatInRecoveryNoMakeVariant.MayBeDeclined)
            FlatInRecoveryNoMake.endInRecoveryNoMake(to)
        }
        NoMakeOfRecovery.NoPasskeys -> {
            FlatInRecoveryNoMake.startInRecoveryNoMake(to)
            FlatInRecoveryNoMake.addVariant(to, FlatInRecoveryNoMakeVariant.NoPasskeys)
            FlatInRecoveryNoMake.endInRecoveryNoMake(to)
        }
        is NoMakeOfRecovery.NotHere -> {
            val why = all.approval.inApprovalNotHere(from.why)
            FlatInRecoveryNoMake.startInRecoveryNoMake(to)
            FlatInRecoveryNoMake.addVariant(to, FlatInRecoveryNoMakeVariant.NotHere)
            FlatInRecoveryNoMake.addWhy(to, why)
            FlatInRecoveryNoMake.endInRecoveryNoMake(to)
        }
    }

    fun inRecoveryLine(from: LineOfRecovery): Int = when (from) {
        LineOfRecovery.PasskeyFailed -> {
            FlatInRecoveryLine.startInRecoveryLine(to)
            FlatInRecoveryLine.addVariant(to, FlatInRecoveryLineVariant.PasskeyFailed)
            FlatInRecoveryLine.endInRecoveryLine(to)
        }
        LineOfRecovery.CouldNotLock -> {
            FlatInRecoveryLine.startInRecoveryLine(to)
            FlatInRecoveryLine.addVariant(to, FlatInRecoveryLineVariant.CouldNotLock)
            FlatInRecoveryLine.endInRecoveryLine(to)
        }
        LineOfRecovery.NotApproved -> {
            FlatInRecoveryLine.startInRecoveryLine(to)
            FlatInRecoveryLine.addVariant(to, FlatInRecoveryLineVariant.NotApproved)
            FlatInRecoveryLine.endInRecoveryLine(to)
        }
        is LineOfRecovery.NoCheck -> {
            FlatInRecoveryLine.startInRecoveryLine(to)
            FlatInRecoveryLine.addVariant(to, FlatInRecoveryLineVariant.NoCheck)
            FlatInRecoveryLine.addWhy(to, from.why.ordinal)
            FlatInRecoveryLine.endInRecoveryLine(to)
        }
        LineOfRecovery.WrongSignature -> {
            FlatInRecoveryLine.startInRecoveryLine(to)
            FlatInRecoveryLine.addVariant(to, FlatInRecoveryLineVariant.WrongSignature)
            FlatInRecoveryLine.endInRecoveryLine(to)
        }
        LineOfRecovery.NotStored -> {
            FlatInRecoveryLine.startInRecoveryLine(to)
            FlatInRecoveryLine.addVariant(to, FlatInRecoveryLineVariant.NotStored)
            FlatInRecoveryLine.endInRecoveryLine(to)
        }
        is LineOfRecovery.NoFileYet -> {
            val refusal = from.refusal?.let { inRecoveryRefusal(it) } ?: 0
            FlatInRecoveryLine.startInRecoveryLine(to)
            FlatInRecoveryLine.addVariant(to, FlatInRecoveryLineVariant.NoFileYet)
            FlatInRecoveryLine.addRefusal(to, refusal)
            FlatInRecoveryLine.endInRecoveryLine(to)
        }
        LineOfRecovery.NotDeclined -> {
            FlatInRecoveryLine.startInRecoveryLine(to)
            FlatInRecoveryLine.addVariant(to, FlatInRecoveryLineVariant.NotDeclined)
            FlatInRecoveryLine.endInRecoveryLine(to)
        }
    }

    fun inRecoveryOpeningPage(from: OpeningPageOfRecovery): Int = when (from) {
        is OpeningPageOfRecovery.Start -> {
            val trouble = from.trouble?.let { inRecoveryTrouble(it) } ?: 0
            FlatInRecoveryOpeningPage.startInRecoveryOpeningPage(to)
            FlatInRecoveryOpeningPage.addVariant(to, FlatInRecoveryOpeningPageVariant.Start)
            FlatInRecoveryOpeningPage.addTrouble(to, trouble)
            FlatInRecoveryOpeningPage.addIsBusy(to, from.isBusy)
            FlatInRecoveryOpeningPage.endInRecoveryOpeningPage(to)
        }
        is OpeningPageOfRecovery.Words -> {
            val words = bytes(from.words.bytes)
            val shortKey = text(from.shortKey)
            FlatInRecoveryOpeningPage.startInRecoveryOpeningPage(to)
            FlatInRecoveryOpeningPage.addVariant(to, FlatInRecoveryOpeningPageVariant.Words)
            FlatInRecoveryOpeningPage.addWords(to, words)
            FlatInRecoveryOpeningPage.addShortKey(to, shortKey)
            FlatInRecoveryOpeningPage.endInRecoveryOpeningPage(to)
        }
    }

    fun inRecoveryTrouble(from: TroubleOfRecovery): Int = when (from) {
        TroubleOfRecovery.NotAFile -> {
            FlatInRecoveryTrouble.startInRecoveryTrouble(to)
            FlatInRecoveryTrouble.addVariant(to, FlatInRecoveryTroubleVariant.NotAFile)
            FlatInRecoveryTrouble.endInRecoveryTrouble(to)
        }
        is TroubleOfRecovery.NotOpened -> {
            FlatInRecoveryTrouble.startInRecoveryTrouble(to)
            FlatInRecoveryTrouble.addVariant(to, FlatInRecoveryTroubleVariant.NotOpened)
            FlatInRecoveryTrouble.addNotOpened(to, from.notOpened.ordinal)
            FlatInRecoveryTrouble.endInRecoveryTrouble(to)
        }
    }
}

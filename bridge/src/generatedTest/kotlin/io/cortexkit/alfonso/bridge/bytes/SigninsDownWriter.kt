// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InSigninsAccess as FlatInSigninsAccess
import io.cortexkit.alfonso.bridge.flat.InSigninsAccessPage as FlatInSigninsAccessPage
import io.cortexkit.alfonso.bridge.flat.InSigninsAction as FlatInSigninsAction
import io.cortexkit.alfonso.bridge.flat.InSigninsActionVariant as FlatInSigninsActionVariant
import io.cortexkit.alfonso.bridge.flat.InSigninsAllowance as FlatInSigninsAllowance
import io.cortexkit.alfonso.bridge.flat.InSigninsChangeState as FlatInSigninsChangeState
import io.cortexkit.alfonso.bridge.flat.InSigninsChangeStateVariant as FlatInSigninsChangeStateVariant
import io.cortexkit.alfonso.bridge.flat.InSigninsChanging as FlatInSigninsChanging
import io.cortexkit.alfonso.bridge.flat.InSigninsComputerName as FlatInSigninsComputerName
import io.cortexkit.alfonso.bridge.flat.InSigninsCostChoice as FlatInSigninsCostChoice
import io.cortexkit.alfonso.bridge.flat.InSigninsDetails as FlatInSigninsDetails
import io.cortexkit.alfonso.bridge.flat.InSigninsGroup as FlatInSigninsGroup
import io.cortexkit.alfonso.bridge.flat.InSigninsHome as FlatInSigninsHome
import io.cortexkit.alfonso.bridge.flat.InSigninsKeptOn as FlatInSigninsKeptOn
import io.cortexkit.alfonso.bridge.flat.InSigninsLine as FlatInSigninsLine
import io.cortexkit.alfonso.bridge.flat.InSigninsNotDone as FlatInSigninsNotDone
import io.cortexkit.alfonso.bridge.flat.InSigninsNotDoneVariant as FlatInSigninsNotDoneVariant
import io.cortexkit.alfonso.bridge.flat.InSigninsNote as FlatInSigninsNote
import io.cortexkit.alfonso.bridge.flat.InSigninsNoteVariant as FlatInSigninsNoteVariant
import io.cortexkit.alfonso.bridge.flat.InSigninsPage as FlatInSigninsPage
import io.cortexkit.alfonso.bridge.flat.InSigninsPlace as FlatInSigninsPlace
import io.cortexkit.alfonso.bridge.flat.InSigninsPlan as FlatInSigninsPlan
import io.cortexkit.alfonso.bridge.flat.InSigninsPlanChoice as FlatInSigninsPlanChoice
import io.cortexkit.alfonso.bridge.flat.InSigninsPrice as FlatInSigninsPrice
import io.cortexkit.alfonso.bridge.flat.InSigninsRow as FlatInSigninsRow
import io.cortexkit.alfonso.bridge.flat.InSigninsSeen as FlatInSigninsSeen
import io.cortexkit.alfonso.bridge.flat.InSigninsSheet as FlatInSigninsSheet
import io.cortexkit.alfonso.bridge.flat.InSigninsSheetShows as FlatInSigninsSheetShows
import io.cortexkit.alfonso.bridge.flat.InSigninsSheetShowsVariant as FlatInSigninsSheetShowsVariant
import io.cortexkit.alfonso.bridge.flat.InSigninsShownCost as FlatInSigninsShownCost
import io.cortexkit.alfonso.bridge.flat.InSigninsShows as FlatInSigninsShows
import io.cortexkit.alfonso.bridge.flat.InSigninsShowsVariant as FlatInSigninsShowsVariant
import io.cortexkit.alfonso.bridge.flat.InSigninsSignInPage as FlatInSigninsSignInPage
import io.cortexkit.alfonso.bridge.flat.InSigninsStanding as FlatInSigninsStanding
import io.cortexkit.alfonso.bridge.flat.InSigninsStandingVariant as FlatInSigninsStandingVariant
import io.cortexkit.alfonso.bridge.flat.InSigninsVersionChoice as FlatInSigninsVersionChoice
import io.cortexkit.alfonso.bridge.flat.InSigninsWhat as FlatInSigninsWhat
import io.cortexkit.alfonso.bridge.flat.InSigninsWhatVariant as FlatInSigninsWhatVariant
import io.cortexkit.alfonso.bridge.signins.Access as AccessOfSignins
import io.cortexkit.alfonso.bridge.signins.AccessPage as AccessPageOfSignins
import io.cortexkit.alfonso.bridge.signins.Action as ActionOfSignins
import io.cortexkit.alfonso.bridge.signins.Allowance as AllowanceOfSignins
import io.cortexkit.alfonso.bridge.signins.ChangeState as ChangeStateOfSignins
import io.cortexkit.alfonso.bridge.signins.Changing as ChangingOfSignins
import io.cortexkit.alfonso.bridge.signins.ComputerName as ComputerNameOfSignins
import io.cortexkit.alfonso.bridge.signins.CostChoice as CostChoiceOfSignins
import io.cortexkit.alfonso.bridge.signins.Details as DetailsOfSignins
import io.cortexkit.alfonso.bridge.signins.Group as GroupOfSignins
import io.cortexkit.alfonso.bridge.signins.Home as HomeOfSignins
import io.cortexkit.alfonso.bridge.signins.KeptOn as KeptOnOfSignins
import io.cortexkit.alfonso.bridge.signins.Line as LineOfSignins
import io.cortexkit.alfonso.bridge.signins.NotDone as NotDoneOfSignins
import io.cortexkit.alfonso.bridge.signins.Note as NoteOfSignins
import io.cortexkit.alfonso.bridge.signins.Page as PageOfSignins
import io.cortexkit.alfonso.bridge.signins.Place as PlaceOfSignins
import io.cortexkit.alfonso.bridge.signins.Plan as PlanOfSignins
import io.cortexkit.alfonso.bridge.signins.PlanChoice as PlanChoiceOfSignins
import io.cortexkit.alfonso.bridge.signins.Price as PriceOfSignins
import io.cortexkit.alfonso.bridge.signins.Row as RowOfSignins
import io.cortexkit.alfonso.bridge.signins.Seen as SeenOfSignins
import io.cortexkit.alfonso.bridge.signins.Sheet as SheetOfSignins
import io.cortexkit.alfonso.bridge.signins.SheetShows as SheetShowsOfSignins
import io.cortexkit.alfonso.bridge.signins.ShownCost as ShownCostOfSignins
import io.cortexkit.alfonso.bridge.signins.Shows as ShowsOfSignins
import io.cortexkit.alfonso.bridge.signins.SignInPage as SignInPageOfSignins
import io.cortexkit.alfonso.bridge.signins.Standing as StandingOfSignins
import io.cortexkit.alfonso.bridge.signins.VersionChoice as VersionChoiceOfSignins
import io.cortexkit.alfonso.bridge.signins.What as WhatOfSignins

/** Each function puts one value into the buffer and returns its place there. */
internal class SigninsDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inSigninsPlace(from: PlaceOfSignins): Int {
        val computer = text(from.computer.text)
        val id = text(from.id)
        FlatInSigninsPlace.startInSigninsPlace(to)
        FlatInSigninsPlace.addComputer(to, computer)
        FlatInSigninsPlace.addId(to, id)
        FlatInSigninsPlace.addNth(to, from.nth)
        return FlatInSigninsPlace.endInSigninsPlace(to)
    }

    fun inSigninsPage(from: PageOfSignins): Int {
        val groups = places(from.groups) { inSigninsGroup(it) }
        val notes = places(from.notes) { inSigninsNote(it) }
        FlatInSigninsPage.startInSigninsPage(to)
        FlatInSigninsPage.addGroups(to, groups)
        from.checkedAt?.let { present { FlatInSigninsPage.addCheckedAt(to, it) } }
        from.changesAt?.let { present { FlatInSigninsPage.addChangesAt(to, it) } }
        FlatInSigninsPage.addNotes(to, notes)
        FlatInSigninsPage.addIsReading(to, from.isReading)
        FlatInSigninsPage.addNothing(to, from.nothing)
        return FlatInSigninsPage.endInSigninsPage(to)
    }

    fun inSigninsGroup(from: GroupOfSignins): Int {
        val rows = places(from.rows) { inSigninsRow(it) }
        FlatInSigninsGroup.startInSigninsGroup(to)
        FlatInSigninsGroup.addKind(to, from.kind.ordinal)
        FlatInSigninsGroup.addRows(to, rows)
        return FlatInSigninsGroup.endInSigninsGroup(to)
    }

    fun inSigninsRow(from: RowOfSignins): Int {
        val place = inSigninsPlace(from.place)
        val names = places(from.names) { text(it) }
        val provider = from.provider?.let { text(it) } ?: 0
        val standing = inSigninsStanding(from.standing)
        val plan = from.plan?.let { inSigninsPlan(it) } ?: 0
        val lines = places(from.lines) { inSigninsLine(it) }
        FlatInSigninsRow.startInSigninsRow(to)
        FlatInSigninsRow.addPlace(to, place)
        FlatInSigninsRow.addNames(to, names)
        FlatInSigninsRow.addProvider(to, provider)
        FlatInSigninsRow.addStanding(to, standing)
        FlatInSigninsRow.addPlan(to, plan)
        FlatInSigninsRow.addLines(to, lines)
        return FlatInSigninsRow.endInSigninsRow(to)
    }

    fun inSigninsStanding(from: StandingOfSignins): Int = when (from) {
        is StandingOfSignins.Moving -> {
            val itsTo = from.to?.let { all.merge.memberComputer(it) } ?: 0
            FlatInSigninsStanding.startInSigninsStanding(to)
            FlatInSigninsStanding.addVariant(to, FlatInSigninsStandingVariant.Moving)
            FlatInSigninsStanding.addTo(to, itsTo)
            from.sinceMs?.let { present { FlatInSigninsStanding.addSinceMs(to, it) } }
            FlatInSigninsStanding.endInSigninsStanding(to)
        }
        StandingOfSignins.Works -> {
            FlatInSigninsStanding.startInSigninsStanding(to)
            FlatInSigninsStanding.addVariant(to, FlatInSigninsStandingVariant.Works)
            FlatInSigninsStanding.endInSigninsStanding(to)
        }
        StandingOfSignins.SignedOut -> {
            FlatInSigninsStanding.startInSigninsStanding(to)
            FlatInSigninsStanding.addVariant(to, FlatInSigninsStandingVariant.SignedOut)
            FlatInSigninsStanding.endInSigninsStanding(to)
        }
        is StandingOfSignins.Condition -> {
            val provider = text(from.provider)
            FlatInSigninsStanding.startInSigninsStanding(to)
            FlatInSigninsStanding.addVariant(to, FlatInSigninsStandingVariant.Condition)
            FlatInSigninsStanding.addReason(to, from.reason.ordinal)
            FlatInSigninsStanding.addProvider(to, provider)
            FlatInSigninsStanding.endInSigninsStanding(to)
        }
        StandingOfSignins.Unknown -> {
            FlatInSigninsStanding.startInSigninsStanding(to)
            FlatInSigninsStanding.addVariant(to, FlatInSigninsStandingVariant.Unknown)
            FlatInSigninsStanding.endInSigninsStanding(to)
        }
        StandingOfSignins.KeyRefused -> {
            FlatInSigninsStanding.startInSigninsStanding(to)
            FlatInSigninsStanding.addVariant(to, FlatInSigninsStandingVariant.KeyRefused)
            FlatInSigninsStanding.endInSigninsStanding(to)
        }
        StandingOfSignins.NeedsSignIn -> {
            FlatInSigninsStanding.startInSigninsStanding(to)
            FlatInSigninsStanding.addVariant(to, FlatInSigninsStandingVariant.NeedsSignIn)
            FlatInSigninsStanding.endInSigninsStanding(to)
        }
        StandingOfSignins.Damaged -> {
            FlatInSigninsStanding.startInSigninsStanding(to)
            FlatInSigninsStanding.addVariant(to, FlatInSigninsStandingVariant.Damaged)
            FlatInSigninsStanding.endInSigninsStanding(to)
        }
    }

    fun inSigninsPlan(from: PlanOfSignins): Int {
        val name = text(from.name)
        FlatInSigninsPlan.startInSigninsPlan(to)
        FlatInSigninsPlan.addName(to, name)
        FlatInSigninsPlan.addByPerson(to, from.byPerson)
        return FlatInSigninsPlan.endInSigninsPlan(to)
    }

    fun inSigninsLine(from: LineOfSignins): Int {
        val place = inSigninsPlace(from.place)
        val computer = inSigninsComputerName(from.computer)
        val what = inSigninsWhat(from.what)
        val standing = inSigninsStanding(from.standing)
        val plan = from.plan?.let { inSigninsPlan(it) } ?: 0
        val change = from.change?.let { inSigninsChanging(it) } ?: 0
        FlatInSigninsLine.startInSigninsLine(to)
        FlatInSigninsLine.addPlace(to, place)
        FlatInSigninsLine.addComputer(to, computer)
        FlatInSigninsLine.addOnlyHere(to, from.onlyHere)
        FlatInSigninsLine.addWhat(to, what)
        FlatInSigninsLine.addStanding(to, standing)
        from.fix?.let { present { FlatInSigninsLine.addFix(to, it.ordinal) } }
        FlatInSigninsLine.addPlan(to, plan)
        FlatInSigninsLine.addChange(to, change)
        return FlatInSigninsLine.endInSigninsLine(to)
    }

    fun inSigninsComputerName(from: ComputerNameOfSignins): Int {
        val key = text(from.key.text)
        val name = text(from.name)
        val mark = from.mark?.let { text(it) } ?: 0
        FlatInSigninsComputerName.startInSigninsComputerName(to)
        FlatInSigninsComputerName.addKey(to, key)
        FlatInSigninsComputerName.addName(to, name)
        FlatInSigninsComputerName.addMark(to, mark)
        return FlatInSigninsComputerName.endInSigninsComputerName(to)
    }

    fun inSigninsWhat(from: WhatOfSignins): Int = when (from) {
        is WhatOfSignins.Account -> {
            val label = from.label?.let { text(it) } ?: 0
            FlatInSigninsWhat.startInSigninsWhat(to)
            FlatInSigninsWhat.addVariant(to, FlatInSigninsWhatVariant.Account)
            FlatInSigninsWhat.addLabel(to, label)
            FlatInSigninsWhat.endInSigninsWhat(to)
        }
        is WhatOfSignins.Key -> {
            val label = from.label?.let { text(it) } ?: 0
            FlatInSigninsWhat.startInSigninsWhat(to)
            FlatInSigninsWhat.addVariant(to, FlatInSigninsWhatVariant.Key)
            FlatInSigninsWhat.addLabel(to, label)
            from.addedAt?.let { present { FlatInSigninsWhat.addAddedAt(to, it) } }
            FlatInSigninsWhat.endInSigninsWhat(to)
        }
        is WhatOfSignins.Other -> {
            val label = from.label?.let { text(it) } ?: 0
            FlatInSigninsWhat.startInSigninsWhat(to)
            FlatInSigninsWhat.addVariant(to, FlatInSigninsWhatVariant.Other)
            FlatInSigninsWhat.addLabel(to, label)
            FlatInSigninsWhat.endInSigninsWhat(to)
        }
        is WhatOfSignins.Copy -> {
            val home = inSigninsHome(from.home)
            FlatInSigninsWhat.startInSigninsWhat(to)
            FlatInSigninsWhat.addVariant(to, FlatInSigninsWhatVariant.Copy)
            FlatInSigninsWhat.addHome(to, home)
            FlatInSigninsWhat.addCheck(to, from.check.ordinal)
            FlatInSigninsWhat.endInSigninsWhat(to)
        }
    }

    fun inSigninsHome(from: HomeOfSignins): Int {
        val computer = from.computer?.let { inSigninsComputerName(it) } ?: 0
        val place = from.place?.let { inSigninsPlace(it) } ?: 0
        FlatInSigninsHome.startInSigninsHome(to)
        FlatInSigninsHome.addComputer(to, computer)
        FlatInSigninsHome.addPlace(to, place)
        return FlatInSigninsHome.endInSigninsHome(to)
    }

    fun inSigninsChanging(from: ChangingOfSignins): Int {
        val state = inSigninsChangeState(from.state)
        FlatInSigninsChanging.startInSigninsChanging(to)
        FlatInSigninsChanging.addKind(to, from.kind.ordinal)
        FlatInSigninsChanging.addState(to, state)
        return FlatInSigninsChanging.endInSigninsChanging(to)
    }

    fun inSigninsChangeState(from: ChangeStateOfSignins): Int = when (from) {
        ChangeStateOfSignins.CheckingPrices -> {
            FlatInSigninsChangeState.startInSigninsChangeState(to)
            FlatInSigninsChangeState.addVariant(to, FlatInSigninsChangeStateVariant.CheckingPrices)
            FlatInSigninsChangeState.endInSigninsChangeState(to)
        }
        is ChangeStateOfSignins.UnderWay -> {
            FlatInSigninsChangeState.startInSigninsChangeState(to)
            FlatInSigninsChangeState.addVariant(to, FlatInSigninsChangeStateVariant.UnderWay)
            FlatInSigninsChangeState.addWaitsForPerson(to, from.waitsForPerson)
            FlatInSigninsChangeState.endInSigninsChangeState(to)
        }
        ChangeStateOfSignins.Done -> {
            FlatInSigninsChangeState.startInSigninsChangeState(to)
            FlatInSigninsChangeState.addVariant(to, FlatInSigninsChangeStateVariant.Done)
            FlatInSigninsChangeState.endInSigninsChangeState(to)
        }
        ChangeStateOfSignins.NotKnown -> {
            FlatInSigninsChangeState.startInSigninsChangeState(to)
            FlatInSigninsChangeState.addVariant(to, FlatInSigninsChangeStateVariant.NotKnown)
            FlatInSigninsChangeState.endInSigninsChangeState(to)
        }
        ChangeStateOfSignins.Happened -> {
            FlatInSigninsChangeState.startInSigninsChangeState(to)
            FlatInSigninsChangeState.addVariant(to, FlatInSigninsChangeStateVariant.Happened)
            FlatInSigninsChangeState.endInSigninsChangeState(to)
        }
        ChangeStateOfSignins.DidNotHappen -> {
            FlatInSigninsChangeState.startInSigninsChangeState(to)
            FlatInSigninsChangeState.addVariant(to, FlatInSigninsChangeStateVariant.DidNotHappen)
            FlatInSigninsChangeState.endInSigninsChangeState(to)
        }
        is ChangeStateOfSignins.NotDone -> {
            val notDone = inSigninsNotDone(from.notDone)
            FlatInSigninsChangeState.startInSigninsChangeState(to)
            FlatInSigninsChangeState.addVariant(to, FlatInSigninsChangeStateVariant.NotDone)
            FlatInSigninsChangeState.addNotDone(to, notDone)
            FlatInSigninsChangeState.endInSigninsChangeState(to)
        }
    }

    fun inSigninsNotDone(from: NotDoneOfSignins): Int = when (from) {
        NotDoneOfSignins.Declined -> {
            FlatInSigninsNotDone.startInSigninsNotDone(to)
            FlatInSigninsNotDone.addVariant(to, FlatInSigninsNotDoneVariant.Declined)
            FlatInSigninsNotDone.endInSigninsNotDone(to)
        }
        NotDoneOfSignins.NotAnswered -> {
            FlatInSigninsNotDone.startInSigninsNotDone(to)
            FlatInSigninsNotDone.addVariant(to, FlatInSigninsNotDoneVariant.NotAnswered)
            FlatInSigninsNotDone.endInSigninsNotDone(to)
        }
        NotDoneOfSignins.RowChanged -> {
            FlatInSigninsNotDone.startInSigninsNotDone(to)
            FlatInSigninsNotDone.addVariant(to, FlatInSigninsNotDoneVariant.RowChanged)
            FlatInSigninsNotDone.endInSigninsNotDone(to)
        }
        NotDoneOfSignins.Gone -> {
            FlatInSigninsNotDone.startInSigninsNotDone(to)
            FlatInSigninsNotDone.addVariant(to, FlatInSigninsNotDoneVariant.Gone)
            FlatInSigninsNotDone.endInSigninsNotDone(to)
        }
        is NotDoneOfSignins.HomeElsewhere -> {
            val home = inSigninsHome(from.home)
            FlatInSigninsNotDone.startInSigninsNotDone(to)
            FlatInSigninsNotDone.addVariant(to, FlatInSigninsNotDoneVariant.HomeElsewhere)
            FlatInSigninsNotDone.addHome(to, home)
            FlatInSigninsNotDone.endInSigninsNotDone(to)
        }
        NotDoneOfSignins.ChooseVersionFirst -> {
            FlatInSigninsNotDone.startInSigninsNotDone(to)
            FlatInSigninsNotDone.addVariant(to, FlatInSigninsNotDoneVariant.ChooseVersionFirst)
            FlatInSigninsNotDone.endInSigninsNotDone(to)
        }
        NotDoneOfSignins.SyncNotReady -> {
            FlatInSigninsNotDone.startInSigninsNotDone(to)
            FlatInSigninsNotDone.addVariant(to, FlatInSigninsNotDoneVariant.SyncNotReady)
            FlatInSigninsNotDone.endInSigninsNotDone(to)
        }
        is NotDoneOfSignins.SyncDisabled -> {
            val message = from.message?.let { text(it) } ?: 0
            FlatInSigninsNotDone.startInSigninsNotDone(to)
            FlatInSigninsNotDone.addVariant(to, FlatInSigninsNotDoneVariant.SyncDisabled)
            FlatInSigninsNotDone.addMessage(to, message)
            FlatInSigninsNotDone.endInSigninsNotDone(to)
        }
        NotDoneOfSignins.ComputerTooOld -> {
            FlatInSigninsNotDone.startInSigninsNotDone(to)
            FlatInSigninsNotDone.addVariant(to, FlatInSigninsNotDoneVariant.ComputerTooOld)
            FlatInSigninsNotDone.endInSigninsNotDone(to)
        }
        NotDoneOfSignins.NeverShared -> {
            FlatInSigninsNotDone.startInSigninsNotDone(to)
            FlatInSigninsNotDone.addVariant(to, FlatInSigninsNotDoneVariant.NeverShared)
            FlatInSigninsNotDone.endInSigninsNotDone(to)
        }
        NotDoneOfSignins.PairingNotRead -> {
            FlatInSigninsNotDone.startInSigninsNotDone(to)
            FlatInSigninsNotDone.addVariant(to, FlatInSigninsNotDoneVariant.PairingNotRead)
            FlatInSigninsNotDone.endInSigninsNotDone(to)
        }
        NotDoneOfSignins.PhoneNotListed -> {
            FlatInSigninsNotDone.startInSigninsNotDone(to)
            FlatInSigninsNotDone.addVariant(to, FlatInSigninsNotDoneVariant.PhoneNotListed)
            FlatInSigninsNotDone.endInSigninsNotDone(to)
        }
        NotDoneOfSignins.PhoneNotAccepted -> {
            FlatInSigninsNotDone.startInSigninsNotDone(to)
            FlatInSigninsNotDone.addVariant(to, FlatInSigninsNotDoneVariant.PhoneNotAccepted)
            FlatInSigninsNotDone.endInSigninsNotDone(to)
        }
        NotDoneOfSignins.PhoneAccessOff -> {
            FlatInSigninsNotDone.startInSigninsNotDone(to)
            FlatInSigninsNotDone.addVariant(to, FlatInSigninsNotDoneVariant.PhoneAccessOff)
            FlatInSigninsNotDone.endInSigninsNotDone(to)
        }
        NotDoneOfSignins.NotAccepted -> {
            FlatInSigninsNotDone.startInSigninsNotDone(to)
            FlatInSigninsNotDone.addVariant(to, FlatInSigninsNotDoneVariant.NotAccepted)
            FlatInSigninsNotDone.endInSigninsNotDone(to)
        }
        NotDoneOfSignins.StoreFailed -> {
            FlatInSigninsNotDone.startInSigninsNotDone(to)
            FlatInSigninsNotDone.addVariant(to, FlatInSigninsNotDoneVariant.StoreFailed)
            FlatInSigninsNotDone.endInSigninsNotDone(to)
        }
        NotDoneOfSignins.SignInFirst -> {
            FlatInSigninsNotDone.startInSigninsNotDone(to)
            FlatInSigninsNotDone.addVariant(to, FlatInSigninsNotDoneVariant.SignInFirst)
            FlatInSigninsNotDone.endInSigninsNotDone(to)
        }
        NotDoneOfSignins.NotReached -> {
            FlatInSigninsNotDone.startInSigninsNotDone(to)
            FlatInSigninsNotDone.addVariant(to, FlatInSigninsNotDoneVariant.NotReached)
            FlatInSigninsNotDone.endInSigninsNotDone(to)
        }
        NotDoneOfSignins.PricesChanged -> {
            FlatInSigninsNotDone.startInSigninsNotDone(to)
            FlatInSigninsNotDone.addVariant(to, FlatInSigninsNotDoneVariant.PricesChanged)
            FlatInSigninsNotDone.endInSigninsNotDone(to)
        }
        NotDoneOfSignins.PricesNotChecked -> {
            FlatInSigninsNotDone.startInSigninsNotDone(to)
            FlatInSigninsNotDone.addVariant(to, FlatInSigninsNotDoneVariant.PricesNotChecked)
            FlatInSigninsNotDone.endInSigninsNotDone(to)
        }
        NotDoneOfSignins.PricesWithdrawn -> {
            FlatInSigninsNotDone.startInSigninsNotDone(to)
            FlatInSigninsNotDone.addVariant(to, FlatInSigninsNotDoneVariant.PricesWithdrawn)
            FlatInSigninsNotDone.endInSigninsNotDone(to)
        }
        is NotDoneOfSignins.Refused -> {
            val code = from.code?.let { text(it) } ?: 0
            FlatInSigninsNotDone.startInSigninsNotDone(to)
            FlatInSigninsNotDone.addVariant(to, FlatInSigninsNotDoneVariant.Refused)
            FlatInSigninsNotDone.addCode(to, code)
            FlatInSigninsNotDone.endInSigninsNotDone(to)
        }
    }

    fun inSigninsNote(from: NoteOfSignins): Int = when (from) {
        is NoteOfSignins.NotYetRead -> {
            val computerName = inSigninsComputerName(from.computerName)
            FlatInSigninsNote.startInSigninsNote(to)
            FlatInSigninsNote.addVariant(to, FlatInSigninsNoteVariant.NotYetRead)
            FlatInSigninsNote.addComputerName(to, computerName)
            FlatInSigninsNote.endInSigninsNote(to)
        }
        is NoteOfSignins.Silent -> {
            val computer = inSigninsComputerName(from.computer)
            FlatInSigninsNote.startInSigninsNote(to)
            FlatInSigninsNote.addVariant(to, FlatInSigninsNoteVariant.Silent)
            FlatInSigninsNote.addComputer(to, computer)
            from.since?.let { present { FlatInSigninsNote.addSince(to, it) } }
            FlatInSigninsNote.endInSigninsNote(to)
        }
        is NoteOfSignins.CantRead -> {
            val computer = inSigninsComputerName(from.computer)
            FlatInSigninsNote.startInSigninsNote(to)
            FlatInSigninsNote.addVariant(to, FlatInSigninsNoteVariant.CantRead)
            FlatInSigninsNote.addComputer(to, computer)
            from.since?.let { present { FlatInSigninsNote.addSince(to, it) } }
            FlatInSigninsNote.endInSigninsNote(to)
        }
        is NoteOfSignins.PhoneAccessOff -> {
            val computerName = inSigninsComputerName(from.computerName)
            FlatInSigninsNote.startInSigninsNote(to)
            FlatInSigninsNote.addVariant(to, FlatInSigninsNoteVariant.PhoneAccessOff)
            FlatInSigninsNote.addComputerName(to, computerName)
            FlatInSigninsNote.endInSigninsNote(to)
        }
        is NoteOfSignins.NotOffered -> {
            val computerName = inSigninsComputerName(from.computerName)
            FlatInSigninsNote.startInSigninsNote(to)
            FlatInSigninsNote.addVariant(to, FlatInSigninsNoteVariant.NotOffered)
            FlatInSigninsNote.addComputerName(to, computerName)
            FlatInSigninsNote.endInSigninsNote(to)
        }
        is NoteOfSignins.RowsUnreadable -> {
            val computer = inSigninsComputerName(from.computer)
            FlatInSigninsNote.startInSigninsNote(to)
            FlatInSigninsNote.addVariant(to, FlatInSigninsNoteVariant.RowsUnreadable)
            FlatInSigninsNote.addComputer(to, computer)
            FlatInSigninsNote.addCount(to, from.count)
            FlatInSigninsNote.endInSigninsNote(to)
        }
    }

    fun inSigninsSignInPage(from: SignInPageOfSignins): Int {
        val place = inSigninsPlace(from.place)
        val computer = from.computer?.let { inSigninsComputerName(it) } ?: 0
        val shows = inSigninsShows(from.shows)
        val change = from.change?.let { inSigninsChanging(it) } ?: 0
        val notes = places(from.notes) { inSigninsNote(it) }
        FlatInSigninsSignInPage.startInSigninsSignInPage(to)
        FlatInSigninsSignInPage.addPlace(to, place)
        FlatInSigninsSignInPage.addComputer(to, computer)
        FlatInSigninsSignInPage.addShows(to, shows)
        FlatInSigninsSignInPage.addChange(to, change)
        FlatInSigninsSignInPage.addNotes(to, notes)
        FlatInSigninsSignInPage.addIsReading(to, from.isReading)
        return FlatInSigninsSignInPage.endInSigninsSignInPage(to)
    }

    fun inSigninsShows(from: ShowsOfSignins): Int = when (from) {
        is ShowsOfSignins.Row -> {
            val details = inSigninsDetails(from.details)
            FlatInSigninsShows.startInSigninsShows(to)
            FlatInSigninsShows.addVariant(to, FlatInSigninsShowsVariant.Row)
            FlatInSigninsShows.addDetails(to, details)
            FlatInSigninsShows.endInSigninsShows(to)
        }
        ShowsOfSignins.Gone -> {
            FlatInSigninsShows.startInSigninsShows(to)
            FlatInSigninsShows.addVariant(to, FlatInSigninsShowsVariant.Gone)
            FlatInSigninsShows.endInSigninsShows(to)
        }
        ShowsOfSignins.NotKnown -> {
            FlatInSigninsShows.startInSigninsShows(to)
            FlatInSigninsShows.addVariant(to, FlatInSigninsShowsVariant.NotKnown)
            FlatInSigninsShows.endInSigninsShows(to)
        }
    }

    fun inSigninsDetails(from: DetailsOfSignins): Int {
        val seen = inSigninsSeen(from.seen)
        val name = text(from.name)
        val provider = from.provider?.let { text(it) } ?: 0
        val what = inSigninsWhat(from.what)
        val account = from.account?.let { text(it) } ?: 0
        val signedInAs = from.signedInAs?.let { text(it) } ?: 0
        val standing = inSigninsStanding(from.standing)
        val link = from.link?.let { text(it) } ?: 0
        val plan = from.plan?.let { inSigninsPlan(it) } ?: 0
        val cost = from.cost?.let { inSigninsShownCost(it) } ?: 0
        val access = places(from.access) { inSigninsAccess(it) }
        val actions = places(from.actions) { inSigninsAction(it) }
        val keptOn = from.keptOn?.let { inSigninsKeptOn(it) } ?: 0
        FlatInSigninsDetails.startInSigninsDetails(to)
        FlatInSigninsDetails.addSeen(to, seen)
        FlatInSigninsDetails.addName(to, name)
        FlatInSigninsDetails.addProvider(to, provider)
        FlatInSigninsDetails.addWhat(to, what)
        FlatInSigninsDetails.addAccount(to, account)
        FlatInSigninsDetails.addSignedInAs(to, signedInAs)
        FlatInSigninsDetails.addOnlyHere(to, from.onlyHere)
        FlatInSigninsDetails.addStanding(to, standing)
        from.fix?.let { present { FlatInSigninsDetails.addFix(to, it.ordinal) } }
        FlatInSigninsDetails.addLink(to, link)
        FlatInSigninsDetails.addPlan(to, plan)
        FlatInSigninsDetails.addPlanOpens(to, from.planOpens)
        FlatInSigninsDetails.addCost(to, cost)
        FlatInSigninsDetails.addCostOpens(to, from.costOpens)
        FlatInSigninsDetails.addPricesWithdrawn(to, from.pricesWithdrawn)
        FlatInSigninsDetails.addVersions(to, from.versions)
        FlatInSigninsDetails.addVersionsOpen(to, from.versionsOpen)
        FlatInSigninsDetails.addAccess(to, access)
        FlatInSigninsDetails.addAccessUnnamed(to, from.accessUnnamed)
        FlatInSigninsDetails.addActions(to, actions)
        FlatInSigninsDetails.addCanChange(to, from.canChange)
        FlatInSigninsDetails.addReadOnly(to, from.readOnly)
        FlatInSigninsDetails.addKeptOn(to, keptOn)
        return FlatInSigninsDetails.endInSigninsDetails(to)
    }

    fun inSigninsSeen(from: SeenOfSignins): Int {
        val place = inSigninsPlace(from.place)
        FlatInSigninsSeen.startInSigninsSeen(to)
        FlatInSigninsSeen.addPlace(to, place)
        FlatInSigninsSeen.addRevision(to, from.revision)
        return FlatInSigninsSeen.endInSigninsSeen(to)
    }

    fun inSigninsShownCost(from: ShownCostOfSignins): Int {
        FlatInSigninsShownCost.startInSigninsShownCost(to)
        from.cost?.let { present { FlatInSigninsShownCost.addCost(to, it.ordinal) } }
        FlatInSigninsShownCost.addByPerson(to, from.byPerson)
        return FlatInSigninsShownCost.endInSigninsShownCost(to)
    }

    fun inSigninsAccess(from: AccessOfSignins): Int {
        val grant = text(from.grant)
        val name = text(from.name)
        val change = from.change?.let { inSigninsChanging(it) } ?: 0
        FlatInSigninsAccess.startInSigninsAccess(to)
        FlatInSigninsAccess.addGrant(to, grant)
        FlatInSigninsAccess.addName(to, name)
        FlatInSigninsAccess.addCanRemove(to, from.canRemove)
        FlatInSigninsAccess.addChange(to, change)
        return FlatInSigninsAccess.endInSigninsAccess(to)
    }

    fun inSigninsAction(from: ActionOfSignins): Int = when (from) {
        is ActionOfSignins.ClearCondition -> {
            FlatInSigninsAction.startInSigninsAction(to)
            FlatInSigninsAction.addVariant(to, FlatInSigninsActionVariant.ClearCondition)
            FlatInSigninsAction.addConfirmed(to, from.confirmed)
            FlatInSigninsAction.endInSigninsAction(to)
        }
        ActionOfSignins.TurnBackOn -> {
            FlatInSigninsAction.startInSigninsAction(to)
            FlatInSigninsAction.addVariant(to, FlatInSigninsActionVariant.TurnBackOn)
            FlatInSigninsAction.endInSigninsAction(to)
        }
        ActionOfSignins.SignOut -> {
            FlatInSigninsAction.startInSigninsAction(to)
            FlatInSigninsAction.addVariant(to, FlatInSigninsActionVariant.SignOut)
            FlatInSigninsAction.endInSigninsAction(to)
        }
        ActionOfSignins.KeepOnlyHere -> {
            FlatInSigninsAction.startInSigninsAction(to)
            FlatInSigninsAction.addVariant(to, FlatInSigninsActionVariant.KeepOnlyHere)
            FlatInSigninsAction.endInSigninsAction(to)
        }
        ActionOfSignins.ShareAgain -> {
            FlatInSigninsAction.startInSigninsAction(to)
            FlatInSigninsAction.addVariant(to, FlatInSigninsActionVariant.ShareAgain)
            FlatInSigninsAction.endInSigninsAction(to)
        }
        ActionOfSignins.Delete -> {
            FlatInSigninsAction.startInSigninsAction(to)
            FlatInSigninsAction.addVariant(to, FlatInSigninsActionVariant.Delete)
            FlatInSigninsAction.endInSigninsAction(to)
        }
        is ActionOfSignins.RemoveAccess -> {
            val text = text(from.text)
            FlatInSigninsAction.startInSigninsAction(to)
            FlatInSigninsAction.addVariant(to, FlatInSigninsActionVariant.RemoveAccess)
            FlatInSigninsAction.addText(to, text)
            FlatInSigninsAction.endInSigninsAction(to)
        }
    }

    fun inSigninsKeptOn(from: KeptOnOfSignins): Int {
        val computer = inSigninsComputerName(from.computer)
        FlatInSigninsKeptOn.startInSigninsKeptOn(to)
        FlatInSigninsKeptOn.addComputer(to, computer)
        FlatInSigninsKeptOn.addIsDone(to, from.isDone)
        return FlatInSigninsKeptOn.endInSigninsKeptOn(to)
    }

    fun inSigninsAccessPage(from: AccessPageOfSignins): Int {
        val access = from.access?.let { inSigninsAccess(it) } ?: 0
        val change = from.change?.let { inSigninsChanging(it) } ?: 0
        FlatInSigninsAccessPage.startInSigninsAccessPage(to)
        FlatInSigninsAccessPage.addAccess(to, access)
        FlatInSigninsAccessPage.addIsGone(to, from.isGone)
        FlatInSigninsAccessPage.addChange(to, change)
        return FlatInSigninsAccessPage.endInSigninsAccessPage(to)
    }

    fun inSigninsSheet(from: SheetOfSignins): Int {
        val place = inSigninsPlace(from.place)
        val name = text(from.name)
        val label = from.label?.let { text(it) } ?: 0
        val shows = inSigninsSheetShows(from.shows)
        FlatInSigninsSheet.startInSigninsSheet(to)
        FlatInSigninsSheet.addId(to, from.id.number)
        FlatInSigninsSheet.addPlace(to, place)
        FlatInSigninsSheet.addName(to, name)
        FlatInSigninsSheet.addLabel(to, label)
        FlatInSigninsSheet.addShows(to, shows)
        FlatInSigninsSheet.addCanChoose(to, from.canChoose)
        return FlatInSigninsSheet.endInSigninsSheet(to)
    }

    fun inSigninsSheetShows(from: SheetShowsOfSignins): Int = when (from) {
        is SheetShowsOfSignins.Plans -> {
            val plans = places(from.plans) { inSigninsPlanChoice(it) }
            val found = from.found?.let { text(it) } ?: 0
            FlatInSigninsSheetShows.startInSigninsSheetShows(to)
            FlatInSigninsSheetShows.addVariant(to, FlatInSigninsSheetShowsVariant.Plans)
            FlatInSigninsSheetShows.addPlans(to, plans)
            FlatInSigninsSheetShows.addFound(to, found)
            FlatInSigninsSheetShows.addCanFind(to, from.canFind)
            FlatInSigninsSheetShows.endInSigninsSheetShows(to)
        }
        is SheetShowsOfSignins.Cost -> {
            val choices = places(from.choices) { inSigninsCostChoice(it) }
            FlatInSigninsSheetShows.startInSigninsSheetShows(to)
            FlatInSigninsSheetShows.addVariant(to, FlatInSigninsSheetShowsVariant.Cost)
            FlatInSigninsSheetShows.addChoices(to, choices)
            FlatInSigninsSheetShows.endInSigninsSheetShows(to)
        }
        is SheetShowsOfSignins.Versions -> {
            val versions = places(from.versions) { inSigninsVersionChoice(it) }
            FlatInSigninsSheetShows.startInSigninsSheetShows(to)
            FlatInSigninsSheetShows.addVariant(to, FlatInSigninsSheetShowsVariant.Versions)
            FlatInSigninsSheetShows.addVersions(to, versions)
            FlatInSigninsSheetShows.endInSigninsSheetShows(to)
        }
        is SheetShowsOfSignins.Over -> {
            FlatInSigninsSheetShows.startInSigninsSheetShows(to)
            FlatInSigninsSheetShows.addVariant(to, FlatInSigninsSheetShowsVariant.Over)
            FlatInSigninsSheetShows.addSheetOver(to, from.sheetOver.ordinal)
            FlatInSigninsSheetShows.endInSigninsSheetShows(to)
        }
    }

    fun inSigninsPlanChoice(from: PlanChoiceOfSignins): Int {
        val tier = text(from.tier)
        val name = from.name?.let { text(it) } ?: 0
        val provider = text(from.provider)
        val price = from.price?.let { inSigninsPrice(it) } ?: 0
        FlatInSigninsPlanChoice.startInSigninsPlanChoice(to)
        FlatInSigninsPlanChoice.addTier(to, tier)
        FlatInSigninsPlanChoice.addName(to, name)
        FlatInSigninsPlanChoice.addProvider(to, provider)
        FlatInSigninsPlanChoice.addPrice(to, price)
        FlatInSigninsPlanChoice.addCurrent(to, from.current)
        FlatInSigninsPlanChoice.addFound(to, from.found)
        return FlatInSigninsPlanChoice.endInSigninsPlanChoice(to)
    }

    fun inSigninsPrice(from: PriceOfSignins): Int {
        val currency = text(from.currency)
        val period = from.period?.let { text(it) } ?: 0
        FlatInSigninsPrice.startInSigninsPrice(to)
        FlatInSigninsPrice.addCurrency(to, currency)
        FlatInSigninsPrice.addExponent(to, from.exponent)
        FlatInSigninsPrice.addMinorUnits(to, from.minorUnits)
        FlatInSigninsPrice.addPeriod(to, period)
        return FlatInSigninsPrice.endInSigninsPrice(to)
    }

    fun inSigninsCostChoice(from: CostChoiceOfSignins): Int {
        val loses = from.loses?.let { inSigninsAllowance(it) } ?: 0
        FlatInSigninsCostChoice.startInSigninsCostChoice(to)
        FlatInSigninsCostChoice.addCost(to, from.cost.ordinal)
        FlatInSigninsCostChoice.addCurrent(to, from.current)
        FlatInSigninsCostChoice.addAvailable(to, from.available)
        FlatInSigninsCostChoice.addLoses(to, loses)
        FlatInSigninsCostChoice.addLeavesUnknown(to, from.leavesUnknown)
        return FlatInSigninsCostChoice.endInSigninsCostChoice(to)
    }

    fun inSigninsAllowance(from: AllowanceOfSignins): Int {
        val amount = text(from.amount)
        val unit = text(from.unit)
        FlatInSigninsAllowance.startInSigninsAllowance(to)
        FlatInSigninsAllowance.addAmount(to, amount)
        FlatInSigninsAllowance.addUnit(to, unit)
        return FlatInSigninsAllowance.endInSigninsAllowance(to)
    }

    fun inSigninsVersionChoice(from: VersionChoiceOfSignins): Int {
        val item = text(from.item)
        val computer = from.computer?.let { inSigninsComputerName(it) } ?: 0
        FlatInSigninsVersionChoice.startInSigninsVersionChoice(to)
        FlatInSigninsVersionChoice.addItem(to, item)
        FlatInSigninsVersionChoice.addComputer(to, computer)
        from.createdAt?.let { present { FlatInSigninsVersionChoice.addCreatedAt(to, it) } }
        FlatInSigninsVersionChoice.addInUse(to, from.inUse)
        return FlatInSigninsVersionChoice.endInSigninsVersionChoice(to)
    }
}

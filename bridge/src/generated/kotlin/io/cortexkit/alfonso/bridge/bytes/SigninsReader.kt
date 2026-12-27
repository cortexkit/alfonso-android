// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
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
import io.cortexkit.alfonso.bridge.flat.MemberComputer as FlatMemberComputer
import io.cortexkit.alfonso.bridge.signins.Access as AccessOfSignins
import io.cortexkit.alfonso.bridge.signins.AccessPage as AccessPageOfSignins
import io.cortexkit.alfonso.bridge.signins.Action as ActionOfSignins
import io.cortexkit.alfonso.bridge.signins.Allowance as AllowanceOfSignins
import io.cortexkit.alfonso.bridge.signins.ChangeKind as ChangeKindOfSignins
import io.cortexkit.alfonso.bridge.signins.ChangeState as ChangeStateOfSignins
import io.cortexkit.alfonso.bridge.signins.Changing as ChangingOfSignins
import io.cortexkit.alfonso.bridge.signins.ComputerName as ComputerNameOfSignins
import io.cortexkit.alfonso.bridge.signins.ConditionReason as ConditionReasonOfSignins
import io.cortexkit.alfonso.bridge.signins.Cost as CostOfSignins
import io.cortexkit.alfonso.bridge.signins.CostChoice as CostChoiceOfSignins
import io.cortexkit.alfonso.bridge.signins.Details as DetailsOfSignins
import io.cortexkit.alfonso.bridge.signins.Fix as FixOfSignins
import io.cortexkit.alfonso.bridge.signins.Group as GroupOfSignins
import io.cortexkit.alfonso.bridge.signins.GroupKind as GroupKindOfSignins
import io.cortexkit.alfonso.bridge.signins.Home as HomeOfSignins
import io.cortexkit.alfonso.bridge.signins.HomeCheck as HomeCheckOfSignins
import io.cortexkit.alfonso.bridge.signins.KeptOn as KeptOnOfSignins
import io.cortexkit.alfonso.bridge.signins.Line as LineOfSignins
import io.cortexkit.alfonso.bridge.signins.NotDone as NotDoneOfSignins
import io.cortexkit.alfonso.bridge.signins.Note as NoteOfSignins
import io.cortexkit.alfonso.bridge.signins.Page as PageOfSignins
import io.cortexkit.alfonso.bridge.signins.Paid as PaidOfSignins
import io.cortexkit.alfonso.bridge.signins.Place as PlaceOfSignins
import io.cortexkit.alfonso.bridge.signins.Plan as PlanOfSignins
import io.cortexkit.alfonso.bridge.signins.PlanChoice as PlanChoiceOfSignins
import io.cortexkit.alfonso.bridge.signins.Price as PriceOfSignins
import io.cortexkit.alfonso.bridge.signins.Row as RowOfSignins
import io.cortexkit.alfonso.bridge.signins.Seen as SeenOfSignins
import io.cortexkit.alfonso.bridge.signins.Sheet as SheetOfSignins
import io.cortexkit.alfonso.bridge.signins.SheetId as SheetIdOfSignins
import io.cortexkit.alfonso.bridge.signins.SheetOver as SheetOverOfSignins
import io.cortexkit.alfonso.bridge.signins.SheetShows as SheetShowsOfSignins
import io.cortexkit.alfonso.bridge.signins.ShownCost as ShownCostOfSignins
import io.cortexkit.alfonso.bridge.signins.Shows as ShowsOfSignins
import io.cortexkit.alfonso.bridge.signins.SignInPage as SignInPageOfSignins
import io.cortexkit.alfonso.bridge.signins.Standing as StandingOfSignins
import io.cortexkit.alfonso.bridge.signins.VersionChoice as VersionChoiceOfSignins
import io.cortexkit.alfonso.bridge.signins.What as WhatOfSignins

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class SigninsReader(private val all: DownReader) {
    private val inSigninsAccessChange = FlatInSigninsChanging()
    private val inSigninsAccessPageAccess = FlatInSigninsAccess()
    private val inSigninsAccessPageChange = FlatInSigninsChanging()
    private val inSigninsChangeStateNotDoneNotDone = FlatInSigninsNotDone()
    private val inSigninsChangingState = FlatInSigninsChangeState()
    private val inSigninsCostChoiceLoses = FlatInSigninsAllowance()
    private val inSigninsDetailsAccess = FlatInSigninsAccess()
    private val inSigninsDetailsActions = FlatInSigninsAction()
    private val inSigninsDetailsCost = FlatInSigninsShownCost()
    private val inSigninsDetailsKeptOn = FlatInSigninsKeptOn()
    private val inSigninsDetailsPlan = FlatInSigninsPlan()
    private val inSigninsDetailsSeen = FlatInSigninsSeen()
    private val inSigninsDetailsStanding = FlatInSigninsStanding()
    private val inSigninsDetailsWhat = FlatInSigninsWhat()
    private val inSigninsGroupRows = FlatInSigninsRow()
    private val inSigninsHomeComputer = FlatInSigninsComputerName()
    private val inSigninsHomePlace = FlatInSigninsPlace()
    private val inSigninsKeptOnComputer = FlatInSigninsComputerName()
    private val inSigninsLineChange = FlatInSigninsChanging()
    private val inSigninsLineComputer = FlatInSigninsComputerName()
    private val inSigninsLinePlace = FlatInSigninsPlace()
    private val inSigninsLinePlan = FlatInSigninsPlan()
    private val inSigninsLineStanding = FlatInSigninsStanding()
    private val inSigninsLineWhat = FlatInSigninsWhat()
    private val inSigninsNotDoneHomeElsewhereHome = FlatInSigninsHome()
    private val inSigninsNoteCantReadComputer = FlatInSigninsComputerName()
    private val inSigninsNoteNotOfferedComputerName = FlatInSigninsComputerName()
    private val inSigninsNoteNotYetReadComputerName = FlatInSigninsComputerName()
    private val inSigninsNotePhoneAccessOffComputerName = FlatInSigninsComputerName()
    private val inSigninsNoteRowsUnreadableComputer = FlatInSigninsComputerName()
    private val inSigninsNoteSilentComputer = FlatInSigninsComputerName()
    private val inSigninsPageGroups = FlatInSigninsGroup()
    private val inSigninsPageNotes = FlatInSigninsNote()
    private val inSigninsPlanChoicePrice = FlatInSigninsPrice()
    private val inSigninsRowLines = FlatInSigninsLine()
    private val inSigninsRowPlace = FlatInSigninsPlace()
    private val inSigninsRowPlan = FlatInSigninsPlan()
    private val inSigninsRowStanding = FlatInSigninsStanding()
    private val inSigninsSeenPlace = FlatInSigninsPlace()
    private val inSigninsSheetPlace = FlatInSigninsPlace()
    private val inSigninsSheetShows = FlatInSigninsSheetShows()
    private val inSigninsSheetShowsCostChoices = FlatInSigninsCostChoice()
    private val inSigninsSheetShowsPlansPlans = FlatInSigninsPlanChoice()
    private val inSigninsSheetShowsVersionsVersions = FlatInSigninsVersionChoice()
    private val inSigninsShowsRowDetails = FlatInSigninsDetails()
    private val inSigninsSignInPageChange = FlatInSigninsChanging()
    private val inSigninsSignInPageComputer = FlatInSigninsComputerName()
    private val inSigninsSignInPageNotes = FlatInSigninsNote()
    private val inSigninsSignInPagePlace = FlatInSigninsPlace()
    private val inSigninsSignInPageShows = FlatInSigninsShows()
    private val inSigninsStandingMovingTo = FlatMemberComputer()
    private val inSigninsVersionChoiceComputer = FlatInSigninsComputerName()
    private val inSigninsWhatCopyHome = FlatInSigninsHome()

    fun inSigninsPlace(from: FlatInSigninsPlace): PlaceOfSignins = PlaceOfSignins(
        computer = ComputerKey(from.computer()),
        id = from.id(),
        nth = from.nth(),
    )

    fun inSigninsPage(from: FlatInSigninsPage): PageOfSignins = PageOfSignins(
        groups = list(from.groupsLength()) { inSigninsGroup(from.groups(inSigninsPageGroups, it)) },
        checkedAt = if (from.hasCheckedAt()) from.checkedAt() else null,
        changesAt = if (from.hasChangesAt()) from.changesAt() else null,
        notes = list(from.notesLength()) { inSigninsNote(from.notes(inSigninsPageNotes, it)) },
        isReading = from.isReading(),
        nothing = from.nothing(),
    )

    fun inSigninsGroup(from: FlatInSigninsGroup): GroupOfSignins = GroupOfSignins(
        kind = inSigninsGroupKind(from.kind()),
        rows = list(from.rowsLength()) { inSigninsRow(from.rows(inSigninsGroupRows, it)) },
    )

    fun inSigninsGroupKind(number: Int): GroupKindOfSignins = GroupKindOfSignins.entries[number]

    fun inSigninsRow(from: FlatInSigninsRow): RowOfSignins = RowOfSignins(
        place = inSigninsPlace(from.place(inSigninsRowPlace)),
        names = list(from.namesLength()) { from.names(it) },
        provider = from.provider(),
        standing = inSigninsStanding(from.standing(inSigninsRowStanding)),
        plan = from.plan(inSigninsRowPlan)?.let { inSigninsPlan(it) },
        lines = list(from.linesLength()) { inSigninsLine(from.lines(inSigninsRowLines, it)) },
    )

    fun inSigninsStanding(from: FlatInSigninsStanding): StandingOfSignins = when (val variant = from.variant()) {
        FlatInSigninsStandingVariant.Moving -> StandingOfSignins.Moving(
            to = from.to(inSigninsStandingMovingTo)?.let { all.merge.memberComputer(it) },
            sinceMs = if (from.hasSinceMs()) from.sinceMs() else null,
        )
        FlatInSigninsStandingVariant.Works -> StandingOfSignins.Works
        FlatInSigninsStandingVariant.SignedOut -> StandingOfSignins.SignedOut
        FlatInSigninsStandingVariant.Condition -> StandingOfSignins.Condition(
            reason = inSigninsConditionReason(from.reason()),
            provider = from.provider(),
        )
        FlatInSigninsStandingVariant.Unknown -> StandingOfSignins.Unknown
        FlatInSigninsStandingVariant.KeyRefused -> StandingOfSignins.KeyRefused
        FlatInSigninsStandingVariant.NeedsSignIn -> StandingOfSignins.NeedsSignIn
        FlatInSigninsStandingVariant.Damaged -> StandingOfSignins.Damaged
        else -> throw BadBytes("StandingOfSignins $variant")
    }

    fun inSigninsConditionReason(number: Int): ConditionReasonOfSignins = ConditionReasonOfSignins.entries[number]

    fun inSigninsPlan(from: FlatInSigninsPlan): PlanOfSignins = PlanOfSignins(
        name = from.name(),
        byPerson = from.byPerson(),
    )

    fun inSigninsLine(from: FlatInSigninsLine): LineOfSignins = LineOfSignins(
        place = inSigninsPlace(from.place(inSigninsLinePlace)),
        computer = inSigninsComputerName(from.computer(inSigninsLineComputer)),
        onlyHere = from.onlyHere(),
        what = inSigninsWhat(from.what(inSigninsLineWhat)),
        standing = inSigninsStanding(from.standing(inSigninsLineStanding)),
        fix = if (from.hasFix()) inSigninsFix(from.fix()) else null,
        plan = from.plan(inSigninsLinePlan)?.let { inSigninsPlan(it) },
        change = from.change(inSigninsLineChange)?.let { inSigninsChanging(it) },
    )

    fun inSigninsComputerName(from: FlatInSigninsComputerName): ComputerNameOfSignins = ComputerNameOfSignins(
        key = ComputerKey(from.key()),
        name = from.name(),
        mark = from.mark(),
    )

    fun inSigninsWhat(from: FlatInSigninsWhat): WhatOfSignins = when (val variant = from.variant()) {
        FlatInSigninsWhatVariant.Account -> WhatOfSignins.Account(label = from.label())
        FlatInSigninsWhatVariant.Key -> WhatOfSignins.Key(
            label = from.label(),
            addedAt = if (from.hasAddedAt()) from.addedAt() else null,
        )
        FlatInSigninsWhatVariant.Other -> WhatOfSignins.Other(label = from.label())
        FlatInSigninsWhatVariant.Copy -> WhatOfSignins.Copy(
            home = inSigninsHome(from.home(inSigninsWhatCopyHome)),
            check = inSigninsHomeCheck(from.check()),
        )
        else -> throw BadBytes("WhatOfSignins $variant")
    }

    fun inSigninsHome(from: FlatInSigninsHome): HomeOfSignins = HomeOfSignins(
        computer = from.computer(inSigninsHomeComputer)?.let { inSigninsComputerName(it) },
        place = from.place(inSigninsHomePlace)?.let { inSigninsPlace(it) },
    )

    fun inSigninsHomeCheck(number: Int): HomeCheckOfSignins = HomeCheckOfSignins.entries[number]

    fun inSigninsFix(number: Int): FixOfSignins = FixOfSignins.entries[number]

    fun inSigninsChanging(from: FlatInSigninsChanging): ChangingOfSignins = ChangingOfSignins(
        kind = inSigninsChangeKind(from.kind()),
        state = inSigninsChangeState(from.state(inSigninsChangingState)),
    )

    fun inSigninsChangeKind(number: Int): ChangeKindOfSignins = ChangeKindOfSignins.entries[number]

    fun inSigninsChangeState(from: FlatInSigninsChangeState): ChangeStateOfSignins = when (val variant = from.variant()) {
        FlatInSigninsChangeStateVariant.CheckingPrices -> ChangeStateOfSignins.CheckingPrices
        FlatInSigninsChangeStateVariant.UnderWay -> ChangeStateOfSignins.UnderWay(waitsForPerson = from.waitsForPerson())
        FlatInSigninsChangeStateVariant.Done -> ChangeStateOfSignins.Done
        FlatInSigninsChangeStateVariant.NotKnown -> ChangeStateOfSignins.NotKnown
        FlatInSigninsChangeStateVariant.Happened -> ChangeStateOfSignins.Happened
        FlatInSigninsChangeStateVariant.DidNotHappen -> ChangeStateOfSignins.DidNotHappen
        FlatInSigninsChangeStateVariant.NotDone -> ChangeStateOfSignins.NotDone(
            notDone = inSigninsNotDone(from.notDone(inSigninsChangeStateNotDoneNotDone)),
        )
        else -> throw BadBytes("ChangeStateOfSignins $variant")
    }

    fun inSigninsNotDone(from: FlatInSigninsNotDone): NotDoneOfSignins = when (val variant = from.variant()) {
        FlatInSigninsNotDoneVariant.Declined -> NotDoneOfSignins.Declined
        FlatInSigninsNotDoneVariant.NotAnswered -> NotDoneOfSignins.NotAnswered
        FlatInSigninsNotDoneVariant.RowChanged -> NotDoneOfSignins.RowChanged
        FlatInSigninsNotDoneVariant.Gone -> NotDoneOfSignins.Gone
        FlatInSigninsNotDoneVariant.HomeElsewhere -> NotDoneOfSignins.HomeElsewhere(home = inSigninsHome(from.home(inSigninsNotDoneHomeElsewhereHome)))
        FlatInSigninsNotDoneVariant.ChooseVersionFirst -> NotDoneOfSignins.ChooseVersionFirst
        FlatInSigninsNotDoneVariant.SyncNotReady -> NotDoneOfSignins.SyncNotReady
        FlatInSigninsNotDoneVariant.SyncDisabled -> NotDoneOfSignins.SyncDisabled(message = from.message())
        FlatInSigninsNotDoneVariant.ComputerTooOld -> NotDoneOfSignins.ComputerTooOld
        FlatInSigninsNotDoneVariant.NeverShared -> NotDoneOfSignins.NeverShared
        FlatInSigninsNotDoneVariant.PairingNotRead -> NotDoneOfSignins.PairingNotRead
        FlatInSigninsNotDoneVariant.PhoneNotListed -> NotDoneOfSignins.PhoneNotListed
        FlatInSigninsNotDoneVariant.PhoneNotAccepted -> NotDoneOfSignins.PhoneNotAccepted
        FlatInSigninsNotDoneVariant.PhoneAccessOff -> NotDoneOfSignins.PhoneAccessOff
        FlatInSigninsNotDoneVariant.NotAccepted -> NotDoneOfSignins.NotAccepted
        FlatInSigninsNotDoneVariant.StoreFailed -> NotDoneOfSignins.StoreFailed
        FlatInSigninsNotDoneVariant.SignInFirst -> NotDoneOfSignins.SignInFirst
        FlatInSigninsNotDoneVariant.NotReached -> NotDoneOfSignins.NotReached
        FlatInSigninsNotDoneVariant.PricesChanged -> NotDoneOfSignins.PricesChanged
        FlatInSigninsNotDoneVariant.PricesNotChecked -> NotDoneOfSignins.PricesNotChecked
        FlatInSigninsNotDoneVariant.PricesWithdrawn -> NotDoneOfSignins.PricesWithdrawn
        FlatInSigninsNotDoneVariant.Refused -> NotDoneOfSignins.Refused(code = from.code())
        else -> throw BadBytes("NotDoneOfSignins $variant")
    }

    fun inSigninsNote(from: FlatInSigninsNote): NoteOfSignins = when (val variant = from.variant()) {
        FlatInSigninsNoteVariant.NotYetRead -> NoteOfSignins.NotYetRead(
            computerName = inSigninsComputerName(from.computerName(inSigninsNoteNotYetReadComputerName)),
        )
        FlatInSigninsNoteVariant.Silent -> NoteOfSignins.Silent(
            computer = inSigninsComputerName(from.computer(inSigninsNoteSilentComputer)),
            since = if (from.hasSince()) from.since() else null,
        )
        FlatInSigninsNoteVariant.CantRead -> NoteOfSignins.CantRead(
            computer = inSigninsComputerName(from.computer(inSigninsNoteCantReadComputer)),
            since = if (from.hasSince()) from.since() else null,
        )
        FlatInSigninsNoteVariant.PhoneAccessOff -> NoteOfSignins.PhoneAccessOff(
            computerName = inSigninsComputerName(from.computerName(inSigninsNotePhoneAccessOffComputerName)),
        )
        FlatInSigninsNoteVariant.NotOffered -> NoteOfSignins.NotOffered(
            computerName = inSigninsComputerName(from.computerName(inSigninsNoteNotOfferedComputerName)),
        )
        FlatInSigninsNoteVariant.RowsUnreadable -> NoteOfSignins.RowsUnreadable(
            computer = inSigninsComputerName(from.computer(inSigninsNoteRowsUnreadableComputer)),
            count = from.count(),
        )
        else -> throw BadBytes("NoteOfSignins $variant")
    }

    fun inSigninsSignInPage(from: FlatInSigninsSignInPage): SignInPageOfSignins = SignInPageOfSignins(
        place = inSigninsPlace(from.place(inSigninsSignInPagePlace)),
        computer = from.computer(inSigninsSignInPageComputer)?.let { inSigninsComputerName(it) },
        shows = inSigninsShows(from.shows(inSigninsSignInPageShows)),
        change = from.change(inSigninsSignInPageChange)?.let { inSigninsChanging(it) },
        notes = list(from.notesLength()) { inSigninsNote(from.notes(inSigninsSignInPageNotes, it)) },
        isReading = from.isReading(),
    )

    fun inSigninsShows(from: FlatInSigninsShows): ShowsOfSignins = when (val variant = from.variant()) {
        FlatInSigninsShowsVariant.Row -> ShowsOfSignins.Row(details = inSigninsDetails(from.details(inSigninsShowsRowDetails)))
        FlatInSigninsShowsVariant.Gone -> ShowsOfSignins.Gone
        FlatInSigninsShowsVariant.NotKnown -> ShowsOfSignins.NotKnown
        else -> throw BadBytes("ShowsOfSignins $variant")
    }

    fun inSigninsDetails(from: FlatInSigninsDetails): DetailsOfSignins = DetailsOfSignins(
        seen = inSigninsSeen(from.seen(inSigninsDetailsSeen)),
        name = from.name(),
        provider = from.provider(),
        what = inSigninsWhat(from.what(inSigninsDetailsWhat)),
        account = from.account(),
        signedInAs = from.signedInAs(),
        onlyHere = from.onlyHere(),
        standing = inSigninsStanding(from.standing(inSigninsDetailsStanding)),
        fix = if (from.hasFix()) inSigninsFix(from.fix()) else null,
        link = from.link(),
        plan = from.plan(inSigninsDetailsPlan)?.let { inSigninsPlan(it) },
        planOpens = from.planOpens(),
        cost = from.cost(inSigninsDetailsCost)?.let { inSigninsShownCost(it) },
        costOpens = from.costOpens(),
        pricesWithdrawn = from.pricesWithdrawn(),
        versions = from.versions(),
        versionsOpen = from.versionsOpen(),
        access = list(from.accessLength()) { inSigninsAccess(from.access(inSigninsDetailsAccess, it)) },
        accessUnnamed = from.accessUnnamed(),
        actions = list(from.actionsLength()) { inSigninsAction(from.actions(inSigninsDetailsActions, it)) },
        canChange = from.canChange(),
        readOnly = from.readOnly(),
        keptOn = from.keptOn(inSigninsDetailsKeptOn)?.let { inSigninsKeptOn(it) },
    )

    fun inSigninsSeen(from: FlatInSigninsSeen): SeenOfSignins = SeenOfSignins(
        place = inSigninsPlace(from.place(inSigninsSeenPlace)),
        revision = from.revision(),
    )

    fun inSigninsShownCost(from: FlatInSigninsShownCost): ShownCostOfSignins = ShownCostOfSignins(
        cost = if (from.hasCost()) inSigninsPaid(from.cost()) else null,
        byPerson = from.byPerson(),
    )

    fun inSigninsPaid(number: Int): PaidOfSignins = PaidOfSignins.entries[number]

    fun inSigninsAccess(from: FlatInSigninsAccess): AccessOfSignins = AccessOfSignins(
        grant = from.grant(),
        name = from.name(),
        canRemove = from.canRemove(),
        change = from.change(inSigninsAccessChange)?.let { inSigninsChanging(it) },
    )

    fun inSigninsAction(from: FlatInSigninsAction): ActionOfSignins = when (val variant = from.variant()) {
        FlatInSigninsActionVariant.ClearCondition -> ActionOfSignins.ClearCondition(confirmed = from.confirmed())
        FlatInSigninsActionVariant.TurnBackOn -> ActionOfSignins.TurnBackOn
        FlatInSigninsActionVariant.SignOut -> ActionOfSignins.SignOut
        FlatInSigninsActionVariant.KeepOnlyHere -> ActionOfSignins.KeepOnlyHere
        FlatInSigninsActionVariant.ShareAgain -> ActionOfSignins.ShareAgain
        FlatInSigninsActionVariant.Delete -> ActionOfSignins.Delete
        FlatInSigninsActionVariant.RemoveAccess -> ActionOfSignins.RemoveAccess(text = from.text())
        else -> throw BadBytes("ActionOfSignins $variant")
    }

    fun inSigninsKeptOn(from: FlatInSigninsKeptOn): KeptOnOfSignins = KeptOnOfSignins(
        computer = inSigninsComputerName(from.computer(inSigninsKeptOnComputer)),
        isDone = from.isDone(),
    )

    fun inSigninsAccessPage(from: FlatInSigninsAccessPage): AccessPageOfSignins = AccessPageOfSignins(
        access = from.access(inSigninsAccessPageAccess)?.let { inSigninsAccess(it) },
        isGone = from.isGone(),
        change = from.change(inSigninsAccessPageChange)?.let { inSigninsChanging(it) },
    )

    fun inSigninsSheet(from: FlatInSigninsSheet): SheetOfSignins = SheetOfSignins(
        id = SheetIdOfSignins(from.id()),
        place = inSigninsPlace(from.place(inSigninsSheetPlace)),
        name = from.name(),
        label = from.label(),
        shows = inSigninsSheetShows(from.shows(inSigninsSheetShows)),
        canChoose = from.canChoose(),
    )

    fun inSigninsSheetShows(from: FlatInSigninsSheetShows): SheetShowsOfSignins = when (val variant = from.variant()) {
        FlatInSigninsSheetShowsVariant.Plans -> SheetShowsOfSignins.Plans(
            plans = list(from.plansLength()) { inSigninsPlanChoice(from.plans(inSigninsSheetShowsPlansPlans, it)) },
            found = from.found(),
            canFind = from.canFind(),
        )
        FlatInSigninsSheetShowsVariant.Cost -> SheetShowsOfSignins.Cost(
            choices = list(from.choicesLength()) { inSigninsCostChoice(from.choices(inSigninsSheetShowsCostChoices, it)) },
        )
        FlatInSigninsSheetShowsVariant.Versions -> SheetShowsOfSignins.Versions(
            versions = list(from.versionsLength()) { inSigninsVersionChoice(from.versions(inSigninsSheetShowsVersionsVersions, it)) },
        )
        FlatInSigninsSheetShowsVariant.Over -> SheetShowsOfSignins.Over(sheetOver = inSigninsSheetOver(from.sheetOver()))
        else -> throw BadBytes("SheetShowsOfSignins $variant")
    }

    fun inSigninsPlanChoice(from: FlatInSigninsPlanChoice): PlanChoiceOfSignins = PlanChoiceOfSignins(
        tier = from.tier(),
        name = from.name(),
        provider = from.provider(),
        price = from.price(inSigninsPlanChoicePrice)?.let { inSigninsPrice(it) },
        current = from.current(),
        found = from.found(),
    )

    fun inSigninsPrice(from: FlatInSigninsPrice): PriceOfSignins = PriceOfSignins(
        currency = from.currency(),
        exponent = from.exponent(),
        minorUnits = from.minorUnits(),
        period = from.period(),
    )

    fun inSigninsCostChoice(from: FlatInSigninsCostChoice): CostChoiceOfSignins = CostChoiceOfSignins(
        cost = inSigninsCost(from.cost()),
        current = from.current(),
        available = from.available(),
        loses = from.loses(inSigninsCostChoiceLoses)?.let { inSigninsAllowance(it) },
        leavesUnknown = from.leavesUnknown(),
    )

    fun inSigninsCost(number: Int): CostOfSignins = CostOfSignins.entries[number]

    fun inSigninsAllowance(from: FlatInSigninsAllowance): AllowanceOfSignins = AllowanceOfSignins(
        amount = from.amount(),
        unit = from.unit(),
    )

    fun inSigninsVersionChoice(from: FlatInSigninsVersionChoice): VersionChoiceOfSignins = VersionChoiceOfSignins(
        item = from.item(),
        computer = from.computer(inSigninsVersionChoiceComputer)?.let { inSigninsComputerName(it) },
        createdAt = if (from.hasCreatedAt()) from.createdAt() else null,
        inUse = from.inUse(),
    )

    fun inSigninsSheetOver(number: Int): SheetOverOfSignins = SheetOverOfSignins.entries[number]
}

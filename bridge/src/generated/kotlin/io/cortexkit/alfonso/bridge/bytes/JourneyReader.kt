// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.flat.ComputerName as FlatComputerName
import io.cortexkit.alfonso.bridge.flat.InJourneyBusy as FlatInJourneyBusy
import io.cortexkit.alfonso.bridge.flat.InJourneyBusyVariant as FlatInJourneyBusyVariant
import io.cortexkit.alfonso.bridge.flat.InJourneyCard as FlatInJourneyCard
import io.cortexkit.alfonso.bridge.flat.InJourneyCardState as FlatInJourneyCardState
import io.cortexkit.alfonso.bridge.flat.InJourneyCardStateVariant as FlatInJourneyCardStateVariant
import io.cortexkit.alfonso.bridge.flat.InJourneyCosts as FlatInJourneyCosts
import io.cortexkit.alfonso.bridge.flat.InJourneyList as FlatInJourneyList
import io.cortexkit.alfonso.bridge.flat.InJourneyListVariant as FlatInJourneyListVariant
import io.cortexkit.alfonso.bridge.flat.InJourneyLoss as FlatInJourneyLoss
import io.cortexkit.alfonso.bridge.flat.InJourneyLost as FlatInJourneyLost
import io.cortexkit.alfonso.bridge.flat.InJourneyLostVariant as FlatInJourneyLostVariant
import io.cortexkit.alfonso.bridge.flat.InJourneyOutOfReach as FlatInJourneyOutOfReach
import io.cortexkit.alfonso.bridge.flat.InJourneyOutOfReachVariant as FlatInJourneyOutOfReachVariant
import io.cortexkit.alfonso.bridge.flat.InJourneyPage as FlatInJourneyPage
import io.cortexkit.alfonso.bridge.flat.InJourneyPicked as FlatInJourneyPicked
import io.cortexkit.alfonso.bridge.flat.InJourneyRefusal as FlatInJourneyRefusal
import io.cortexkit.alfonso.bridge.flat.InJourneyRefusalVariant as FlatInJourneyRefusalVariant
import io.cortexkit.alfonso.bridge.flat.InJourneyRow as FlatInJourneyRow
import io.cortexkit.alfonso.bridge.flat.InJourneySays as FlatInJourneySays
import io.cortexkit.alfonso.bridge.flat.InJourneySaysVariant as FlatInJourneySaysVariant
import io.cortexkit.alfonso.bridge.flat.InJourneySheet as FlatInJourneySheet
import io.cortexkit.alfonso.bridge.flat.InJourneyStart as FlatInJourneyStart
import io.cortexkit.alfonso.bridge.flat.InJourneyStartState as FlatInJourneyStartState
import io.cortexkit.alfonso.bridge.flat.InJourneyStartStateVariant as FlatInJourneyStartStateVariant
import io.cortexkit.alfonso.bridge.flat.InJourneyStep as FlatInJourneyStep
import io.cortexkit.alfonso.bridge.flat.InJourneyStepNote as FlatInJourneyStepNote
import io.cortexkit.alfonso.bridge.flat.InJourneyStepNoteVariant as FlatInJourneyStepNoteVariant
import io.cortexkit.alfonso.bridge.flat.InJourneyStopFailed as FlatInJourneyStopFailed
import io.cortexkit.alfonso.bridge.flat.InJourneyStuck as FlatInJourneyStuck
import io.cortexkit.alfonso.bridge.flat.InJourneyStuckVariant as FlatInJourneyStuckVariant
import io.cortexkit.alfonso.bridge.flat.InJourneyTarget as FlatInJourneyTarget
import io.cortexkit.alfonso.bridge.flat.InJourneyWhyStopped as FlatInJourneyWhyStopped
import io.cortexkit.alfonso.bridge.flat.InJourneyWhyStoppedVariant as FlatInJourneyWhyStoppedVariant
import io.cortexkit.alfonso.bridge.journey.Busy as BusyOfJourney
import io.cortexkit.alfonso.bridge.journey.Card as CardOfJourney
import io.cortexkit.alfonso.bridge.journey.CardState as CardStateOfJourney
import io.cortexkit.alfonso.bridge.journey.Costs as CostsOfJourney
import io.cortexkit.alfonso.bridge.journey.List as ListOfJourney
import io.cortexkit.alfonso.bridge.journey.Loss as LossOfJourney
import io.cortexkit.alfonso.bridge.journey.Lost as LostOfJourney
import io.cortexkit.alfonso.bridge.journey.Mark as MarkOfJourney
import io.cortexkit.alfonso.bridge.journey.OutOfReach as OutOfReachOfJourney
import io.cortexkit.alfonso.bridge.journey.Page as PageOfJourney
import io.cortexkit.alfonso.bridge.journey.Picked as PickedOfJourney
import io.cortexkit.alfonso.bridge.journey.Refusal as RefusalOfJourney
import io.cortexkit.alfonso.bridge.journey.Row as RowOfJourney
import io.cortexkit.alfonso.bridge.journey.Says as SaysOfJourney
import io.cortexkit.alfonso.bridge.journey.ServiceSaid as ServiceSaidOfJourney
import io.cortexkit.alfonso.bridge.journey.Sheet as SheetOfJourney
import io.cortexkit.alfonso.bridge.journey.Stamp as StampOfJourney
import io.cortexkit.alfonso.bridge.journey.Start as StartOfJourney
import io.cortexkit.alfonso.bridge.journey.StartState as StartStateOfJourney
import io.cortexkit.alfonso.bridge.journey.Step as StepOfJourney
import io.cortexkit.alfonso.bridge.journey.StepIs as StepIsOfJourney
import io.cortexkit.alfonso.bridge.journey.StepNote as StepNoteOfJourney
import io.cortexkit.alfonso.bridge.journey.Stop as StopOfJourney
import io.cortexkit.alfonso.bridge.journey.StopFailed as StopFailedOfJourney
import io.cortexkit.alfonso.bridge.journey.StopRefusal as StopRefusalOfJourney
import io.cortexkit.alfonso.bridge.journey.Stuck as StuckOfJourney
import io.cortexkit.alfonso.bridge.journey.Target as TargetOfJourney
import io.cortexkit.alfonso.bridge.journey.WhyStopped as WhyStoppedOfJourney

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class JourneyReader(private val all: DownReader) {
    private val inJourneyCardFrom = FlatComputerName()
    private val inJourneyCardState = FlatInJourneyCardState()
    private val inJourneyCardStateMovedLosses = FlatInJourneyLoss()
    private val inJourneyCardStateMovesSteps = FlatInJourneyStep()
    private val inJourneyCardStateMovesStuck = FlatInJourneyStuck()
    private val inJourneyCardStateStoppedWhy = FlatInJourneyWhyStopped()
    private val inJourneyCardTo = FlatComputerName()
    private val inJourneyCostsOutOfReach = FlatInJourneyOutOfReach()
    private val inJourneyListAreTargets = FlatInJourneyTarget()
    private val inJourneyLossWhat = FlatInJourneyLost()
    private val inJourneyPageCard = FlatInJourneyCard()
    private val inJourneyPageRow = FlatInJourneyRow()
    private val inJourneyPageSheet = FlatInJourneySheet()
    private val inJourneyPageStart = FlatInJourneyStart()
    private val inJourneyPageStop = FlatInJourneyStopFailed()
    private val inJourneyRefusalBusyBusy = FlatInJourneyBusy()
    private val inJourneySheetFrom = FlatComputerName()
    private val inJourneySheetList = FlatInJourneyList()
    private val inJourneySheetPicked = FlatInJourneyPicked()
    private val inJourneyStartFrom = FlatComputerName()
    private val inJourneyStartState = FlatInJourneyStartState()
    private val inJourneyStartStateRefusedWhy = FlatInJourneyRefusal()
    private val inJourneyStartTo = FlatComputerName()
    private val inJourneyStepNote = FlatInJourneyStepNote()
    private val inJourneyStopFailedFrom = FlatComputerName()
    private val inJourneyTargetCosts = FlatInJourneyCosts()
    private val inJourneyTargetName = FlatComputerName()
    private val inJourneyTargetSays = FlatInJourneySays()

    fun inJourneyPage(from: FlatInJourneyPage, last: PageOfJourney? = null): PageOfJourney = PageOfJourney(
        fonso = FonsoId(from.fonso()),
        row = from.row(inJourneyPageRow)?.let { inJourneyRow(it) },
        start = from.start(inJourneyPageStart)?.let { inJourneyStart(it) },
        stop = from.stop(inJourneyPageStop)?.let { inJourneyStopFailed(it) },
        sheet = from.sheet(inJourneyPageSheet)?.let { inJourneySheet(it, last?.sheet) },
        card = from.card(inJourneyPageCard)?.let { inJourneyCard(it, last?.card) },
    )

    fun inJourneyRow(from: FlatInJourneyRow): RowOfJourney = RowOfJourney(
        canOpen = from.canOpen(),
    )

    fun inJourneyStart(from: FlatInJourneyStart): StartOfJourney = StartOfJourney(
        from = from.from(inJourneyStartFrom)?.let { all.views.computerName(it) },
        to = from.to(inJourneyStartTo)?.let { all.views.computerName(it) },
        state = inJourneyStartState(from.state(inJourneyStartState)),
    )

    fun inJourneyStartState(from: FlatInJourneyStartState): StartStateOfJourney = when (val variant = from.variant()) {
        FlatInJourneyStartStateVariant.Underway -> StartStateOfJourney.Underway
        FlatInJourneyStartStateVariant.InDoubt -> StartStateOfJourney.InDoubt
        FlatInJourneyStartStateVariant.DidntStart -> StartStateOfJourney.DidntStart
        FlatInJourneyStartStateVariant.NotStored -> StartStateOfJourney.NotStored(isFull = from.isFull())
        FlatInJourneyStartStateVariant.Refused -> StartStateOfJourney.Refused(why = inJourneyRefusal(from.why(inJourneyStartStateRefusedWhy)))
        else -> throw BadBytes("StartStateOfJourney $variant")
    }

    fun inJourneyRefusal(from: FlatInJourneyRefusal): RefusalOfJourney = when (val variant = from.variant()) {
        FlatInJourneyRefusalVariant.Busy -> RefusalOfJourney.Busy(busy = inJourneyBusy(from.busy(inJourneyRefusalBusyBusy)))
        FlatInJourneyRefusalVariant.MovedAway -> RefusalOfJourney.MovedAway
        FlatInJourneyRefusalVariant.TargetIsGone -> RefusalOfJourney.TargetIsGone
        FlatInJourneyRefusalVariant.MovesAlready -> RefusalOfJourney.MovesAlready
        FlatInJourneyRefusalVariant.StillArrives -> RefusalOfJourney.StillArrives(service = from.service())
        FlatInJourneyRefusalVariant.TooManyMoves -> RefusalOfJourney.TooManyMoves
        FlatInJourneyRefusalVariant.NotReady -> RefusalOfJourney.NotReady(service = from.service())
        FlatInJourneyRefusalVariant.TargetCannotRead -> RefusalOfJourney.TargetCannotRead(service = from.service())
        FlatInJourneyRefusalVariant.NoProjectFolder -> RefusalOfJourney.NoProjectFolder(name = from.name())
        FlatInJourneyRefusalVariant.NoWorkspaceFolder -> RefusalOfJourney.NoWorkspaceFolder(name = from.name())
        FlatInJourneyRefusalVariant.TooManyChats -> RefusalOfJourney.TooManyChats
        FlatInJourneyRefusalVariant.Declined -> RefusalOfJourney.Declined
        FlatInJourneyRefusalVariant.CouldntAsk -> RefusalOfJourney.CouldntAsk
        FlatInJourneyRefusalVariant.NotConnected -> RefusalOfJourney.NotConnected
        FlatInJourneyRefusalVariant.SharingIsOff -> RefusalOfJourney.SharingIsOff
        FlatInJourneyRefusalVariant.NotThere -> RefusalOfJourney.NotThere
        FlatInJourneyRefusalVariant.Other -> RefusalOfJourney.Other(message = from.message())
        else -> throw BadBytes("RefusalOfJourney $variant")
    }

    fun inJourneyBusy(from: FlatInJourneyBusy): BusyOfJourney = when (val variant = from.variant()) {
        FlatInJourneyBusyVariant.Writing -> BusyOfJourney.Writing
        FlatInJourneyBusyVariant.ChatIsOpen -> BusyOfJourney.ChatIsOpen
        FlatInJourneyBusyVariant.CannotTell -> BusyOfJourney.CannotTell
        FlatInJourneyBusyVariant.With -> BusyOfJourney.With(service = from.service())
        FlatInJourneyBusyVariant.Something -> BusyOfJourney.Something
        else -> throw BadBytes("BusyOfJourney $variant")
    }

    fun inJourneyStopFailed(from: FlatInJourneyStopFailed): StopFailedOfJourney = StopFailedOfJourney(
        from = from.from(inJourneyStopFailedFrom)?.let { all.views.computerName(it) },
        why = inJourneyStopRefusal(from.why()),
    )

    fun inJourneyStopRefusal(number: Int): StopRefusalOfJourney = StopRefusalOfJourney.entries[number]

    fun inJourneySheet(from: FlatInJourneySheet, last: SheetOfJourney? = null): SheetOfJourney = SheetOfJourney(
        from = from.from(inJourneySheetFrom)?.let { all.views.computerName(it) },
        list = inJourneyList(from.list(inJourneySheetList), last?.list),
        picked = from.picked(inJourneySheetPicked)?.let { inJourneyPicked(it) },
    )

    fun inJourneyList(from: FlatInJourneyList, last: ListOfJourney? = null): ListOfJourney = when (val variant = from.variant()) {
        FlatInJourneyListVariant.Reading -> ListOfJourney.Reading
        FlatInJourneyListVariant.Are -> ListOfJourney.Are(
            targets = if (from.targetsSame()) before((last as? ListOfJourney.Are)).targets else list(from.targetsLength()) { inJourneyTarget(from.targets(inJourneyListAreTargets, it)) },
        )
        FlatInJourneyListVariant.NoOther -> ListOfJourney.NoOther
        FlatInJourneyListVariant.NotConfirmed -> ListOfJourney.NotConfirmed
        FlatInJourneyListVariant.Failed -> ListOfJourney.Failed
        else -> throw BadBytes("ListOfJourney $variant")
    }

    fun inJourneyTarget(from: FlatInJourneyTarget): TargetOfJourney = TargetOfJourney(
        member = from.member(),
        name = from.name(inJourneyTargetName)?.let { all.views.computerName(it) },
        says = inJourneySays(from.says(inJourneyTargetSays)),
        costs = inJourneyCosts(from.costs(inJourneyTargetCosts)),
    )

    fun inJourneySays(from: FlatInJourneySays): SaysOfJourney = when (val variant = from.variant()) {
        FlatInJourneySaysVariant.CanTake -> SaysOfJourney.CanTake(isPaired = if (from.hasIsPaired()) from.isPaired() else null)
        FlatInJourneySaysVariant.NotConnected -> SaysOfJourney.NotConnected(lastAnswer = if (from.hasLastAnswer()) from.lastAnswer() else null)
        FlatInJourneySaysVariant.CannotReadMemory -> SaysOfJourney.CannotReadMemory
        FlatInJourneySaysVariant.CannotRead -> SaysOfJourney.CannotRead(service = from.service())
        FlatInJourneySaysVariant.DoesntRun -> SaysOfJourney.DoesntRun(service = from.service())
        FlatInJourneySaysVariant.CannotTakeIt -> SaysOfJourney.CannotTakeIt
        else -> throw BadBytes("SaysOfJourney $variant")
    }

    fun inJourneyCosts(from: FlatInJourneyCosts): CostsOfJourney = CostsOfJourney(
        isNotConnected = from.isNotConnected(),
        outOfReach = from.outOfReach(inJourneyCostsOutOfReach)?.let { inJourneyOutOfReach(it) },
        waitsFor = list(from.waitsForLength()) { from.waitsFor(it) },
    )

    fun inJourneyOutOfReach(from: FlatInJourneyOutOfReach): OutOfReachOfJourney = when (val variant = from.variant()) {
        FlatInJourneyOutOfReachVariant.NotPaired -> OutOfReachOfJourney.NotPaired
        FlatInJourneyOutOfReachVariant.MaybeNotPaired -> OutOfReachOfJourney.MaybeNotPaired
        FlatInJourneyOutOfReachVariant.TooOld -> OutOfReachOfJourney.TooOld(older = all.views.older(from.older()))
        else -> throw BadBytes("OutOfReachOfJourney $variant")
    }

    fun inJourneyPicked(from: FlatInJourneyPicked): PickedOfJourney = PickedOfJourney(
        member = from.member(),
        stamp = StampOfJourney(from.stamp()),
        canStart = from.canStart(),
    )

    fun inJourneyCard(from: FlatInJourneyCard, last: CardOfJourney? = null): CardOfJourney = CardOfJourney(
        cut = from.cut(),
        from = from.from(inJourneyCardFrom)?.let { all.views.computerName(it) },
        to = from.to(inJourneyCardTo)?.let { all.views.computerName(it) },
        state = inJourneyCardState(from.state(inJourneyCardState), last?.state),
    )

    fun inJourneyCardState(from: FlatInJourneyCardState, last: CardStateOfJourney? = null): CardStateOfJourney = when (val variant = from.variant()) {
        FlatInJourneyCardStateVariant.Moves -> CardStateOfJourney.Moves(
            steps = if (from.stepsSame()) before((last as? CardStateOfJourney.Moves)).steps else list(from.stepsLength()) { inJourneyStep(from.steps(inJourneyCardStateMovesSteps, it)) },
            stuck = from.stuck(inJourneyCardStateMovesStuck)?.let { inJourneyStuck(it) },
            stop = inJourneyStop(from.stop()),
        )
        FlatInJourneyCardStateVariant.StopIsStuck -> CardStateOfJourney.StopIsStuck(service = from.service())
        FlatInJourneyCardStateVariant.Moved -> CardStateOfJourney.Moved(
            isPaired = if (from.hasIsPaired()) from.isPaired() else null,
            losses = if (from.lossesSame()) before((last as? CardStateOfJourney.Moved)).losses else list(from.lossesLength()) { inJourneyLoss(from.losses(inJourneyCardStateMovedLosses, it)) },
            warnings = if (from.warningsSame()) before((last as? CardStateOfJourney.Moved)).warnings else list(from.warningsLength()) { from.warnings(it) },
        )
        FlatInJourneyCardStateVariant.Stopped -> CardStateOfJourney.Stopped(
            why = inJourneyWhyStopped(from.why(inJourneyCardStateStoppedWhy)),
            details = from.details(),
        )
        else -> throw BadBytes("CardStateOfJourney $variant")
    }

    fun inJourneyStep(from: FlatInJourneyStep): StepOfJourney = StepOfJourney(
        what = inJourneyStepIs(from.what()),
        mark = inJourneyMark(from.mark()),
        note = from.note(inJourneyStepNote)?.let { inJourneyStepNote(it) },
    )

    fun inJourneyStepIs(number: Int): StepIsOfJourney = StepIsOfJourney.entries[number]

    fun inJourneyMark(number: Int): MarkOfJourney = MarkOfJourney.entries[number]

    fun inJourneyStepNote(from: FlatInJourneyStepNote): StepNoteOfJourney = when (val variant = from.variant()) {
        FlatInJourneyStepNoteVariant.NotConnected -> StepNoteOfJourney.NotConnected
        FlatInJourneyStepNoteVariant.GetsReady -> StepNoteOfJourney.GetsReady(service = from.service())
        FlatInJourneyStepNoteVariant.WaitsFor -> StepNoteOfJourney.WaitsFor(service = from.service())
        FlatInJourneyStepNoteVariant.CannotReachIt -> StepNoteOfJourney.CannotReachIt
        FlatInJourneyStepNoteVariant.Waits -> StepNoteOfJourney.Waits
        else -> throw BadBytes("StepNoteOfJourney $variant")
    }

    fun inJourneyStuck(from: FlatInJourneyStuck): StuckOfJourney = when (val variant = from.variant()) {
        FlatInJourneyStuckVariant.CouldntTakeOver -> StuckOfJourney.CouldntTakeOver(service = from.service())
        FlatInJourneyStuckVariant.BrokeItsWord -> StuckOfJourney.BrokeItsWord(service = from.service())
        FlatInJourneyStuckVariant.WaitsForRepair -> StuckOfJourney.WaitsForRepair
        else -> throw BadBytes("StuckOfJourney $variant")
    }

    fun inJourneyStop(number: Int): StopOfJourney = StopOfJourney.entries[number]

    fun inJourneyLoss(from: FlatInJourneyLoss): LossOfJourney = LossOfJourney(
        service = from.service(),
        what = inJourneyLost(from.what(inJourneyLossWhat)),
    )

    fun inJourneyLost(from: FlatInJourneyLost): LostOfJourney = when (val variant = from.variant()) {
        FlatInJourneyLostVariant.StayedBehind -> LostOfJourney.StayedBehind
        FlatInJourneyLostVariant.NotCarried -> LostOfJourney.NotCarried(count = from.count())
        else -> throw BadBytes("LostOfJourney $variant")
    }

    fun inJourneyWhyStopped(from: FlatInJourneyWhyStopped): WhyStoppedOfJourney = when (val variant = from.variant()) {
        FlatInJourneyWhyStoppedVariant.ByPerson -> WhyStoppedOfJourney.ByPerson
        FlatInJourneyWhyStoppedVariant.CouldntFinish -> WhyStoppedOfJourney.CouldntFinish
        FlatInJourneyWhyStoppedVariant.ByService -> WhyStoppedOfJourney.ByService(service = from.service(), said = inJourneyServiceSaid(from.said()))
        else -> throw BadBytes("WhyStoppedOfJourney $variant")
    }

    fun inJourneyServiceSaid(number: Int): ServiceSaidOfJourney = ServiceSaidOfJourney.entries[number]
}

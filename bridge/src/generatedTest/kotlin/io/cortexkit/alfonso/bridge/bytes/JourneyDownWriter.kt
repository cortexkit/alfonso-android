// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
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
import io.cortexkit.alfonso.bridge.journey.OutOfReach as OutOfReachOfJourney
import io.cortexkit.alfonso.bridge.journey.Page as PageOfJourney
import io.cortexkit.alfonso.bridge.journey.Picked as PickedOfJourney
import io.cortexkit.alfonso.bridge.journey.Refusal as RefusalOfJourney
import io.cortexkit.alfonso.bridge.journey.Row as RowOfJourney
import io.cortexkit.alfonso.bridge.journey.Says as SaysOfJourney
import io.cortexkit.alfonso.bridge.journey.Sheet as SheetOfJourney
import io.cortexkit.alfonso.bridge.journey.Start as StartOfJourney
import io.cortexkit.alfonso.bridge.journey.StartState as StartStateOfJourney
import io.cortexkit.alfonso.bridge.journey.Step as StepOfJourney
import io.cortexkit.alfonso.bridge.journey.StepNote as StepNoteOfJourney
import io.cortexkit.alfonso.bridge.journey.StopFailed as StopFailedOfJourney
import io.cortexkit.alfonso.bridge.journey.Stuck as StuckOfJourney
import io.cortexkit.alfonso.bridge.journey.Target as TargetOfJourney
import io.cortexkit.alfonso.bridge.journey.WhyStopped as WhyStoppedOfJourney

/** Each function puts one value into the buffer and returns its place there. */
internal class JourneyDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inJourneyPage(from: PageOfJourney): Int {
        val fonso = text(from.fonso.text)
        val row = from.row?.let { inJourneyRow(it) } ?: 0
        val start = from.start?.let { inJourneyStart(it) } ?: 0
        val stop = from.stop?.let { inJourneyStopFailed(it) } ?: 0
        val sheet = from.sheet?.let { inJourneySheet(it) } ?: 0
        val card = from.card?.let { inJourneyCard(it) } ?: 0
        FlatInJourneyPage.startInJourneyPage(to)
        FlatInJourneyPage.addFonso(to, fonso)
        FlatInJourneyPage.addRow(to, row)
        FlatInJourneyPage.addStart(to, start)
        FlatInJourneyPage.addStop(to, stop)
        FlatInJourneyPage.addSheet(to, sheet)
        FlatInJourneyPage.addCard(to, card)
        return FlatInJourneyPage.endInJourneyPage(to)
    }

    fun inJourneyRow(from: RowOfJourney): Int {
        FlatInJourneyRow.startInJourneyRow(to)
        FlatInJourneyRow.addCanOpen(to, from.canOpen)
        return FlatInJourneyRow.endInJourneyRow(to)
    }

    fun inJourneyStart(from: StartOfJourney): Int {
        val itsFrom = from.from?.let { all.views.computerName(it) } ?: 0
        val itsTo = from.to?.let { all.views.computerName(it) } ?: 0
        val state = inJourneyStartState(from.state)
        FlatInJourneyStart.startInJourneyStart(to)
        FlatInJourneyStart.addFrom(to, itsFrom)
        FlatInJourneyStart.addTo(to, itsTo)
        FlatInJourneyStart.addState(to, state)
        return FlatInJourneyStart.endInJourneyStart(to)
    }

    fun inJourneyStartState(from: StartStateOfJourney): Int = when (from) {
        StartStateOfJourney.Underway -> {
            FlatInJourneyStartState.startInJourneyStartState(to)
            FlatInJourneyStartState.addVariant(to, FlatInJourneyStartStateVariant.Underway)
            FlatInJourneyStartState.endInJourneyStartState(to)
        }
        StartStateOfJourney.InDoubt -> {
            FlatInJourneyStartState.startInJourneyStartState(to)
            FlatInJourneyStartState.addVariant(to, FlatInJourneyStartStateVariant.InDoubt)
            FlatInJourneyStartState.endInJourneyStartState(to)
        }
        StartStateOfJourney.DidntStart -> {
            FlatInJourneyStartState.startInJourneyStartState(to)
            FlatInJourneyStartState.addVariant(to, FlatInJourneyStartStateVariant.DidntStart)
            FlatInJourneyStartState.endInJourneyStartState(to)
        }
        is StartStateOfJourney.NotStored -> {
            FlatInJourneyStartState.startInJourneyStartState(to)
            FlatInJourneyStartState.addVariant(to, FlatInJourneyStartStateVariant.NotStored)
            FlatInJourneyStartState.addIsFull(to, from.isFull)
            FlatInJourneyStartState.endInJourneyStartState(to)
        }
        is StartStateOfJourney.Refused -> {
            val why = inJourneyRefusal(from.why)
            FlatInJourneyStartState.startInJourneyStartState(to)
            FlatInJourneyStartState.addVariant(to, FlatInJourneyStartStateVariant.Refused)
            FlatInJourneyStartState.addWhy(to, why)
            FlatInJourneyStartState.endInJourneyStartState(to)
        }
    }

    fun inJourneyRefusal(from: RefusalOfJourney): Int = when (from) {
        is RefusalOfJourney.Busy -> {
            val busy = inJourneyBusy(from.busy)
            FlatInJourneyRefusal.startInJourneyRefusal(to)
            FlatInJourneyRefusal.addVariant(to, FlatInJourneyRefusalVariant.Busy)
            FlatInJourneyRefusal.addBusy(to, busy)
            FlatInJourneyRefusal.endInJourneyRefusal(to)
        }
        RefusalOfJourney.MovedAway -> {
            FlatInJourneyRefusal.startInJourneyRefusal(to)
            FlatInJourneyRefusal.addVariant(to, FlatInJourneyRefusalVariant.MovedAway)
            FlatInJourneyRefusal.endInJourneyRefusal(to)
        }
        RefusalOfJourney.TargetIsGone -> {
            FlatInJourneyRefusal.startInJourneyRefusal(to)
            FlatInJourneyRefusal.addVariant(to, FlatInJourneyRefusalVariant.TargetIsGone)
            FlatInJourneyRefusal.endInJourneyRefusal(to)
        }
        RefusalOfJourney.MovesAlready -> {
            FlatInJourneyRefusal.startInJourneyRefusal(to)
            FlatInJourneyRefusal.addVariant(to, FlatInJourneyRefusalVariant.MovesAlready)
            FlatInJourneyRefusal.endInJourneyRefusal(to)
        }
        is RefusalOfJourney.StillArrives -> {
            val service = from.service?.let { text(it) } ?: 0
            FlatInJourneyRefusal.startInJourneyRefusal(to)
            FlatInJourneyRefusal.addVariant(to, FlatInJourneyRefusalVariant.StillArrives)
            FlatInJourneyRefusal.addService(to, service)
            FlatInJourneyRefusal.endInJourneyRefusal(to)
        }
        RefusalOfJourney.TooManyMoves -> {
            FlatInJourneyRefusal.startInJourneyRefusal(to)
            FlatInJourneyRefusal.addVariant(to, FlatInJourneyRefusalVariant.TooManyMoves)
            FlatInJourneyRefusal.endInJourneyRefusal(to)
        }
        is RefusalOfJourney.NotReady -> {
            val service = from.service?.let { text(it) } ?: 0
            FlatInJourneyRefusal.startInJourneyRefusal(to)
            FlatInJourneyRefusal.addVariant(to, FlatInJourneyRefusalVariant.NotReady)
            FlatInJourneyRefusal.addService(to, service)
            FlatInJourneyRefusal.endInJourneyRefusal(to)
        }
        is RefusalOfJourney.TargetCannotRead -> {
            val service = from.service?.let { text(it) } ?: 0
            FlatInJourneyRefusal.startInJourneyRefusal(to)
            FlatInJourneyRefusal.addVariant(to, FlatInJourneyRefusalVariant.TargetCannotRead)
            FlatInJourneyRefusal.addService(to, service)
            FlatInJourneyRefusal.endInJourneyRefusal(to)
        }
        is RefusalOfJourney.NoProjectFolder -> {
            val name = from.name?.let { text(it) } ?: 0
            FlatInJourneyRefusal.startInJourneyRefusal(to)
            FlatInJourneyRefusal.addVariant(to, FlatInJourneyRefusalVariant.NoProjectFolder)
            FlatInJourneyRefusal.addName(to, name)
            FlatInJourneyRefusal.endInJourneyRefusal(to)
        }
        is RefusalOfJourney.NoWorkspaceFolder -> {
            val name = from.name?.let { text(it) } ?: 0
            FlatInJourneyRefusal.startInJourneyRefusal(to)
            FlatInJourneyRefusal.addVariant(to, FlatInJourneyRefusalVariant.NoWorkspaceFolder)
            FlatInJourneyRefusal.addName(to, name)
            FlatInJourneyRefusal.endInJourneyRefusal(to)
        }
        RefusalOfJourney.TooManyChats -> {
            FlatInJourneyRefusal.startInJourneyRefusal(to)
            FlatInJourneyRefusal.addVariant(to, FlatInJourneyRefusalVariant.TooManyChats)
            FlatInJourneyRefusal.endInJourneyRefusal(to)
        }
        RefusalOfJourney.Declined -> {
            FlatInJourneyRefusal.startInJourneyRefusal(to)
            FlatInJourneyRefusal.addVariant(to, FlatInJourneyRefusalVariant.Declined)
            FlatInJourneyRefusal.endInJourneyRefusal(to)
        }
        RefusalOfJourney.CouldntAsk -> {
            FlatInJourneyRefusal.startInJourneyRefusal(to)
            FlatInJourneyRefusal.addVariant(to, FlatInJourneyRefusalVariant.CouldntAsk)
            FlatInJourneyRefusal.endInJourneyRefusal(to)
        }
        RefusalOfJourney.NotConnected -> {
            FlatInJourneyRefusal.startInJourneyRefusal(to)
            FlatInJourneyRefusal.addVariant(to, FlatInJourneyRefusalVariant.NotConnected)
            FlatInJourneyRefusal.endInJourneyRefusal(to)
        }
        RefusalOfJourney.SharingIsOff -> {
            FlatInJourneyRefusal.startInJourneyRefusal(to)
            FlatInJourneyRefusal.addVariant(to, FlatInJourneyRefusalVariant.SharingIsOff)
            FlatInJourneyRefusal.endInJourneyRefusal(to)
        }
        RefusalOfJourney.NotThere -> {
            FlatInJourneyRefusal.startInJourneyRefusal(to)
            FlatInJourneyRefusal.addVariant(to, FlatInJourneyRefusalVariant.NotThere)
            FlatInJourneyRefusal.endInJourneyRefusal(to)
        }
        is RefusalOfJourney.Other -> {
            val message = from.message?.let { text(it) } ?: 0
            FlatInJourneyRefusal.startInJourneyRefusal(to)
            FlatInJourneyRefusal.addVariant(to, FlatInJourneyRefusalVariant.Other)
            FlatInJourneyRefusal.addMessage(to, message)
            FlatInJourneyRefusal.endInJourneyRefusal(to)
        }
    }

    fun inJourneyBusy(from: BusyOfJourney): Int = when (from) {
        BusyOfJourney.Writing -> {
            FlatInJourneyBusy.startInJourneyBusy(to)
            FlatInJourneyBusy.addVariant(to, FlatInJourneyBusyVariant.Writing)
            FlatInJourneyBusy.endInJourneyBusy(to)
        }
        BusyOfJourney.ChatIsOpen -> {
            FlatInJourneyBusy.startInJourneyBusy(to)
            FlatInJourneyBusy.addVariant(to, FlatInJourneyBusyVariant.ChatIsOpen)
            FlatInJourneyBusy.endInJourneyBusy(to)
        }
        BusyOfJourney.CannotTell -> {
            FlatInJourneyBusy.startInJourneyBusy(to)
            FlatInJourneyBusy.addVariant(to, FlatInJourneyBusyVariant.CannotTell)
            FlatInJourneyBusy.endInJourneyBusy(to)
        }
        is BusyOfJourney.With -> {
            val service = text(from.service)
            FlatInJourneyBusy.startInJourneyBusy(to)
            FlatInJourneyBusy.addVariant(to, FlatInJourneyBusyVariant.With)
            FlatInJourneyBusy.addService(to, service)
            FlatInJourneyBusy.endInJourneyBusy(to)
        }
        BusyOfJourney.Something -> {
            FlatInJourneyBusy.startInJourneyBusy(to)
            FlatInJourneyBusy.addVariant(to, FlatInJourneyBusyVariant.Something)
            FlatInJourneyBusy.endInJourneyBusy(to)
        }
    }

    fun inJourneyStopFailed(from: StopFailedOfJourney): Int {
        val itsFrom = from.from?.let { all.views.computerName(it) } ?: 0
        FlatInJourneyStopFailed.startInJourneyStopFailed(to)
        FlatInJourneyStopFailed.addFrom(to, itsFrom)
        FlatInJourneyStopFailed.addWhy(to, from.why.ordinal)
        return FlatInJourneyStopFailed.endInJourneyStopFailed(to)
    }

    fun inJourneySheet(from: SheetOfJourney): Int {
        val itsFrom = from.from?.let { all.views.computerName(it) } ?: 0
        val list = inJourneyList(from.list)
        val picked = from.picked?.let { inJourneyPicked(it) } ?: 0
        FlatInJourneySheet.startInJourneySheet(to)
        FlatInJourneySheet.addFrom(to, itsFrom)
        FlatInJourneySheet.addList(to, list)
        FlatInJourneySheet.addPicked(to, picked)
        return FlatInJourneySheet.endInJourneySheet(to)
    }

    fun inJourneyList(from: ListOfJourney): Int = when (from) {
        ListOfJourney.Reading -> {
            FlatInJourneyList.startInJourneyList(to)
            FlatInJourneyList.addVariant(to, FlatInJourneyListVariant.Reading)
            FlatInJourneyList.endInJourneyList(to)
        }
        is ListOfJourney.Are -> {
            val targets = places(from.targets) { inJourneyTarget(it) }
            FlatInJourneyList.startInJourneyList(to)
            FlatInJourneyList.addVariant(to, FlatInJourneyListVariant.Are)
            FlatInJourneyList.addTargets(to, targets)
            FlatInJourneyList.endInJourneyList(to)
        }
        ListOfJourney.NoOther -> {
            FlatInJourneyList.startInJourneyList(to)
            FlatInJourneyList.addVariant(to, FlatInJourneyListVariant.NoOther)
            FlatInJourneyList.endInJourneyList(to)
        }
        ListOfJourney.NotConfirmed -> {
            FlatInJourneyList.startInJourneyList(to)
            FlatInJourneyList.addVariant(to, FlatInJourneyListVariant.NotConfirmed)
            FlatInJourneyList.endInJourneyList(to)
        }
        ListOfJourney.Failed -> {
            FlatInJourneyList.startInJourneyList(to)
            FlatInJourneyList.addVariant(to, FlatInJourneyListVariant.Failed)
            FlatInJourneyList.endInJourneyList(to)
        }
    }

    fun inJourneyTarget(from: TargetOfJourney): Int {
        val member = text(from.member)
        val name = from.name?.let { all.views.computerName(it) } ?: 0
        val says = inJourneySays(from.says)
        val costs = inJourneyCosts(from.costs)
        FlatInJourneyTarget.startInJourneyTarget(to)
        FlatInJourneyTarget.addMember(to, member)
        FlatInJourneyTarget.addName(to, name)
        FlatInJourneyTarget.addSays(to, says)
        FlatInJourneyTarget.addCosts(to, costs)
        return FlatInJourneyTarget.endInJourneyTarget(to)
    }

    fun inJourneySays(from: SaysOfJourney): Int = when (from) {
        is SaysOfJourney.CanTake -> {
            FlatInJourneySays.startInJourneySays(to)
            FlatInJourneySays.addVariant(to, FlatInJourneySaysVariant.CanTake)
            from.isPaired?.let { present { FlatInJourneySays.addIsPaired(to, it) } }
            FlatInJourneySays.endInJourneySays(to)
        }
        is SaysOfJourney.NotConnected -> {
            FlatInJourneySays.startInJourneySays(to)
            FlatInJourneySays.addVariant(to, FlatInJourneySaysVariant.NotConnected)
            from.lastAnswer?.let { present { FlatInJourneySays.addLastAnswer(to, it) } }
            FlatInJourneySays.endInJourneySays(to)
        }
        SaysOfJourney.CannotReadMemory -> {
            FlatInJourneySays.startInJourneySays(to)
            FlatInJourneySays.addVariant(to, FlatInJourneySaysVariant.CannotReadMemory)
            FlatInJourneySays.endInJourneySays(to)
        }
        is SaysOfJourney.CannotRead -> {
            val service = text(from.service)
            FlatInJourneySays.startInJourneySays(to)
            FlatInJourneySays.addVariant(to, FlatInJourneySaysVariant.CannotRead)
            FlatInJourneySays.addService(to, service)
            FlatInJourneySays.endInJourneySays(to)
        }
        is SaysOfJourney.DoesntRun -> {
            val service = text(from.service)
            FlatInJourneySays.startInJourneySays(to)
            FlatInJourneySays.addVariant(to, FlatInJourneySaysVariant.DoesntRun)
            FlatInJourneySays.addService(to, service)
            FlatInJourneySays.endInJourneySays(to)
        }
        SaysOfJourney.CannotTakeIt -> {
            FlatInJourneySays.startInJourneySays(to)
            FlatInJourneySays.addVariant(to, FlatInJourneySaysVariant.CannotTakeIt)
            FlatInJourneySays.endInJourneySays(to)
        }
    }

    fun inJourneyCosts(from: CostsOfJourney): Int {
        val outOfReach = from.outOfReach?.let { inJourneyOutOfReach(it) } ?: 0
        val waitsFor = places(from.waitsFor) { text(it) }
        FlatInJourneyCosts.startInJourneyCosts(to)
        FlatInJourneyCosts.addIsNotConnected(to, from.isNotConnected)
        FlatInJourneyCosts.addOutOfReach(to, outOfReach)
        FlatInJourneyCosts.addWaitsFor(to, waitsFor)
        return FlatInJourneyCosts.endInJourneyCosts(to)
    }

    fun inJourneyOutOfReach(from: OutOfReachOfJourney): Int = when (from) {
        OutOfReachOfJourney.NotPaired -> {
            FlatInJourneyOutOfReach.startInJourneyOutOfReach(to)
            FlatInJourneyOutOfReach.addVariant(to, FlatInJourneyOutOfReachVariant.NotPaired)
            FlatInJourneyOutOfReach.endInJourneyOutOfReach(to)
        }
        OutOfReachOfJourney.MaybeNotPaired -> {
            FlatInJourneyOutOfReach.startInJourneyOutOfReach(to)
            FlatInJourneyOutOfReach.addVariant(to, FlatInJourneyOutOfReachVariant.MaybeNotPaired)
            FlatInJourneyOutOfReach.endInJourneyOutOfReach(to)
        }
        is OutOfReachOfJourney.TooOld -> {
            FlatInJourneyOutOfReach.startInJourneyOutOfReach(to)
            FlatInJourneyOutOfReach.addVariant(to, FlatInJourneyOutOfReachVariant.TooOld)
            FlatInJourneyOutOfReach.addOlder(to, from.older.ordinal)
            FlatInJourneyOutOfReach.endInJourneyOutOfReach(to)
        }
    }

    fun inJourneyPicked(from: PickedOfJourney): Int {
        val member = text(from.member)
        FlatInJourneyPicked.startInJourneyPicked(to)
        FlatInJourneyPicked.addMember(to, member)
        FlatInJourneyPicked.addStamp(to, from.stamp.number)
        FlatInJourneyPicked.addCanStart(to, from.canStart)
        return FlatInJourneyPicked.endInJourneyPicked(to)
    }

    fun inJourneyCard(from: CardOfJourney): Int {
        val cut = text(from.cut)
        val itsFrom = from.from?.let { all.views.computerName(it) } ?: 0
        val itsTo = from.to?.let { all.views.computerName(it) } ?: 0
        val state = inJourneyCardState(from.state)
        FlatInJourneyCard.startInJourneyCard(to)
        FlatInJourneyCard.addCut(to, cut)
        FlatInJourneyCard.addFrom(to, itsFrom)
        FlatInJourneyCard.addTo(to, itsTo)
        FlatInJourneyCard.addState(to, state)
        return FlatInJourneyCard.endInJourneyCard(to)
    }

    fun inJourneyCardState(from: CardStateOfJourney): Int = when (from) {
        is CardStateOfJourney.Moves -> {
            val steps = places(from.steps) { inJourneyStep(it) }
            val stuck = from.stuck?.let { inJourneyStuck(it) } ?: 0
            FlatInJourneyCardState.startInJourneyCardState(to)
            FlatInJourneyCardState.addVariant(to, FlatInJourneyCardStateVariant.Moves)
            FlatInJourneyCardState.addSteps(to, steps)
            FlatInJourneyCardState.addStuck(to, stuck)
            FlatInJourneyCardState.addStop(to, from.stop.ordinal)
            FlatInJourneyCardState.endInJourneyCardState(to)
        }
        is CardStateOfJourney.StopIsStuck -> {
            val service = from.service?.let { text(it) } ?: 0
            FlatInJourneyCardState.startInJourneyCardState(to)
            FlatInJourneyCardState.addVariant(to, FlatInJourneyCardStateVariant.StopIsStuck)
            FlatInJourneyCardState.addService(to, service)
            FlatInJourneyCardState.endInJourneyCardState(to)
        }
        is CardStateOfJourney.Moved -> {
            val losses = places(from.losses) { inJourneyLoss(it) }
            val warnings = places(from.warnings) { text(it) }
            FlatInJourneyCardState.startInJourneyCardState(to)
            FlatInJourneyCardState.addVariant(to, FlatInJourneyCardStateVariant.Moved)
            from.isPaired?.let { present { FlatInJourneyCardState.addIsPaired(to, it) } }
            FlatInJourneyCardState.addLosses(to, losses)
            FlatInJourneyCardState.addWarnings(to, warnings)
            FlatInJourneyCardState.endInJourneyCardState(to)
        }
        is CardStateOfJourney.Stopped -> {
            val why = inJourneyWhyStopped(from.why)
            val details = from.details?.let { text(it) } ?: 0
            FlatInJourneyCardState.startInJourneyCardState(to)
            FlatInJourneyCardState.addVariant(to, FlatInJourneyCardStateVariant.Stopped)
            FlatInJourneyCardState.addWhy(to, why)
            FlatInJourneyCardState.addDetails(to, details)
            FlatInJourneyCardState.endInJourneyCardState(to)
        }
    }

    fun inJourneyStep(from: StepOfJourney): Int {
        val note = from.note?.let { inJourneyStepNote(it) } ?: 0
        FlatInJourneyStep.startInJourneyStep(to)
        FlatInJourneyStep.addWhat(to, from.what.ordinal)
        FlatInJourneyStep.addMark(to, from.mark.ordinal)
        FlatInJourneyStep.addNote(to, note)
        return FlatInJourneyStep.endInJourneyStep(to)
    }

    fun inJourneyStepNote(from: StepNoteOfJourney): Int = when (from) {
        StepNoteOfJourney.NotConnected -> {
            FlatInJourneyStepNote.startInJourneyStepNote(to)
            FlatInJourneyStepNote.addVariant(to, FlatInJourneyStepNoteVariant.NotConnected)
            FlatInJourneyStepNote.endInJourneyStepNote(to)
        }
        is StepNoteOfJourney.GetsReady -> {
            val service = text(from.service)
            FlatInJourneyStepNote.startInJourneyStepNote(to)
            FlatInJourneyStepNote.addVariant(to, FlatInJourneyStepNoteVariant.GetsReady)
            FlatInJourneyStepNote.addService(to, service)
            FlatInJourneyStepNote.endInJourneyStepNote(to)
        }
        is StepNoteOfJourney.WaitsFor -> {
            val service = text(from.service)
            FlatInJourneyStepNote.startInJourneyStepNote(to)
            FlatInJourneyStepNote.addVariant(to, FlatInJourneyStepNoteVariant.WaitsFor)
            FlatInJourneyStepNote.addService(to, service)
            FlatInJourneyStepNote.endInJourneyStepNote(to)
        }
        StepNoteOfJourney.CannotReachIt -> {
            FlatInJourneyStepNote.startInJourneyStepNote(to)
            FlatInJourneyStepNote.addVariant(to, FlatInJourneyStepNoteVariant.CannotReachIt)
            FlatInJourneyStepNote.endInJourneyStepNote(to)
        }
        StepNoteOfJourney.Waits -> {
            FlatInJourneyStepNote.startInJourneyStepNote(to)
            FlatInJourneyStepNote.addVariant(to, FlatInJourneyStepNoteVariant.Waits)
            FlatInJourneyStepNote.endInJourneyStepNote(to)
        }
    }

    fun inJourneyStuck(from: StuckOfJourney): Int = when (from) {
        is StuckOfJourney.CouldntTakeOver -> {
            val service = text(from.service)
            FlatInJourneyStuck.startInJourneyStuck(to)
            FlatInJourneyStuck.addVariant(to, FlatInJourneyStuckVariant.CouldntTakeOver)
            FlatInJourneyStuck.addService(to, service)
            FlatInJourneyStuck.endInJourneyStuck(to)
        }
        is StuckOfJourney.BrokeItsWord -> {
            val service = text(from.service)
            FlatInJourneyStuck.startInJourneyStuck(to)
            FlatInJourneyStuck.addVariant(to, FlatInJourneyStuckVariant.BrokeItsWord)
            FlatInJourneyStuck.addService(to, service)
            FlatInJourneyStuck.endInJourneyStuck(to)
        }
        StuckOfJourney.WaitsForRepair -> {
            FlatInJourneyStuck.startInJourneyStuck(to)
            FlatInJourneyStuck.addVariant(to, FlatInJourneyStuckVariant.WaitsForRepair)
            FlatInJourneyStuck.endInJourneyStuck(to)
        }
    }

    fun inJourneyLoss(from: LossOfJourney): Int {
        val service = text(from.service)
        val what = inJourneyLost(from.what)
        FlatInJourneyLoss.startInJourneyLoss(to)
        FlatInJourneyLoss.addService(to, service)
        FlatInJourneyLoss.addWhat(to, what)
        return FlatInJourneyLoss.endInJourneyLoss(to)
    }

    fun inJourneyLost(from: LostOfJourney): Int = when (from) {
        LostOfJourney.StayedBehind -> {
            FlatInJourneyLost.startInJourneyLost(to)
            FlatInJourneyLost.addVariant(to, FlatInJourneyLostVariant.StayedBehind)
            FlatInJourneyLost.endInJourneyLost(to)
        }
        is LostOfJourney.NotCarried -> {
            FlatInJourneyLost.startInJourneyLost(to)
            FlatInJourneyLost.addVariant(to, FlatInJourneyLostVariant.NotCarried)
            FlatInJourneyLost.addCount(to, from.count)
            FlatInJourneyLost.endInJourneyLost(to)
        }
    }

    fun inJourneyWhyStopped(from: WhyStoppedOfJourney): Int = when (from) {
        WhyStoppedOfJourney.ByPerson -> {
            FlatInJourneyWhyStopped.startInJourneyWhyStopped(to)
            FlatInJourneyWhyStopped.addVariant(to, FlatInJourneyWhyStoppedVariant.ByPerson)
            FlatInJourneyWhyStopped.endInJourneyWhyStopped(to)
        }
        WhyStoppedOfJourney.CouldntFinish -> {
            FlatInJourneyWhyStopped.startInJourneyWhyStopped(to)
            FlatInJourneyWhyStopped.addVariant(to, FlatInJourneyWhyStoppedVariant.CouldntFinish)
            FlatInJourneyWhyStopped.endInJourneyWhyStopped(to)
        }
        is WhyStoppedOfJourney.ByService -> {
            val service = text(from.service)
            FlatInJourneyWhyStopped.startInJourneyWhyStopped(to)
            FlatInJourneyWhyStopped.addVariant(to, FlatInJourneyWhyStoppedVariant.ByService)
            FlatInJourneyWhyStopped.addService(to, service)
            FlatInJourneyWhyStopped.addSaid(to, from.said.ordinal)
            FlatInJourneyWhyStopped.endInJourneyWhyStopped(to)
        }
    }
}

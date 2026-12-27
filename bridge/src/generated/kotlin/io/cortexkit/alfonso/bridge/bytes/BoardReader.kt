// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.Bead
import io.cortexkit.alfonso.bridge.BoardLane
import io.cortexkit.alfonso.bridge.ChainEnd
import io.cortexkit.alfonso.bridge.ChainTarget
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Item
import io.cortexkit.alfonso.bridge.Meta
import io.cortexkit.alfonso.bridge.OwnWords
import io.cortexkit.alfonso.bridge.Parked
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.Running
import io.cortexkit.alfonso.bridge.Target
import io.cortexkit.alfonso.bridge.WhichFonso
import io.cortexkit.alfonso.bridge.WorkKind
import io.cortexkit.alfonso.bridge.flat.BoardLane as FlatBoardLane
import io.cortexkit.alfonso.bridge.flat.ChainEnd as FlatChainEnd
import io.cortexkit.alfonso.bridge.flat.ChainTarget as FlatChainTarget
import io.cortexkit.alfonso.bridge.flat.ChainTargetVariant as FlatChainTargetVariant
import io.cortexkit.alfonso.bridge.flat.InWordsStyledText as FlatInWordsStyledText
import io.cortexkit.alfonso.bridge.flat.Item as FlatItem
import io.cortexkit.alfonso.bridge.flat.Meta as FlatMeta
import io.cortexkit.alfonso.bridge.flat.MetaVariant as FlatMetaVariant
import io.cortexkit.alfonso.bridge.flat.Parked as FlatParked
import io.cortexkit.alfonso.bridge.flat.Running as FlatRunning
import io.cortexkit.alfonso.bridge.flat.Target as FlatTarget
import io.cortexkit.alfonso.bridge.flat.TargetVariant as FlatTargetVariant
import io.cortexkit.alfonso.bridge.flat.WhichFonso as FlatWhichFonso
import io.cortexkit.alfonso.bridge.flat.WorkKind as FlatWorkKind
import io.cortexkit.alfonso.bridge.flat.WorkKindVariant as FlatWorkKindVariant

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class BoardReader(private val all: DownReader) {
    private val boardLaneItems = FlatItem()
    private val boardLaneRunning = FlatRunning()
    private val boardLaneStatus = FlatInWordsStyledText()
    private val chainEndTarget = FlatChainTarget()
    private val chainTargetFonsoFonso = FlatWhichFonso()
    private val chainTargetQuestionParked = FlatParked()
    private val itemChainEnd = FlatChainEnd()
    private val itemFollowUp = FlatInWordsStyledText()
    private val itemMeta = FlatMeta()
    private val itemText = FlatInWordsStyledText()
    private val metaWaitEndedTarget = FlatTarget()
    private val metaWaitsTarget = FlatTarget()
    private val runningKind = FlatWorkKind()
    private val targetFonsoFonso = FlatWhichFonso()
    private val targetYourAnswerParked = FlatParked()

    fun boardLane(from: FlatBoardLane): BoardLane = BoardLane(
        id = from.id(),
        title = OwnWords(from.title()),
        status = from.status(boardLaneStatus)?.let { all.words.inWordsStyledText(it) },
        changedAt = if (from.hasChangedAt()) from.changedAt() else null,
        startsOpen = from.startsOpen(),
        waitsForYou = from.waitsForYou(),
        overdue = from.overdue(),
        finished = from.finished(),
        unreadableItems = from.unreadableItems(),
        running = list(from.runningLength()) { running(from.running(boardLaneRunning, it)) },
        items = list(from.itemsLength()) { item(from.items(boardLaneItems, it)) },
    )

    fun running(from: FlatRunning): Running = Running(
        kind = workKind(from.kind(runningKind)),
        count = from.count(),
    )

    fun workKind(from: FlatWorkKind): WorkKind = when (val variant = from.variant()) {
        FlatWorkKindVariant.Worker -> WorkKind.Worker
        FlatWorkKindVariant.Consult -> WorkKind.Consult
        FlatWorkKindVariant.Other -> WorkKind.Other(word = from.word())
        else -> throw BadBytes("WorkKind $variant")
    }

    fun item(from: FlatItem): Item = Item(
        id = from.id(),
        text = all.words.inWordsStyledText(from.text(itemText)),
        bead = bead(from.bead()),
        meta = meta(from.meta(itemMeta)),
        chainEnd = from.chainEnd(itemChainEnd)?.let { chainEnd(it) },
        followUp = from.followUp(itemFollowUp)?.let { all.words.inWordsStyledText(it) },
    )

    fun bead(number: Int): Bead = Bead.entries[number]

    fun meta(from: FlatMeta): Meta = when (val variant = from.variant()) {
        FlatMetaVariant.Waits -> Meta.Waits(
            target = target(from.target(metaWaitsTarget)),
            since = if (from.hasSince()) from.since() else null,
        )
        FlatMetaVariant.WaitEnded -> Meta.WaitEnded(
            target = target(from.target(metaWaitEndedTarget)),
            since = if (from.hasSince()) from.since() else null,
            removed = from.removed(),
        )
        FlatMetaVariant.Due -> Meta.Due(at = from.at(), overdue = from.overdue())
        FlatMetaVariant.ChangedAt -> Meta.ChangedAt(at = from.at())
        FlatMetaVariant.Nothing -> Meta.Nothing
        else -> throw BadBytes("Meta $variant")
    }

    fun target(from: FlatTarget): Target = when (val variant = from.variant()) {
        FlatTargetVariant.YourAnswer -> Target.YourAnswer(
            question = from.question()?.let { QuestionId(it) },
            parked = from.parked(targetYourAnswerParked)?.let { parked(it) },
        )
        FlatTargetVariant.Described -> Target.Described(words = OwnWords(from.words()))
        FlatTargetVariant.Outside -> Target.Outside
        FlatTargetVariant.Fonso -> Target.Fonso(fonso = whichFonso(from.fonso(targetFonsoFonso)))
        FlatTargetVariant.Worker -> Target.Worker
        FlatTargetVariant.Consult -> Target.Consult
        FlatTargetVariant.Ci -> Target.Ci
        FlatTargetVariant.Timer -> Target.Timer
        FlatTargetVariant.GitHub -> Target.GitHub
        FlatTargetVariant.Git -> Target.Git
        FlatTargetVariant.File -> Target.File
        FlatTargetVariant.Watcher -> Target.Watcher
        else -> throw BadBytes("Target $variant")
    }

    fun parked(from: FlatParked): Parked = Parked(
        since = if (from.hasSince()) from.since() else null,
    )

    fun whichFonso(from: FlatWhichFonso): WhichFonso = WhichFonso(
        id = from.id()?.let { FonsoId(it) },
        name = from.name(),
    )

    fun chainEnd(from: FlatChainEnd): ChainEnd = ChainEnd(
        target = chainTarget(from.target(chainEndTarget)),
        since = if (from.hasSince()) from.since() else null,
    )

    fun chainTarget(from: FlatChainTarget): ChainTarget = when (val variant = from.variant()) {
        FlatChainTargetVariant.Question -> ChainTarget.Question(
            question = QuestionId(from.question()),
            parked = from.parked(chainTargetQuestionParked)?.let { parked(it) },
        )
        FlatChainTargetVariant.Fonso -> ChainTarget.Fonso(fonso = whichFonso(from.fonso(chainTargetFonsoFonso)))
        else -> throw BadBytes("ChainTarget $variant")
    }
}

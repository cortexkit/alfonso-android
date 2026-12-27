// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.BoardLane
import io.cortexkit.alfonso.bridge.ChainEnd
import io.cortexkit.alfonso.bridge.ChainTarget
import io.cortexkit.alfonso.bridge.Item
import io.cortexkit.alfonso.bridge.Meta
import io.cortexkit.alfonso.bridge.Parked
import io.cortexkit.alfonso.bridge.Running
import io.cortexkit.alfonso.bridge.Target
import io.cortexkit.alfonso.bridge.WhichFonso
import io.cortexkit.alfonso.bridge.WorkKind
import io.cortexkit.alfonso.bridge.flat.BoardLane as FlatBoardLane
import io.cortexkit.alfonso.bridge.flat.ChainEnd as FlatChainEnd
import io.cortexkit.alfonso.bridge.flat.ChainTarget as FlatChainTarget
import io.cortexkit.alfonso.bridge.flat.ChainTargetVariant as FlatChainTargetVariant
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

/** Each function puts one value into the buffer and returns its place there. */
internal class BoardDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun boardLane(from: BoardLane): Int {
        val id = text(from.id)
        val title = text(from.title.text)
        val status = from.status?.let { all.words.inWordsStyledText(it) } ?: 0
        val running = places(from.running) { running(it) }
        val items = places(from.items) { item(it) }
        FlatBoardLane.startBoardLane(to)
        FlatBoardLane.addId(to, id)
        FlatBoardLane.addTitle(to, title)
        FlatBoardLane.addStatus(to, status)
        from.changedAt?.let { present { FlatBoardLane.addChangedAt(to, it) } }
        FlatBoardLane.addStartsOpen(to, from.startsOpen)
        FlatBoardLane.addWaitsForYou(to, from.waitsForYou)
        FlatBoardLane.addOverdue(to, from.overdue)
        FlatBoardLane.addFinished(to, from.finished)
        FlatBoardLane.addUnreadableItems(to, from.unreadableItems)
        FlatBoardLane.addRunning(to, running)
        FlatBoardLane.addItems(to, items)
        return FlatBoardLane.endBoardLane(to)
    }

    fun running(from: Running): Int {
        val kind = workKind(from.kind)
        FlatRunning.startRunning(to)
        FlatRunning.addKind(to, kind)
        FlatRunning.addCount(to, from.count)
        return FlatRunning.endRunning(to)
    }

    fun workKind(from: WorkKind): Int = when (from) {
        WorkKind.Worker -> {
            FlatWorkKind.startWorkKind(to)
            FlatWorkKind.addVariant(to, FlatWorkKindVariant.Worker)
            FlatWorkKind.endWorkKind(to)
        }
        WorkKind.Consult -> {
            FlatWorkKind.startWorkKind(to)
            FlatWorkKind.addVariant(to, FlatWorkKindVariant.Consult)
            FlatWorkKind.endWorkKind(to)
        }
        is WorkKind.Other -> {
            val word = text(from.word)
            FlatWorkKind.startWorkKind(to)
            FlatWorkKind.addVariant(to, FlatWorkKindVariant.Other)
            FlatWorkKind.addWord(to, word)
            FlatWorkKind.endWorkKind(to)
        }
    }

    fun item(from: Item): Int {
        val id = text(from.id)
        val text = all.words.inWordsStyledText(from.text)
        val meta = meta(from.meta)
        val chainEnd = from.chainEnd?.let { chainEnd(it) } ?: 0
        val followUp = from.followUp?.let { all.words.inWordsStyledText(it) } ?: 0
        FlatItem.startItem(to)
        FlatItem.addId(to, id)
        FlatItem.addText(to, text)
        FlatItem.addBead(to, from.bead.ordinal)
        FlatItem.addMeta(to, meta)
        FlatItem.addChainEnd(to, chainEnd)
        FlatItem.addFollowUp(to, followUp)
        return FlatItem.endItem(to)
    }

    fun meta(from: Meta): Int = when (from) {
        is Meta.Waits -> {
            val target = target(from.target)
            FlatMeta.startMeta(to)
            FlatMeta.addVariant(to, FlatMetaVariant.Waits)
            FlatMeta.addTarget(to, target)
            from.since?.let { present { FlatMeta.addSince(to, it) } }
            FlatMeta.endMeta(to)
        }
        is Meta.WaitEnded -> {
            val target = target(from.target)
            FlatMeta.startMeta(to)
            FlatMeta.addVariant(to, FlatMetaVariant.WaitEnded)
            FlatMeta.addTarget(to, target)
            from.since?.let { present { FlatMeta.addSince(to, it) } }
            FlatMeta.addRemoved(to, from.removed)
            FlatMeta.endMeta(to)
        }
        is Meta.Due -> {
            FlatMeta.startMeta(to)
            FlatMeta.addVariant(to, FlatMetaVariant.Due)
            FlatMeta.addAt(to, from.at)
            FlatMeta.addOverdue(to, from.overdue)
            FlatMeta.endMeta(to)
        }
        is Meta.ChangedAt -> {
            FlatMeta.startMeta(to)
            FlatMeta.addVariant(to, FlatMetaVariant.ChangedAt)
            FlatMeta.addAt(to, from.at)
            FlatMeta.endMeta(to)
        }
        Meta.Nothing -> {
            FlatMeta.startMeta(to)
            FlatMeta.addVariant(to, FlatMetaVariant.Nothing)
            FlatMeta.endMeta(to)
        }
    }

    fun target(from: Target): Int = when (from) {
        is Target.YourAnswer -> {
            val question = from.question?.let { text(it.text) } ?: 0
            val parked = from.parked?.let { parked(it) } ?: 0
            FlatTarget.startTarget(to)
            FlatTarget.addVariant(to, FlatTargetVariant.YourAnswer)
            FlatTarget.addQuestion(to, question)
            FlatTarget.addParked(to, parked)
            FlatTarget.endTarget(to)
        }
        is Target.Described -> {
            val words = text(from.words.text)
            FlatTarget.startTarget(to)
            FlatTarget.addVariant(to, FlatTargetVariant.Described)
            FlatTarget.addWords(to, words)
            FlatTarget.endTarget(to)
        }
        Target.Outside -> {
            FlatTarget.startTarget(to)
            FlatTarget.addVariant(to, FlatTargetVariant.Outside)
            FlatTarget.endTarget(to)
        }
        is Target.Fonso -> {
            val fonso = whichFonso(from.fonso)
            FlatTarget.startTarget(to)
            FlatTarget.addVariant(to, FlatTargetVariant.Fonso)
            FlatTarget.addFonso(to, fonso)
            FlatTarget.endTarget(to)
        }
        Target.Worker -> {
            FlatTarget.startTarget(to)
            FlatTarget.addVariant(to, FlatTargetVariant.Worker)
            FlatTarget.endTarget(to)
        }
        Target.Consult -> {
            FlatTarget.startTarget(to)
            FlatTarget.addVariant(to, FlatTargetVariant.Consult)
            FlatTarget.endTarget(to)
        }
        Target.Ci -> {
            FlatTarget.startTarget(to)
            FlatTarget.addVariant(to, FlatTargetVariant.Ci)
            FlatTarget.endTarget(to)
        }
        Target.Timer -> {
            FlatTarget.startTarget(to)
            FlatTarget.addVariant(to, FlatTargetVariant.Timer)
            FlatTarget.endTarget(to)
        }
        Target.GitHub -> {
            FlatTarget.startTarget(to)
            FlatTarget.addVariant(to, FlatTargetVariant.GitHub)
            FlatTarget.endTarget(to)
        }
        Target.Git -> {
            FlatTarget.startTarget(to)
            FlatTarget.addVariant(to, FlatTargetVariant.Git)
            FlatTarget.endTarget(to)
        }
        Target.File -> {
            FlatTarget.startTarget(to)
            FlatTarget.addVariant(to, FlatTargetVariant.File)
            FlatTarget.endTarget(to)
        }
        Target.Watcher -> {
            FlatTarget.startTarget(to)
            FlatTarget.addVariant(to, FlatTargetVariant.Watcher)
            FlatTarget.endTarget(to)
        }
    }

    fun parked(from: Parked): Int {
        FlatParked.startParked(to)
        from.since?.let { present { FlatParked.addSince(to, it) } }
        return FlatParked.endParked(to)
    }

    fun whichFonso(from: WhichFonso): Int {
        val id = from.id?.let { text(it.text) } ?: 0
        val name = from.name?.let { text(it) } ?: 0
        FlatWhichFonso.startWhichFonso(to)
        FlatWhichFonso.addId(to, id)
        FlatWhichFonso.addName(to, name)
        return FlatWhichFonso.endWhichFonso(to)
    }

    fun chainEnd(from: ChainEnd): Int {
        val target = chainTarget(from.target)
        FlatChainEnd.startChainEnd(to)
        FlatChainEnd.addTarget(to, target)
        from.since?.let { present { FlatChainEnd.addSince(to, it) } }
        return FlatChainEnd.endChainEnd(to)
    }

    fun chainTarget(from: ChainTarget): Int = when (from) {
        is ChainTarget.Question -> {
            val question = text(from.question.text)
            val parked = from.parked?.let { parked(it) } ?: 0
            FlatChainTarget.startChainTarget(to)
            FlatChainTarget.addVariant(to, FlatChainTargetVariant.Question)
            FlatChainTarget.addQuestion(to, question)
            FlatChainTarget.addParked(to, parked)
            FlatChainTarget.endChainTarget(to)
        }
        is ChainTarget.Fonso -> {
            val fonso = whichFonso(from.fonso)
            FlatChainTarget.startChainTarget(to)
            FlatChainTarget.addVariant(to, FlatChainTargetVariant.Fonso)
            FlatChainTarget.addFonso(to, fonso)
            FlatChainTarget.endChainTarget(to)
        }
    }
}

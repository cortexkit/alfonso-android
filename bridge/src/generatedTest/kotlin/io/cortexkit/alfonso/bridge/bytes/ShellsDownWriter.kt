// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InShellsCommands as FlatInShellsCommands
import io.cortexkit.alfonso.bridge.flat.InShellsCopied as FlatInShellsCopied
import io.cortexkit.alfonso.bridge.flat.InShellsCopiedVariant as FlatInShellsCopiedVariant
import io.cortexkit.alfonso.bridge.flat.InShellsEnd as FlatInShellsEnd
import io.cortexkit.alfonso.bridge.flat.InShellsHead as FlatInShellsHead
import io.cortexkit.alfonso.bridge.flat.InShellsHow as FlatInShellsHow
import io.cortexkit.alfonso.bridge.flat.InShellsHowVariant as FlatInShellsHowVariant
import io.cortexkit.alfonso.bridge.flat.InShellsPlace as FlatInShellsPlace
import io.cortexkit.alfonso.bridge.flat.InShellsPlaceVariant as FlatInShellsPlaceVariant
import io.cortexkit.alfonso.bridge.flat.InShellsShellOutput as FlatInShellsShellOutput
import io.cortexkit.alfonso.bridge.flat.InShellsShellPage as FlatInShellsShellPage
import io.cortexkit.alfonso.bridge.flat.InShellsShellRow as FlatInShellsShellRow
import io.cortexkit.alfonso.bridge.flat.InShellsStepLine as FlatInShellsStepLine
import io.cortexkit.alfonso.bridge.flat.InShellsStepLines as FlatInShellsStepLines
import io.cortexkit.alfonso.bridge.flat.InShellsText as FlatInShellsText
import io.cortexkit.alfonso.bridge.flat.InShellsTextId as FlatInShellsTextId
import io.cortexkit.alfonso.bridge.flat.InShellsTextIdVariant as FlatInShellsTextIdVariant
import io.cortexkit.alfonso.bridge.flat.InShellsWhat as FlatInShellsWhat
import io.cortexkit.alfonso.bridge.flat.InShellsWhatVariant as FlatInShellsWhatVariant
import io.cortexkit.alfonso.bridge.flat.InShellsWho as FlatInShellsWho
import io.cortexkit.alfonso.bridge.flat.InShellsWhoVariant as FlatInShellsWhoVariant
import io.cortexkit.alfonso.bridge.flat.PairOfU32AndU32 as FlatPairOfU32AndU32
import io.cortexkit.alfonso.bridge.shells.Commands as CommandsOfShells
import io.cortexkit.alfonso.bridge.shells.Copied as CopiedOfShells
import io.cortexkit.alfonso.bridge.shells.End as EndOfShells
import io.cortexkit.alfonso.bridge.shells.Head as HeadOfShells
import io.cortexkit.alfonso.bridge.shells.How as HowOfShells
import io.cortexkit.alfonso.bridge.shells.Place as PlaceOfShells
import io.cortexkit.alfonso.bridge.shells.ShellOutput as ShellOutputOfShells
import io.cortexkit.alfonso.bridge.shells.ShellPage as ShellPageOfShells
import io.cortexkit.alfonso.bridge.shells.ShellRow as ShellRowOfShells
import io.cortexkit.alfonso.bridge.shells.StepLine as StepLineOfShells
import io.cortexkit.alfonso.bridge.shells.StepLines as StepLinesOfShells
import io.cortexkit.alfonso.bridge.shells.Text as TextOfShells
import io.cortexkit.alfonso.bridge.shells.TextId as TextIdOfShells
import io.cortexkit.alfonso.bridge.shells.What as WhatOfShells
import io.cortexkit.alfonso.bridge.shells.Who as WhoOfShells

/** Each function puts one value into the buffer and returns its place there. */
internal class ShellsDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inShellsCopied(from: CopiedOfShells): Int = when (from) {
        is CopiedOfShells.Text -> {
            val text = text(from.text)
            FlatInShellsCopied.startInShellsCopied(to)
            FlatInShellsCopied.addVariant(to, FlatInShellsCopiedVariant.Text)
            FlatInShellsCopied.addText(to, text)
            FlatInShellsCopied.addMissing(to, from.missing)
            FlatInShellsCopied.endInShellsCopied(to)
        }
        is CopiedOfShells.TooLarge -> {
            FlatInShellsCopied.startInShellsCopied(to)
            FlatInShellsCopied.addVariant(to, FlatInShellsCopiedVariant.TooLarge)
            FlatInShellsCopied.addBytes(to, from.bytes)
            FlatInShellsCopied.endInShellsCopied(to)
        }
    }

    fun inShellsText(from: TextOfShells): Int {
        val id = inShellsTextId(from.id)
        val whole = from.whole?.let { text(it) } ?: 0
        FlatInShellsText.startInShellsText(to)
        FlatInShellsText.addId(to, id)
        FlatInShellsText.addNumber(to, from.number)
        FlatInShellsText.addFirst(to, from.first)
        FlatInShellsText.addLines(to, from.lines)
        FlatInShellsText.addBytes(to, from.bytes)
        FlatInShellsText.addWhole(to, whole)
        return FlatInShellsText.endInShellsText(to)
    }

    fun inShellsTextId(from: TextIdOfShells): Int = when (from) {
        TextIdOfShells.Command -> {
            FlatInShellsTextId.startInShellsTextId(to)
            FlatInShellsTextId.addVariant(to, FlatInShellsTextIdVariant.Command)
            FlatInShellsTextId.endInShellsTextId(to)
        }
        TextIdOfShells.About -> {
            FlatInShellsTextId.startInShellsTextId(to)
            FlatInShellsTextId.addVariant(to, FlatInShellsTextIdVariant.About)
            FlatInShellsTextId.endInShellsTextId(to)
        }
        is TextIdOfShells.Field -> {
            FlatInShellsTextId.startInShellsTextId(to)
            FlatInShellsTextId.addVariant(to, FlatInShellsTextIdVariant.Field)
            FlatInShellsTextId.addNumber(to, from.number)
            FlatInShellsTextId.endInShellsTextId(to)
        }
        TextIdOfShells.Arguments -> {
            FlatInShellsTextId.startInShellsTextId(to)
            FlatInShellsTextId.addVariant(to, FlatInShellsTextIdVariant.Arguments)
            FlatInShellsTextId.endInShellsTextId(to)
        }
        TextIdOfShells.Change -> {
            FlatInShellsTextId.startInShellsTextId(to)
            FlatInShellsTextId.addVariant(to, FlatInShellsTextIdVariant.Change)
            FlatInShellsTextId.endInShellsTextId(to)
        }
        TextIdOfShells.Output -> {
            FlatInShellsTextId.startInShellsTextId(to)
            FlatInShellsTextId.addVariant(to, FlatInShellsTextIdVariant.Output)
            FlatInShellsTextId.endInShellsTextId(to)
        }
    }

    fun inShellsEnd(from: EndOfShells): Int {
        val why = from.why?.let { text(it) } ?: 0
        FlatInShellsEnd.startInShellsEnd(to)
        from.code?.let { present { FlatInShellsEnd.addCode(to, it) } }
        from.signal?.let { present { FlatInShellsEnd.addSignal(to, it) } }
        FlatInShellsEnd.addWhy(to, why)
        from.at?.let { present { FlatInShellsEnd.addAt(to, it) } }
        return FlatInShellsEnd.endInShellsEnd(to)
    }

    fun inShellsStepLines(from: StepLinesOfShells): Int {
        val lines = places(from.lines) { inShellsStepLine(it) }
        FlatInShellsStepLines.startInShellsStepLines(to)
        FlatInShellsStepLines.addLines(to, lines)
        FlatInShellsStepLines.addMoreBefore(to, from.moreBefore)
        FlatInShellsStepLines.addMoreBehind(to, from.moreBehind)
        return FlatInShellsStepLines.endInShellsStepLines(to)
    }

    fun inShellsStepLine(from: StepLineOfShells): Int {
        val text = text(from.text)
        val what = inShellsWhat(from.what)
        FlatInShellsStepLine.startInShellsStepLine(to)
        FlatInShellsStepLine.addNumber(to, from.number)
        FlatInShellsStepLine.addText(to, text)
        FlatInShellsStepLine.addMissing(to, from.missing)
        FlatInShellsStepLine.addWhat(to, what)
        return FlatInShellsStepLine.endInShellsStepLine(to)
    }

    fun inShellsWhat(from: WhatOfShells): Int = when (from) {
        WhatOfShells.Plain -> {
            FlatInShellsWhat.startInShellsWhat(to)
            FlatInShellsWhat.addVariant(to, FlatInShellsWhatVariant.Plain)
            FlatInShellsWhat.endInShellsWhat(to)
        }
        is WhatOfShells.Head -> {
            val head = inShellsHead(from.head)
            FlatInShellsWhat.startInShellsWhat(to)
            FlatInShellsWhat.addVariant(to, FlatInShellsWhatVariant.Head)
            FlatInShellsWhat.addHead(to, head)
            FlatInShellsWhat.endInShellsWhat(to)
        }
        is WhatOfShells.Same -> {
            FlatInShellsWhat.startInShellsWhat(to)
            FlatInShellsWhat.addVariant(to, FlatInShellsWhatVariant.Same)
            from.old?.let { present { FlatInShellsWhat.addOld(to, it) } }
            from.new?.let { present { FlatInShellsWhat.addNewIt(to, it) } }
            FlatInShellsWhat.endInShellsWhat(to)
        }
        is WhatOfShells.Gone -> {
            FlatInShellsWhat.startInShellsWhat(to)
            FlatInShellsWhat.addVariant(to, FlatInShellsWhatVariant.Gone)
            from.line?.let { present { FlatInShellsWhat.addLine(to, it) } }
            FlatInShellsWhat.endInShellsWhat(to)
        }
        is WhatOfShells.New -> {
            FlatInShellsWhat.startInShellsWhat(to)
            FlatInShellsWhat.addVariant(to, FlatInShellsWhatVariant.New)
            from.line?.let { present { FlatInShellsWhat.addLine(to, it) } }
            FlatInShellsWhat.endInShellsWhat(to)
        }
        is WhatOfShells.GoneUnseen -> {
            FlatInShellsWhat.startInShellsWhat(to)
            FlatInShellsWhat.addVariant(to, FlatInShellsWhatVariant.GoneUnseen)
            FlatInShellsWhat.addFrom(to, from.from)
            FlatInShellsWhat.addTo(to, from.to)
            FlatInShellsWhat.endInShellsWhat(to)
        }
        WhatOfShells.Withheld -> {
            FlatInShellsWhat.startInShellsWhat(to)
            FlatInShellsWhat.addVariant(to, FlatInShellsWhatVariant.Withheld)
            FlatInShellsWhat.endInShellsWhat(to)
        }
        is WhatOfShells.Lost -> {
            FlatInShellsWhat.startInShellsWhat(to)
            FlatInShellsWhat.addVariant(to, FlatInShellsWhatVariant.Lost)
            FlatInShellsWhat.addBytes(to, from.bytes)
            FlatInShellsWhat.endInShellsWhat(to)
        }
    }

    fun inShellsHead(from: HeadOfShells): Int {
        val nth = pairOfU32AndU32(from.nth)
        val path = text(from.path)
        val itsTo = from.to?.let { text(it) } ?: 0
        val at = from.at?.let { text(it) } ?: 0
        FlatInShellsHead.startInShellsHead(to)
        FlatInShellsHead.addNth(to, nth)
        FlatInShellsHead.addPath(to, path)
        FlatInShellsHead.addTo(to, itsTo)
        FlatInShellsHead.addHow(to, from.how.ordinal)
        from.line?.let { present { FlatInShellsHead.addLine(to, it) } }
        FlatInShellsHead.addAt(to, at)
        FlatInShellsHead.addIsNumbered(to, from.isNumbered)
        FlatInShellsHead.addAdded(to, from.added)
        FlatInShellsHead.addRemoved(to, from.removed)
        return FlatInShellsHead.endInShellsHead(to)
    }

    fun inShellsCommands(from: CommandsOfShells): Int {
        val fonso = text(from.fonso)
        val rows = places(from.rows) { inShellsShellRow(it) }
        FlatInShellsCommands.startInShellsCommands(to)
        FlatInShellsCommands.addFonso(to, fonso)
        from.computer?.let { present { FlatInShellsCommands.addComputer(to, it.number) } }
        FlatInShellsCommands.addChoice(to, from.choice.ordinal)
        FlatInShellsCommands.addState(to, from.state.ordinal)
        FlatInShellsCommands.addIsSilent(to, from.isSilent)
        from.runs?.let { present { FlatInShellsCommands.addRuns(to, it) } }
        FlatInShellsCommands.addRows(to, rows)
        from.cut?.let { present { FlatInShellsCommands.addCut(to, it) } }
        return FlatInShellsCommands.endInShellsCommands(to)
    }

    fun inShellsShellRow(from: ShellRowOfShells): Int {
        val task = text(from.task)
        val title = from.title?.let { text(it) } ?: 0
        val command = text(from.command)
        val who = inShellsWho(from.who)
        val place = inShellsPlace(from.place)
        val how = inShellsHow(from.how)
        FlatInShellsShellRow.startInShellsShellRow(to)
        FlatInShellsShellRow.addTask(to, task)
        FlatInShellsShellRow.addTitle(to, title)
        FlatInShellsShellRow.addCommand(to, command)
        FlatInShellsShellRow.addWho(to, who)
        FlatInShellsShellRow.addPlace(to, place)
        FlatInShellsShellRow.addHow(to, how)
        FlatInShellsShellRow.addBegan(to, from.began)
        from.ended?.let { present { FlatInShellsShellRow.addEnded(to, it) } }
        return FlatInShellsShellRow.endInShellsShellRow(to)
    }

    fun inShellsWho(from: WhoOfShells): Int = when (from) {
        WhoOfShells.Fonso -> {
            FlatInShellsWho.startInShellsWho(to)
            FlatInShellsWho.addVariant(to, FlatInShellsWhoVariant.Fonso)
            FlatInShellsWho.endInShellsWho(to)
        }
        is WhoOfShells.Worker -> {
            val execution = from.execution?.let { text(it) } ?: 0
            val session = from.session?.let { text(it) } ?: 0
            FlatInShellsWho.startInShellsWho(to)
            FlatInShellsWho.addVariant(to, FlatInShellsWhoVariant.Worker)
            FlatInShellsWho.addExecution(to, execution)
            FlatInShellsWho.addSession(to, session)
            FlatInShellsWho.endInShellsWho(to)
        }
    }

    fun inShellsPlace(from: PlaceOfShells): Int = when (from) {
        PlaceOfShells.Computer -> {
            FlatInShellsPlace.startInShellsPlace(to)
            FlatInShellsPlace.addVariant(to, FlatInShellsPlaceVariant.Computer)
            FlatInShellsPlace.endInShellsPlace(to)
        }
        is PlaceOfShells.BuildServer -> {
            FlatInShellsPlace.startInShellsPlace(to)
            FlatInShellsPlace.addVariant(to, FlatInShellsPlaceVariant.BuildServer)
            from.phase?.let { present { FlatInShellsPlace.addPhase(to, it.ordinal) } }
            FlatInShellsPlace.endInShellsPlace(to)
        }
    }

    fun inShellsHow(from: HowOfShells): Int = when (from) {
        is HowOfShells.Running -> {
            FlatInShellsHow.startInShellsHow(to)
            FlatInShellsHow.addVariant(to, FlatInShellsHowVariant.Running)
            FlatInShellsHow.addSince(to, from.since)
            FlatInShellsHow.endInShellsHow(to)
        }
        is HowOfShells.Quiet -> {
            FlatInShellsHow.startInShellsHow(to)
            FlatInShellsHow.addVariant(to, FlatInShellsHowVariant.Quiet)
            FlatInShellsHow.addSince(to, from.since)
            FlatInShellsHow.endInShellsHow(to)
        }
        HowOfShells.Waiting -> {
            FlatInShellsHow.startInShellsHow(to)
            FlatInShellsHow.addVariant(to, FlatInShellsHowVariant.Waiting)
            FlatInShellsHow.endInShellsHow(to)
        }
        HowOfShells.Open -> {
            FlatInShellsHow.startInShellsHow(to)
            FlatInShellsHow.addVariant(to, FlatInShellsHowVariant.Open)
            FlatInShellsHow.endInShellsHow(to)
        }
        is HowOfShells.Exit -> {
            FlatInShellsHow.startInShellsHow(to)
            FlatInShellsHow.addVariant(to, FlatInShellsHowVariant.Exit)
            FlatInShellsHow.addNumber(to, from.number)
            FlatInShellsHow.endInShellsHow(to)
        }
        is HowOfShells.Signal -> {
            FlatInShellsHow.startInShellsHow(to)
            FlatInShellsHow.addVariant(to, FlatInShellsHowVariant.Signal)
            FlatInShellsHow.addNumber(to, from.number)
            FlatInShellsHow.endInShellsHow(to)
        }
        HowOfShells.Finished -> {
            FlatInShellsHow.startInShellsHow(to)
            FlatInShellsHow.addVariant(to, FlatInShellsHowVariant.Finished)
            FlatInShellsHow.endInShellsHow(to)
        }
        HowOfShells.TimedOut -> {
            FlatInShellsHow.startInShellsHow(to)
            FlatInShellsHow.addVariant(to, FlatInShellsHowVariant.TimedOut)
            FlatInShellsHow.endInShellsHow(to)
        }
        HowOfShells.Stopped -> {
            FlatInShellsHow.startInShellsHow(to)
            FlatInShellsHow.addVariant(to, FlatInShellsHowVariant.Stopped)
            FlatInShellsHow.endInShellsHow(to)
        }
        HowOfShells.StoppedByYou -> {
            FlatInShellsHow.startInShellsHow(to)
            FlatInShellsHow.addVariant(to, FlatInShellsHowVariant.StoppedByYou)
            FlatInShellsHow.endInShellsHow(to)
        }
        HowOfShells.Lost -> {
            FlatInShellsHow.startInShellsHow(to)
            FlatInShellsHow.addVariant(to, FlatInShellsHowVariant.Lost)
            FlatInShellsHow.endInShellsHow(to)
        }
        HowOfShells.Ended -> {
            FlatInShellsHow.startInShellsHow(to)
            FlatInShellsHow.addVariant(to, FlatInShellsHowVariant.Ended)
            FlatInShellsHow.endInShellsHow(to)
        }
    }

    fun inShellsShellPage(from: ShellPageOfShells): Int {
        val row = inShellsShellRow(from.row)
        val command = text(from.command)
        val output = from.output?.let { inShellsShellOutput(it) } ?: 0
        FlatInShellsShellPage.startInShellsShellPage(to)
        FlatInShellsShellPage.addRow(to, row)
        FlatInShellsShellPage.addCommand(to, command)
        FlatInShellsShellPage.addIsCommandCut(to, from.isCommandCut)
        FlatInShellsShellPage.addOutput(to, output)
        FlatInShellsShellPage.addHasNoOutput(to, from.hasNoOutput)
        FlatInShellsShellPage.addStop(to, from.stop.ordinal)
        from.said?.let { present { FlatInShellsShellPage.addSaid(to, it.ordinal) } }
        return FlatInShellsShellPage.endInShellsShellPage(to)
    }

    fun inShellsShellOutput(from: ShellOutputOfShells): Int {
        val text = inShellsText(from.text)
        FlatInShellsShellOutput.startInShellsShellOutput(to)
        FlatInShellsShellOutput.addText(to, text)
        FlatInShellsShellOutput.addIsScreen(to, from.isScreen)
        FlatInShellsShellOutput.addEarlier(to, from.earlier)
        return FlatInShellsShellOutput.endInShellsShellOutput(to)
    }

    private fun pairOfU32AndU32(from: Pair<Long, Long>): Int {
        FlatPairOfU32AndU32.startPairOfU32AndU32(to)
        FlatPairOfU32AndU32.addFirst(to, from.first)
        FlatPairOfU32AndU32.addSecond(to, from.second)
        return FlatPairOfU32AndU32.endPairOfU32AndU32(to)
    }
}

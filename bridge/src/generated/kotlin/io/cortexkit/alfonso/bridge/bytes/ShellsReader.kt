// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerId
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
import io.cortexkit.alfonso.bridge.shells.Changed as ChangedOfShells
import io.cortexkit.alfonso.bridge.shells.Choice as ChoiceOfShells
import io.cortexkit.alfonso.bridge.shells.Commands as CommandsOfShells
import io.cortexkit.alfonso.bridge.shells.Copied as CopiedOfShells
import io.cortexkit.alfonso.bridge.shells.End as EndOfShells
import io.cortexkit.alfonso.bridge.shells.Head as HeadOfShells
import io.cortexkit.alfonso.bridge.shells.How as HowOfShells
import io.cortexkit.alfonso.bridge.shells.ListState as ListStateOfShells
import io.cortexkit.alfonso.bridge.shells.Phase as PhaseOfShells
import io.cortexkit.alfonso.bridge.shells.Place as PlaceOfShells
import io.cortexkit.alfonso.bridge.shells.ShellOutput as ShellOutputOfShells
import io.cortexkit.alfonso.bridge.shells.ShellPage as ShellPageOfShells
import io.cortexkit.alfonso.bridge.shells.ShellRow as ShellRowOfShells
import io.cortexkit.alfonso.bridge.shells.StepLine as StepLineOfShells
import io.cortexkit.alfonso.bridge.shells.StepLines as StepLinesOfShells
import io.cortexkit.alfonso.bridge.shells.StopButton as StopButtonOfShells
import io.cortexkit.alfonso.bridge.shells.StopSaid as StopSaidOfShells
import io.cortexkit.alfonso.bridge.shells.Text as TextOfShells
import io.cortexkit.alfonso.bridge.shells.TextId as TextIdOfShells
import io.cortexkit.alfonso.bridge.shells.What as WhatOfShells
import io.cortexkit.alfonso.bridge.shells.Who as WhoOfShells

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ShellsReader(private val all: DownReader) {
    private val inShellsCommandsRows = FlatInShellsShellRow()
    private val inShellsHeadNth = FlatPairOfU32AndU32()
    private val inShellsShellOutputText = FlatInShellsText()
    private val inShellsShellPageOutput = FlatInShellsShellOutput()
    private val inShellsShellPageRow = FlatInShellsShellRow()
    private val inShellsShellRowHow = FlatInShellsHow()
    private val inShellsShellRowPlace = FlatInShellsPlace()
    private val inShellsShellRowWho = FlatInShellsWho()
    private val inShellsStepLineWhat = FlatInShellsWhat()
    private val inShellsStepLinesLines = FlatInShellsStepLine()
    private val inShellsTextId = FlatInShellsTextId()
    private val inShellsWhatHeadHead = FlatInShellsHead()

    fun inShellsCopied(from: FlatInShellsCopied): CopiedOfShells = when (val variant = from.variant()) {
        FlatInShellsCopiedVariant.Text -> CopiedOfShells.Text(text = from.text(), missing = from.missing())
        FlatInShellsCopiedVariant.TooLarge -> CopiedOfShells.TooLarge(bytes = from.bytes())
        else -> throw BadBytes("CopiedOfShells $variant")
    }

    fun inShellsText(from: FlatInShellsText): TextOfShells = TextOfShells(
        id = inShellsTextId(from.id(inShellsTextId)),
        number = from.number(),
        first = from.first(),
        lines = from.lines(),
        bytes = from.bytes(),
        whole = from.whole(),
    )

    fun inShellsTextId(from: FlatInShellsTextId): TextIdOfShells = when (val variant = from.variant()) {
        FlatInShellsTextIdVariant.Command -> TextIdOfShells.Command
        FlatInShellsTextIdVariant.About -> TextIdOfShells.About
        FlatInShellsTextIdVariant.Field -> TextIdOfShells.Field(number = from.number())
        FlatInShellsTextIdVariant.Arguments -> TextIdOfShells.Arguments
        FlatInShellsTextIdVariant.Change -> TextIdOfShells.Change
        FlatInShellsTextIdVariant.Output -> TextIdOfShells.Output
        else -> throw BadBytes("TextIdOfShells $variant")
    }

    fun inShellsEnd(from: FlatInShellsEnd): EndOfShells = EndOfShells(
        code = if (from.hasCode()) from.code() else null,
        signal = if (from.hasSignal()) from.signal() else null,
        why = from.why(),
        at = if (from.hasAt()) from.at() else null,
    )

    fun inShellsStepLines(from: FlatInShellsStepLines): StepLinesOfShells = StepLinesOfShells(
        lines = list(from.linesLength()) { inShellsStepLine(from.lines(inShellsStepLinesLines, it)) },
        moreBefore = from.moreBefore(),
        moreBehind = from.moreBehind(),
    )

    fun inShellsStepLine(from: FlatInShellsStepLine): StepLineOfShells = StepLineOfShells(
        number = from.number(),
        text = from.text(),
        missing = from.missing(),
        what = inShellsWhat(from.what(inShellsStepLineWhat)),
    )

    fun inShellsWhat(from: FlatInShellsWhat): WhatOfShells = when (val variant = from.variant()) {
        FlatInShellsWhatVariant.Plain -> WhatOfShells.Plain
        FlatInShellsWhatVariant.Head -> WhatOfShells.Head(head = inShellsHead(from.head(inShellsWhatHeadHead)))
        FlatInShellsWhatVariant.Same -> WhatOfShells.Same(
            old = if (from.hasOld()) from.old() else null,
            new = if (from.hasNewIt()) from.newIt() else null,
        )
        FlatInShellsWhatVariant.Gone -> WhatOfShells.Gone(line = if (from.hasLine()) from.line() else null)
        FlatInShellsWhatVariant.New -> WhatOfShells.New(line = if (from.hasLine()) from.line() else null)
        FlatInShellsWhatVariant.GoneUnseen -> WhatOfShells.GoneUnseen(from = from.from(), to = from.to())
        FlatInShellsWhatVariant.Withheld -> WhatOfShells.Withheld
        FlatInShellsWhatVariant.Lost -> WhatOfShells.Lost(bytes = from.bytes())
        else -> throw BadBytes("WhatOfShells $variant")
    }

    fun inShellsHead(from: FlatInShellsHead): HeadOfShells = HeadOfShells(
        nth = pairOfU32AndU32(from.nth(inShellsHeadNth)),
        path = from.path(),
        to = from.to(),
        how = inShellsChanged(from.how()),
        line = if (from.hasLine()) from.line() else null,
        at = from.at(),
        isNumbered = from.isNumbered(),
        added = from.added(),
        removed = from.removed(),
    )

    fun inShellsChanged(number: Int): ChangedOfShells = ChangedOfShells.entries[number]

    fun inShellsCommands(from: FlatInShellsCommands): CommandsOfShells = CommandsOfShells(
        fonso = from.fonso(),
        computer = if (from.hasComputer()) ComputerId(from.computer()) else null,
        choice = inShellsChoice(from.choice()),
        state = inShellsListState(from.state()),
        isSilent = from.isSilent(),
        runs = if (from.hasRuns()) from.runs() else null,
        rows = list(from.rowsLength()) { inShellsShellRow(from.rows(inShellsCommandsRows, it)) },
        cut = if (from.hasCut()) from.cut() else null,
    )

    fun inShellsChoice(number: Int): ChoiceOfShells = ChoiceOfShells.entries[number]

    fun inShellsListState(number: Int): ListStateOfShells = ListStateOfShells.entries[number]

    fun inShellsShellRow(from: FlatInShellsShellRow): ShellRowOfShells = ShellRowOfShells(
        task = from.task(),
        title = from.title(),
        command = from.command(),
        who = inShellsWho(from.who(inShellsShellRowWho)),
        place = inShellsPlace(from.place(inShellsShellRowPlace)),
        how = inShellsHow(from.how(inShellsShellRowHow)),
        began = from.began(),
        ended = if (from.hasEnded()) from.ended() else null,
    )

    fun inShellsWho(from: FlatInShellsWho): WhoOfShells = when (val variant = from.variant()) {
        FlatInShellsWhoVariant.Fonso -> WhoOfShells.Fonso
        FlatInShellsWhoVariant.Worker -> WhoOfShells.Worker(execution = from.execution(), session = from.session())
        else -> throw BadBytes("WhoOfShells $variant")
    }

    fun inShellsPlace(from: FlatInShellsPlace): PlaceOfShells = when (val variant = from.variant()) {
        FlatInShellsPlaceVariant.Computer -> PlaceOfShells.Computer
        FlatInShellsPlaceVariant.BuildServer -> PlaceOfShells.BuildServer(phase = if (from.hasPhase()) inShellsPhase(from.phase()) else null)
        else -> throw BadBytes("PlaceOfShells $variant")
    }

    fun inShellsPhase(number: Int): PhaseOfShells = PhaseOfShells.entries[number]

    fun inShellsHow(from: FlatInShellsHow): HowOfShells = when (val variant = from.variant()) {
        FlatInShellsHowVariant.Running -> HowOfShells.Running(since = from.since())
        FlatInShellsHowVariant.Quiet -> HowOfShells.Quiet(since = from.since())
        FlatInShellsHowVariant.Waiting -> HowOfShells.Waiting
        FlatInShellsHowVariant.Open -> HowOfShells.Open
        FlatInShellsHowVariant.Exit -> HowOfShells.Exit(number = from.number())
        FlatInShellsHowVariant.Signal -> HowOfShells.Signal(number = from.number())
        FlatInShellsHowVariant.Finished -> HowOfShells.Finished
        FlatInShellsHowVariant.TimedOut -> HowOfShells.TimedOut
        FlatInShellsHowVariant.Stopped -> HowOfShells.Stopped
        FlatInShellsHowVariant.StoppedByYou -> HowOfShells.StoppedByYou
        FlatInShellsHowVariant.Lost -> HowOfShells.Lost
        FlatInShellsHowVariant.Ended -> HowOfShells.Ended
        else -> throw BadBytes("HowOfShells $variant")
    }

    fun inShellsShellPage(from: FlatInShellsShellPage): ShellPageOfShells = ShellPageOfShells(
        row = inShellsShellRow(from.row(inShellsShellPageRow)),
        command = from.command(),
        isCommandCut = from.isCommandCut(),
        output = from.output(inShellsShellPageOutput)?.let { inShellsShellOutput(it) },
        hasNoOutput = from.hasNoOutput(),
        stop = inShellsStopButton(from.stop()),
        said = if (from.hasSaid()) inShellsStopSaid(from.said()) else null,
    )

    fun inShellsShellOutput(from: FlatInShellsShellOutput): ShellOutputOfShells = ShellOutputOfShells(
        text = inShellsText(from.text(inShellsShellOutputText)),
        isScreen = from.isScreen(),
        earlier = from.earlier(),
    )

    fun inShellsStopButton(number: Int): StopButtonOfShells = StopButtonOfShells.entries[number]

    fun inShellsStopSaid(number: Int): StopSaidOfShells = StopSaidOfShells.entries[number]

    private fun pairOfU32AndU32(from: FlatPairOfU32AndU32) = Pair(from.first(), from.second())
}

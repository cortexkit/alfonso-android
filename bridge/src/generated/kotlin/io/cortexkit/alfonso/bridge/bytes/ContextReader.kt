// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.context.Bar as BarOfContext
import io.cortexkit.alfonso.bridge.context.Breakdown as BreakdownOfContext
import io.cortexkit.alfonso.bridge.context.Cache as CacheOfContext
import io.cortexkit.alfonso.bridge.context.Cause as CauseOfContext
import io.cortexkit.alfonso.bridge.context.Dropped as DroppedOfContext
import io.cortexkit.alfonso.bridge.context.Facts as FactsOfContext
import io.cortexkit.alfonso.bridge.context.Fate as FateOfContext
import io.cortexkit.alfonso.bridge.context.Fills as FillsOfContext
import io.cortexkit.alfonso.bridge.context.NoSteps as NoStepsOfContext
import io.cortexkit.alfonso.bridge.context.Older as OlderOfContext
import io.cortexkit.alfonso.bridge.context.OtherModel as OtherModelOfContext
import io.cortexkit.alfonso.bridge.context.PanelFills as PanelFillsOfContext
import io.cortexkit.alfonso.bridge.context.Part as PartOfContext
import io.cortexkit.alfonso.bridge.context.PartRow as PartRowOfContext
import io.cortexkit.alfonso.bridge.context.Progress as ProgressOfContext
import io.cortexkit.alfonso.bridge.context.Rebuilt as RebuiltOfContext
import io.cortexkit.alfonso.bridge.context.RebuiltFor as RebuiltForOfContext
import io.cortexkit.alfonso.bridge.context.Share as ShareOfContext
import io.cortexkit.alfonso.bridge.context.StepKey as StepKeyOfContext
import io.cortexkit.alfonso.bridge.context.StepRow as StepRowOfContext
import io.cortexkit.alfonso.bridge.context.StepsStand as StepsStandOfContext
import io.cortexkit.alfonso.bridge.context.Stretch as StretchOfContext
import io.cortexkit.alfonso.bridge.context.Summary as SummaryOfContext
import io.cortexkit.alfonso.bridge.context.SummaryStands as SummaryStandsOfContext
import io.cortexkit.alfonso.bridge.context.Tokens as TokensOfContext
import io.cortexkit.alfonso.bridge.context.Verdict as VerdictOfContext
import io.cortexkit.alfonso.bridge.context.WindowFrom as WindowFromOfContext
import io.cortexkit.alfonso.bridge.flat.InContextBar as FlatInContextBar
import io.cortexkit.alfonso.bridge.flat.InContextBreakdown as FlatInContextBreakdown
import io.cortexkit.alfonso.bridge.flat.InContextCache as FlatInContextCache
import io.cortexkit.alfonso.bridge.flat.InContextCause as FlatInContextCause
import io.cortexkit.alfonso.bridge.flat.InContextCauseVariant as FlatInContextCauseVariant
import io.cortexkit.alfonso.bridge.flat.InContextDropped as FlatInContextDropped
import io.cortexkit.alfonso.bridge.flat.InContextFacts as FlatInContextFacts
import io.cortexkit.alfonso.bridge.flat.InContextFills as FlatInContextFills
import io.cortexkit.alfonso.bridge.flat.InContextFillsVariant as FlatInContextFillsVariant
import io.cortexkit.alfonso.bridge.flat.InContextOtherModel as FlatInContextOtherModel
import io.cortexkit.alfonso.bridge.flat.InContextPanelFills as FlatInContextPanelFills
import io.cortexkit.alfonso.bridge.flat.InContextPanelFillsVariant as FlatInContextPanelFillsVariant
import io.cortexkit.alfonso.bridge.flat.InContextPart as FlatInContextPart
import io.cortexkit.alfonso.bridge.flat.InContextPartRow as FlatInContextPartRow
import io.cortexkit.alfonso.bridge.flat.InContextPartVariant as FlatInContextPartVariant
import io.cortexkit.alfonso.bridge.flat.InContextProgress as FlatInContextProgress
import io.cortexkit.alfonso.bridge.flat.InContextRebuilt as FlatInContextRebuilt
import io.cortexkit.alfonso.bridge.flat.InContextRebuiltFor as FlatInContextRebuiltFor
import io.cortexkit.alfonso.bridge.flat.InContextRebuiltForVariant as FlatInContextRebuiltForVariant
import io.cortexkit.alfonso.bridge.flat.InContextShare as FlatInContextShare
import io.cortexkit.alfonso.bridge.flat.InContextStepRow as FlatInContextStepRow
import io.cortexkit.alfonso.bridge.flat.InContextStepsStand as FlatInContextStepsStand
import io.cortexkit.alfonso.bridge.flat.InContextStepsStandVariant as FlatInContextStepsStandVariant
import io.cortexkit.alfonso.bridge.flat.InContextStretch as FlatInContextStretch
import io.cortexkit.alfonso.bridge.flat.InContextSummary as FlatInContextSummary
import io.cortexkit.alfonso.bridge.flat.InContextTokens as FlatInContextTokens
import io.cortexkit.alfonso.bridge.flat.InContextVerdict as FlatInContextVerdict
import io.cortexkit.alfonso.bridge.flat.InContextVerdictVariant as FlatInContextVerdictVariant
import io.cortexkit.alfonso.bridge.flat.InContextWindowFrom as FlatInContextWindowFrom
import io.cortexkit.alfonso.bridge.flat.InContextWindowFromVariant as FlatInContextWindowFromVariant

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ContextReader(private val all: DownReader) {
    private val inContextBarStretches = FlatInContextStretch()
    private val inContextBarTotal = FlatInContextTokens()
    private val inContextBarUsed = FlatInContextShare()
    private val inContextBreakdownParts = FlatInContextPartRow()
    private val inContextBreakdownRest = FlatInContextTokens()
    private val inContextBreakdownStretches = FlatInContextStretch()
    private val inContextBreakdownTotal = FlatInContextTokens()
    private val inContextBreakdownUsed = FlatInContextShare()
    private val inContextBreakdownWindowFrom = FlatInContextWindowFrom()
    private val inContextCacheRead = FlatInContextShare()
    private val inContextFactsCache = FlatInContextCache()
    private val inContextFactsFills = FlatInContextFills()
    private val inContextFactsSteps = FlatInContextStepsStand()
    private val inContextFactsSummary = FlatInContextSummary()
    private val inContextFillsMeasuredBreakdown = FlatInContextBreakdown()
    private val inContextFillsNotManagedProvider = FlatInContextTokens()
    private val inContextPanelFillsBarBar = FlatInContextBar()
    private val inContextPanelFillsNotManagedProvider = FlatInContextTokens()
    private val inContextPartRowPart = FlatInContextPart()
    private val inContextPartRowTokens = FlatInContextTokens()
    private val inContextRebuiltDropped = FlatInContextDropped()
    private val inContextRebuiltModel = FlatInContextOtherModel()
    private val inContextRebuiltWhy = FlatInContextRebuiltFor()
    private val inContextStepRowCause = FlatInContextCause()
    private val inContextStepRowNewIt = FlatInContextTokens()
    private val inContextStepRowOut = FlatInContextTokens()
    private val inContextStepRowRead = FlatInContextTokens()
    private val inContextStepRowRebuilt = FlatInContextRebuilt()
    private val inContextStepRowVerdict = FlatInContextVerdict()
    private val inContextStepRowWrote = FlatInContextTokens()
    private val inContextStretchPart = FlatInContextPart()
    private val inContextSummaryProgress = FlatInContextProgress()

    fun inContextStepRow(from: FlatInContextStepRow): StepRowOfContext = StepRowOfContext(
        key = StepKeyOfContext(from.key()),
        at = from.at(),
        verdict = inContextVerdict(from.verdict(inContextStepRowVerdict)),
        isBust = from.isBust(),
        kept = if (from.hasKept()) from.kept() else null,
        read = from.read(inContextStepRowRead)?.let { inContextTokens(it) },
        wrote = from.wrote(inContextStepRowWrote)?.let { inContextTokens(it) },
        new = from.newIt(inContextStepRowNewIt)?.let { inContextTokens(it) },
        out = from.out(inContextStepRowOut)?.let { inContextTokens(it) },
        isEstimatedFromTheAnswer = from.isEstimatedFromTheAnswer(),
        isEstimatedFromTheRequest = from.isEstimatedFromTheRequest(),
        promptGotSmaller = from.promptGotSmaller(),
        cause = from.cause(inContextStepRowCause)?.let { inContextCause(it) },
        rebuilt = from.rebuilt(inContextStepRowRebuilt)?.let { inContextRebuilt(it) },
    )

    fun inContextVerdict(from: FlatInContextVerdict): VerdictOfContext = when (val variant = from.variant()) {
        FlatInContextVerdictVariant.ColdStart -> VerdictOfContext.ColdStart
        FlatInContextVerdictVariant.Stable -> VerdictOfContext.Stable
        FlatInContextVerdictVariant.Warning -> VerdictOfContext.Warning
        FlatInContextVerdictVariant.Bust -> VerdictOfContext.Bust
        FlatInContextVerdictVariant.FullBust -> VerdictOfContext.FullBust
        FlatInContextVerdictVariant.Unknown -> VerdictOfContext.Unknown
        FlatInContextVerdictVariant.Other -> VerdictOfContext.Other(word = from.word())
        else -> throw BadBytes("VerdictOfContext $variant")
    }

    fun inContextTokens(from: FlatInContextTokens): TokensOfContext = TokensOfContext(
        count = from.count(),
        isEstimate = from.isEstimate(),
    )

    fun inContextCause(from: FlatInContextCause): CauseOfContext = when (val variant = from.variant()) {
        FlatInContextCauseVariant.AccountOrModel -> CauseOfContext.AccountOrModel
        FlatInContextCauseVariant.Expired -> CauseOfContext.Expired
        FlatInContextCauseVariant.ToolsOrInstructions -> CauseOfContext.ToolsOrInstructions
        FlatInContextCauseVariant.HistoryRebuilt -> CauseOfContext.HistoryRebuilt
        FlatInContextCauseVariant.SavedReasoning -> CauseOfContext.SavedReasoning
        FlatInContextCauseVariant.Unexplained -> CauseOfContext.Unexplained
        FlatInContextCauseVariant.Other -> CauseOfContext.Other(word = from.word())
        else -> throw BadBytes("CauseOfContext $variant")
    }

    fun inContextRebuilt(from: FlatInContextRebuilt): RebuiltOfContext = RebuiltOfContext(
        why = inContextRebuiltFor(from.why(inContextRebuiltWhy)),
        inAnEmergency = from.inAnEmergency(),
        fate = if (from.hasFate()) inContextFate(from.fate()) else null,
        model = from.model(inContextRebuiltModel)?.let { inContextOtherModel(it) },
        instructionsChanged = from.instructionsChanged(),
        toolsChanged = from.toolsChanged(),
        dropped = from.dropped(inContextRebuiltDropped)?.let { inContextDropped(it) },
    )

    fun inContextRebuiltFor(from: FlatInContextRebuiltFor): RebuiltForOfContext = when (val variant = from.variant()) {
        FlatInContextRebuiltForVariant.Full -> RebuiltForOfContext.Full
        FlatInContextRebuiltForVariant.CacheLost -> RebuiltForOfContext.CacheLost
        FlatInContextRebuiltForVariant.HistoryChanged -> RebuiltForOfContext.HistoryChanged
        FlatInContextRebuiltForVariant.Refresh -> RebuiltForOfContext.Refresh
        FlatInContextRebuiltForVariant.OwnChanges -> RebuiltForOfContext.OwnChanges
        FlatInContextRebuiltForVariant.Asked -> RebuiltForOfContext.Asked
        FlatInContextRebuiltForVariant.Other -> RebuiltForOfContext.Other(word = from.word())
        else -> throw BadBytes("RebuiltForOfContext $variant")
    }

    fun inContextFate(number: Int): FateOfContext = FateOfContext.entries[number]

    fun inContextOtherModel(from: FlatInContextOtherModel): OtherModelOfContext = OtherModelOfContext(
        before = from.before(),
        after = from.after(),
    )

    fun inContextDropped(from: FlatInContextDropped): DroppedOfContext = DroppedOfContext(
        messages = from.messages(),
        tokens = if (from.hasTokens()) from.tokens() else null,
    )

    fun inContextFacts(from: FlatInContextFacts, last: FactsOfContext? = null): FactsOfContext = FactsOfContext(
        steps = inContextStepsStand(from.steps(inContextFactsSteps)),
        older = inContextOlder(from.older()),
        wholeDownTo = from.wholeDownTo()?.let { StepKeyOfContext(it) },
        undated = from.undated(),
        unreadable = from.unreadable(),
        cache = inContextCache(from.cache(inContextFactsCache)),
        fills = inContextFills(from.fills(inContextFactsFills), last?.fills),
        fillsFailed = from.fillsFailed(),
        summary = from.summary(inContextFactsSummary)?.let { inContextSummary(it) },
    )

    fun inContextStepsStand(from: FlatInContextStepsStand): StepsStandOfContext = when (val variant = from.variant()) {
        FlatInContextStepsStandVariant.Reading -> StepsStandOfContext.Reading
        FlatInContextStepsStandVariant.Current -> StepsStandOfContext.Current
        FlatInContextStepsStandVariant.NotRead -> StepsStandOfContext.NotRead
        FlatInContextStepsStandVariant.Resting -> StepsStandOfContext.Resting
        FlatInContextStepsStandVariant.Unavailable -> StepsStandOfContext.Unavailable(noSteps = inContextNoSteps(from.noSteps()))
        else -> throw BadBytes("StepsStandOfContext $variant")
    }

    fun inContextNoSteps(number: Int): NoStepsOfContext = NoStepsOfContext.entries[number]

    fun inContextOlder(number: Int): OlderOfContext = OlderOfContext.entries[number]

    fun inContextCache(from: FlatInContextCache): CacheOfContext = CacheOfContext(
        read = from.read(inContextCacheRead)?.let { inContextShare(it) },
        busts = from.busts(),
        steps = from.steps(),
    )

    fun inContextShare(from: FlatInContextShare): ShareOfContext = ShareOfContext(
        part = from.part(),
        isEstimate = from.isEstimate(),
    )

    fun inContextFills(from: FlatInContextFills, last: FillsOfContext? = null): FillsOfContext = when (val variant = from.variant()) {
        FlatInContextFillsVariant.Reading -> FillsOfContext.Reading
        FlatInContextFillsVariant.Measured -> FillsOfContext.Measured(
            breakdown = if (from.breakdownSame()) before((last as? FillsOfContext.Measured)).breakdown else inContextBreakdown(from.breakdown(inContextFillsMeasuredBreakdown)),
        )
        FlatInContextFillsVariant.NotManaged -> FillsOfContext.NotManaged(
            provider = from.provider(inContextFillsNotManagedProvider)?.let { inContextTokens(it) },
        )
        FlatInContextFillsVariant.CannotBreakDown -> FillsOfContext.CannotBreakDown
        FlatInContextFillsVariant.StartsWithNextMessage -> FillsOfContext.StartsWithNextMessage
        FlatInContextFillsVariant.NotRead -> FillsOfContext.NotRead
        else -> throw BadBytes("FillsOfContext $variant")
    }

    fun inContextBreakdown(from: FlatInContextBreakdown): BreakdownOfContext = BreakdownOfContext(
        total = from.total(inContextBreakdownTotal)?.let { inContextTokens(it) },
        window = if (from.hasWindow()) from.window() else null,
        windowFrom = from.windowFrom(inContextBreakdownWindowFrom)?.let { inContextWindowFrom(it) },
        used = from.used(inContextBreakdownUsed)?.let { inContextShare(it) },
        isPastTheWindow = from.isPastTheWindow(),
        parts = list(from.partsLength()) { inContextPartRow(from.parts(inContextBreakdownParts, it)) },
        rest = from.rest(inContextBreakdownRest)?.let { inContextTokens(it) },
        stretches = list(from.stretchesLength()) { inContextStretch(from.stretches(inContextBreakdownStretches, it)) },
        hasEstimates = from.hasEstimates(),
        measuredAt = if (from.hasMeasuredAt()) from.measuredAt() else null,
    )

    fun inContextWindowFrom(from: FlatInContextWindowFrom): WindowFromOfContext = when (val variant = from.variant()) {
        FlatInContextWindowFromVariant.RefusedRequest -> WindowFromOfContext.RefusedRequest
        FlatInContextWindowFromVariant.Other -> WindowFromOfContext.Other(word = from.word())
        else -> throw BadBytes("WindowFromOfContext $variant")
    }

    fun inContextPartRow(from: FlatInContextPartRow): PartRowOfContext = PartRowOfContext(
        part = inContextPart(from.part(inContextPartRowPart)),
        tokens = from.tokens(inContextPartRowTokens)?.let { inContextTokens(it) },
        things = if (from.hasThings()) from.things() else null,
    )

    fun inContextPart(from: FlatInContextPart): PartOfContext = when (val variant = from.variant()) {
        FlatInContextPartVariant.SystemPrompt -> PartOfContext.SystemPrompt
        FlatInContextPartVariant.ToolDefinitions -> PartOfContext.ToolDefinitions
        FlatInContextPartVariant.Memory -> PartOfContext.Memory
        FlatInContextPartVariant.ProjectDocs -> PartOfContext.ProjectDocs
        FlatInContextPartVariant.UserProfile -> PartOfContext.UserProfile
        FlatInContextPartVariant.Summaries -> PartOfContext.Summaries
        FlatInContextPartVariant.RecentMessages -> PartOfContext.RecentMessages
        FlatInContextPartVariant.ToolCalls -> PartOfContext.ToolCalls
        FlatInContextPartVariant.Reasoning -> PartOfContext.Reasoning
        FlatInContextPartVariant.LastMessage -> PartOfContext.LastMessage
        FlatInContextPartVariant.YourMessages -> PartOfContext.YourMessages
        FlatInContextPartVariant.Notices -> PartOfContext.Notices
        FlatInContextPartVariant.RunnerNotes -> PartOfContext.RunnerNotes
        FlatInContextPartVariant.Other -> PartOfContext.Other(word = from.word())
        else -> throw BadBytes("PartOfContext $variant")
    }

    fun inContextStretch(from: FlatInContextStretch): StretchOfContext = StretchOfContext(
        part = from.part(inContextStretchPart)?.let { inContextPart(it) },
        share = from.share(),
    )

    fun inContextSummary(from: FlatInContextSummary): SummaryOfContext = SummaryOfContext(
        stands = inContextSummaryStands(from.stands()),
        message = from.message(),
        progress = from.progress(inContextSummaryProgress)?.let { inContextProgress(it) },
        waiting = if (from.hasWaiting()) from.waiting() else null,
        run = if (from.hasRun()) from.run() else null,
        beganAt = if (from.hasBeganAt()) from.beganAt() else null,
        nextTry = if (from.hasNextTry()) from.nextTry() else null,
        endedAt = if (from.hasEndedAt()) from.endedAt() else null,
    )

    fun inContextSummaryStands(number: Int): SummaryStandsOfContext = SummaryStandsOfContext.entries[number]

    fun inContextProgress(from: FlatInContextProgress): ProgressOfContext = ProgressOfContext(
        done = from.done(),
        all = from.all(),
    )

    fun inContextPanelFills(from: FlatInContextPanelFills): PanelFillsOfContext = when (val variant = from.variant()) {
        FlatInContextPanelFillsVariant.Reading -> PanelFillsOfContext.Reading
        FlatInContextPanelFillsVariant.Bar -> PanelFillsOfContext.Bar(bar = inContextBar(from.bar(inContextPanelFillsBarBar)))
        FlatInContextPanelFillsVariant.NotManaged -> PanelFillsOfContext.NotManaged(
            provider = from.provider(inContextPanelFillsNotManagedProvider)?.let { inContextTokens(it) },
        )
        FlatInContextPanelFillsVariant.CannotBreakDown -> PanelFillsOfContext.CannotBreakDown
        FlatInContextPanelFillsVariant.StartsWithNextMessage -> PanelFillsOfContext.StartsWithNextMessage
        FlatInContextPanelFillsVariant.NotRead -> PanelFillsOfContext.NotRead
        else -> throw BadBytes("PanelFillsOfContext $variant")
    }

    fun inContextBar(from: FlatInContextBar): BarOfContext = BarOfContext(
        total = from.total(inContextBarTotal)?.let { inContextTokens(it) },
        window = if (from.hasWindow()) from.window() else null,
        used = from.used(inContextBarUsed)?.let { inContextShare(it) },
        isPastTheWindow = from.isPastTheWindow(),
        measuredAt = if (from.hasMeasuredAt()) from.measuredAt() else null,
        stretches = list(from.stretchesLength()) { inContextStretch(from.stretches(inContextBarStretches, it)) },
    )
}

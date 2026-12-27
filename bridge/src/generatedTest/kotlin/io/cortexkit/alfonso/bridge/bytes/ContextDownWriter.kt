// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.context.Bar as BarOfContext
import io.cortexkit.alfonso.bridge.context.Breakdown as BreakdownOfContext
import io.cortexkit.alfonso.bridge.context.Cache as CacheOfContext
import io.cortexkit.alfonso.bridge.context.Cause as CauseOfContext
import io.cortexkit.alfonso.bridge.context.Dropped as DroppedOfContext
import io.cortexkit.alfonso.bridge.context.Facts as FactsOfContext
import io.cortexkit.alfonso.bridge.context.Fills as FillsOfContext
import io.cortexkit.alfonso.bridge.context.OtherModel as OtherModelOfContext
import io.cortexkit.alfonso.bridge.context.PanelFills as PanelFillsOfContext
import io.cortexkit.alfonso.bridge.context.Part as PartOfContext
import io.cortexkit.alfonso.bridge.context.PartRow as PartRowOfContext
import io.cortexkit.alfonso.bridge.context.Progress as ProgressOfContext
import io.cortexkit.alfonso.bridge.context.Rebuilt as RebuiltOfContext
import io.cortexkit.alfonso.bridge.context.RebuiltFor as RebuiltForOfContext
import io.cortexkit.alfonso.bridge.context.Share as ShareOfContext
import io.cortexkit.alfonso.bridge.context.StepRow as StepRowOfContext
import io.cortexkit.alfonso.bridge.context.StepsStand as StepsStandOfContext
import io.cortexkit.alfonso.bridge.context.Stretch as StretchOfContext
import io.cortexkit.alfonso.bridge.context.Summary as SummaryOfContext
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

/** Each function puts one value into the buffer and returns its place there. */
internal class ContextDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inContextStepRow(from: StepRowOfContext): Int {
        val key = text(from.key.text)
        val verdict = inContextVerdict(from.verdict)
        val read = from.read?.let { inContextTokens(it) } ?: 0
        val wrote = from.wrote?.let { inContextTokens(it) } ?: 0
        val newIt = from.new?.let { inContextTokens(it) } ?: 0
        val out = from.out?.let { inContextTokens(it) } ?: 0
        val cause = from.cause?.let { inContextCause(it) } ?: 0
        val rebuilt = from.rebuilt?.let { inContextRebuilt(it) } ?: 0
        FlatInContextStepRow.startInContextStepRow(to)
        FlatInContextStepRow.addKey(to, key)
        FlatInContextStepRow.addAt(to, from.at)
        FlatInContextStepRow.addVerdict(to, verdict)
        FlatInContextStepRow.addIsBust(to, from.isBust)
        from.kept?.let { present { FlatInContextStepRow.addKept(to, it) } }
        FlatInContextStepRow.addRead(to, read)
        FlatInContextStepRow.addWrote(to, wrote)
        FlatInContextStepRow.addNewIt(to, newIt)
        FlatInContextStepRow.addOut(to, out)
        FlatInContextStepRow.addIsEstimatedFromTheAnswer(to, from.isEstimatedFromTheAnswer)
        FlatInContextStepRow.addIsEstimatedFromTheRequest(to, from.isEstimatedFromTheRequest)
        FlatInContextStepRow.addPromptGotSmaller(to, from.promptGotSmaller)
        FlatInContextStepRow.addCause(to, cause)
        FlatInContextStepRow.addRebuilt(to, rebuilt)
        return FlatInContextStepRow.endInContextStepRow(to)
    }

    fun inContextVerdict(from: VerdictOfContext): Int = when (from) {
        VerdictOfContext.ColdStart -> {
            FlatInContextVerdict.startInContextVerdict(to)
            FlatInContextVerdict.addVariant(to, FlatInContextVerdictVariant.ColdStart)
            FlatInContextVerdict.endInContextVerdict(to)
        }
        VerdictOfContext.Stable -> {
            FlatInContextVerdict.startInContextVerdict(to)
            FlatInContextVerdict.addVariant(to, FlatInContextVerdictVariant.Stable)
            FlatInContextVerdict.endInContextVerdict(to)
        }
        VerdictOfContext.Warning -> {
            FlatInContextVerdict.startInContextVerdict(to)
            FlatInContextVerdict.addVariant(to, FlatInContextVerdictVariant.Warning)
            FlatInContextVerdict.endInContextVerdict(to)
        }
        VerdictOfContext.Bust -> {
            FlatInContextVerdict.startInContextVerdict(to)
            FlatInContextVerdict.addVariant(to, FlatInContextVerdictVariant.Bust)
            FlatInContextVerdict.endInContextVerdict(to)
        }
        VerdictOfContext.FullBust -> {
            FlatInContextVerdict.startInContextVerdict(to)
            FlatInContextVerdict.addVariant(to, FlatInContextVerdictVariant.FullBust)
            FlatInContextVerdict.endInContextVerdict(to)
        }
        VerdictOfContext.Unknown -> {
            FlatInContextVerdict.startInContextVerdict(to)
            FlatInContextVerdict.addVariant(to, FlatInContextVerdictVariant.Unknown)
            FlatInContextVerdict.endInContextVerdict(to)
        }
        is VerdictOfContext.Other -> {
            val word = text(from.word)
            FlatInContextVerdict.startInContextVerdict(to)
            FlatInContextVerdict.addVariant(to, FlatInContextVerdictVariant.Other)
            FlatInContextVerdict.addWord(to, word)
            FlatInContextVerdict.endInContextVerdict(to)
        }
    }

    fun inContextTokens(from: TokensOfContext): Int {
        FlatInContextTokens.startInContextTokens(to)
        FlatInContextTokens.addCount(to, from.count)
        FlatInContextTokens.addIsEstimate(to, from.isEstimate)
        return FlatInContextTokens.endInContextTokens(to)
    }

    fun inContextCause(from: CauseOfContext): Int = when (from) {
        CauseOfContext.AccountOrModel -> {
            FlatInContextCause.startInContextCause(to)
            FlatInContextCause.addVariant(to, FlatInContextCauseVariant.AccountOrModel)
            FlatInContextCause.endInContextCause(to)
        }
        CauseOfContext.Expired -> {
            FlatInContextCause.startInContextCause(to)
            FlatInContextCause.addVariant(to, FlatInContextCauseVariant.Expired)
            FlatInContextCause.endInContextCause(to)
        }
        CauseOfContext.ToolsOrInstructions -> {
            FlatInContextCause.startInContextCause(to)
            FlatInContextCause.addVariant(to, FlatInContextCauseVariant.ToolsOrInstructions)
            FlatInContextCause.endInContextCause(to)
        }
        CauseOfContext.HistoryRebuilt -> {
            FlatInContextCause.startInContextCause(to)
            FlatInContextCause.addVariant(to, FlatInContextCauseVariant.HistoryRebuilt)
            FlatInContextCause.endInContextCause(to)
        }
        CauseOfContext.SavedReasoning -> {
            FlatInContextCause.startInContextCause(to)
            FlatInContextCause.addVariant(to, FlatInContextCauseVariant.SavedReasoning)
            FlatInContextCause.endInContextCause(to)
        }
        CauseOfContext.Unexplained -> {
            FlatInContextCause.startInContextCause(to)
            FlatInContextCause.addVariant(to, FlatInContextCauseVariant.Unexplained)
            FlatInContextCause.endInContextCause(to)
        }
        is CauseOfContext.Other -> {
            val word = text(from.word)
            FlatInContextCause.startInContextCause(to)
            FlatInContextCause.addVariant(to, FlatInContextCauseVariant.Other)
            FlatInContextCause.addWord(to, word)
            FlatInContextCause.endInContextCause(to)
        }
    }

    fun inContextRebuilt(from: RebuiltOfContext): Int {
        val why = inContextRebuiltFor(from.why)
        val model = from.model?.let { inContextOtherModel(it) } ?: 0
        val dropped = from.dropped?.let { inContextDropped(it) } ?: 0
        FlatInContextRebuilt.startInContextRebuilt(to)
        FlatInContextRebuilt.addWhy(to, why)
        FlatInContextRebuilt.addInAnEmergency(to, from.inAnEmergency)
        from.fate?.let { present { FlatInContextRebuilt.addFate(to, it.ordinal) } }
        FlatInContextRebuilt.addModel(to, model)
        FlatInContextRebuilt.addInstructionsChanged(to, from.instructionsChanged)
        FlatInContextRebuilt.addToolsChanged(to, from.toolsChanged)
        FlatInContextRebuilt.addDropped(to, dropped)
        return FlatInContextRebuilt.endInContextRebuilt(to)
    }

    fun inContextRebuiltFor(from: RebuiltForOfContext): Int = when (from) {
        RebuiltForOfContext.Full -> {
            FlatInContextRebuiltFor.startInContextRebuiltFor(to)
            FlatInContextRebuiltFor.addVariant(to, FlatInContextRebuiltForVariant.Full)
            FlatInContextRebuiltFor.endInContextRebuiltFor(to)
        }
        RebuiltForOfContext.CacheLost -> {
            FlatInContextRebuiltFor.startInContextRebuiltFor(to)
            FlatInContextRebuiltFor.addVariant(to, FlatInContextRebuiltForVariant.CacheLost)
            FlatInContextRebuiltFor.endInContextRebuiltFor(to)
        }
        RebuiltForOfContext.HistoryChanged -> {
            FlatInContextRebuiltFor.startInContextRebuiltFor(to)
            FlatInContextRebuiltFor.addVariant(to, FlatInContextRebuiltForVariant.HistoryChanged)
            FlatInContextRebuiltFor.endInContextRebuiltFor(to)
        }
        RebuiltForOfContext.Refresh -> {
            FlatInContextRebuiltFor.startInContextRebuiltFor(to)
            FlatInContextRebuiltFor.addVariant(to, FlatInContextRebuiltForVariant.Refresh)
            FlatInContextRebuiltFor.endInContextRebuiltFor(to)
        }
        RebuiltForOfContext.OwnChanges -> {
            FlatInContextRebuiltFor.startInContextRebuiltFor(to)
            FlatInContextRebuiltFor.addVariant(to, FlatInContextRebuiltForVariant.OwnChanges)
            FlatInContextRebuiltFor.endInContextRebuiltFor(to)
        }
        RebuiltForOfContext.Asked -> {
            FlatInContextRebuiltFor.startInContextRebuiltFor(to)
            FlatInContextRebuiltFor.addVariant(to, FlatInContextRebuiltForVariant.Asked)
            FlatInContextRebuiltFor.endInContextRebuiltFor(to)
        }
        is RebuiltForOfContext.Other -> {
            val word = text(from.word)
            FlatInContextRebuiltFor.startInContextRebuiltFor(to)
            FlatInContextRebuiltFor.addVariant(to, FlatInContextRebuiltForVariant.Other)
            FlatInContextRebuiltFor.addWord(to, word)
            FlatInContextRebuiltFor.endInContextRebuiltFor(to)
        }
    }

    fun inContextOtherModel(from: OtherModelOfContext): Int {
        val before = from.before?.let { text(it) } ?: 0
        val after = from.after?.let { text(it) } ?: 0
        FlatInContextOtherModel.startInContextOtherModel(to)
        FlatInContextOtherModel.addBefore(to, before)
        FlatInContextOtherModel.addAfter(to, after)
        return FlatInContextOtherModel.endInContextOtherModel(to)
    }

    fun inContextDropped(from: DroppedOfContext): Int {
        FlatInContextDropped.startInContextDropped(to)
        FlatInContextDropped.addMessages(to, from.messages)
        from.tokens?.let { present { FlatInContextDropped.addTokens(to, it) } }
        return FlatInContextDropped.endInContextDropped(to)
    }

    fun inContextFacts(from: FactsOfContext): Int {
        val steps = inContextStepsStand(from.steps)
        val wholeDownTo = from.wholeDownTo?.let { text(it.text) } ?: 0
        val cache = inContextCache(from.cache)
        val fills = inContextFills(from.fills)
        val summary = from.summary?.let { inContextSummary(it) } ?: 0
        FlatInContextFacts.startInContextFacts(to)
        FlatInContextFacts.addSteps(to, steps)
        FlatInContextFacts.addOlder(to, from.older.ordinal)
        FlatInContextFacts.addWholeDownTo(to, wholeDownTo)
        FlatInContextFacts.addUndated(to, from.undated)
        FlatInContextFacts.addUnreadable(to, from.unreadable)
        FlatInContextFacts.addCache(to, cache)
        FlatInContextFacts.addFills(to, fills)
        FlatInContextFacts.addFillsFailed(to, from.fillsFailed)
        FlatInContextFacts.addSummary(to, summary)
        return FlatInContextFacts.endInContextFacts(to)
    }

    fun inContextStepsStand(from: StepsStandOfContext): Int = when (from) {
        StepsStandOfContext.Reading -> {
            FlatInContextStepsStand.startInContextStepsStand(to)
            FlatInContextStepsStand.addVariant(to, FlatInContextStepsStandVariant.Reading)
            FlatInContextStepsStand.endInContextStepsStand(to)
        }
        StepsStandOfContext.Current -> {
            FlatInContextStepsStand.startInContextStepsStand(to)
            FlatInContextStepsStand.addVariant(to, FlatInContextStepsStandVariant.Current)
            FlatInContextStepsStand.endInContextStepsStand(to)
        }
        StepsStandOfContext.NotRead -> {
            FlatInContextStepsStand.startInContextStepsStand(to)
            FlatInContextStepsStand.addVariant(to, FlatInContextStepsStandVariant.NotRead)
            FlatInContextStepsStand.endInContextStepsStand(to)
        }
        StepsStandOfContext.Resting -> {
            FlatInContextStepsStand.startInContextStepsStand(to)
            FlatInContextStepsStand.addVariant(to, FlatInContextStepsStandVariant.Resting)
            FlatInContextStepsStand.endInContextStepsStand(to)
        }
        is StepsStandOfContext.Unavailable -> {
            FlatInContextStepsStand.startInContextStepsStand(to)
            FlatInContextStepsStand.addVariant(to, FlatInContextStepsStandVariant.Unavailable)
            FlatInContextStepsStand.addNoSteps(to, from.noSteps.ordinal)
            FlatInContextStepsStand.endInContextStepsStand(to)
        }
    }

    fun inContextCache(from: CacheOfContext): Int {
        val read = from.read?.let { inContextShare(it) } ?: 0
        FlatInContextCache.startInContextCache(to)
        FlatInContextCache.addRead(to, read)
        FlatInContextCache.addBusts(to, from.busts)
        FlatInContextCache.addSteps(to, from.steps)
        return FlatInContextCache.endInContextCache(to)
    }

    fun inContextShare(from: ShareOfContext): Int {
        FlatInContextShare.startInContextShare(to)
        FlatInContextShare.addPart(to, from.part)
        FlatInContextShare.addIsEstimate(to, from.isEstimate)
        return FlatInContextShare.endInContextShare(to)
    }

    fun inContextFills(from: FillsOfContext): Int = when (from) {
        FillsOfContext.Reading -> {
            FlatInContextFills.startInContextFills(to)
            FlatInContextFills.addVariant(to, FlatInContextFillsVariant.Reading)
            FlatInContextFills.endInContextFills(to)
        }
        is FillsOfContext.Measured -> {
            val breakdown = inContextBreakdown(from.breakdown)
            FlatInContextFills.startInContextFills(to)
            FlatInContextFills.addVariant(to, FlatInContextFillsVariant.Measured)
            FlatInContextFills.addBreakdown(to, breakdown)
            FlatInContextFills.endInContextFills(to)
        }
        is FillsOfContext.NotManaged -> {
            val provider = from.provider?.let { inContextTokens(it) } ?: 0
            FlatInContextFills.startInContextFills(to)
            FlatInContextFills.addVariant(to, FlatInContextFillsVariant.NotManaged)
            FlatInContextFills.addProvider(to, provider)
            FlatInContextFills.endInContextFills(to)
        }
        FillsOfContext.CannotBreakDown -> {
            FlatInContextFills.startInContextFills(to)
            FlatInContextFills.addVariant(to, FlatInContextFillsVariant.CannotBreakDown)
            FlatInContextFills.endInContextFills(to)
        }
        FillsOfContext.StartsWithNextMessage -> {
            FlatInContextFills.startInContextFills(to)
            FlatInContextFills.addVariant(to, FlatInContextFillsVariant.StartsWithNextMessage)
            FlatInContextFills.endInContextFills(to)
        }
        FillsOfContext.NotRead -> {
            FlatInContextFills.startInContextFills(to)
            FlatInContextFills.addVariant(to, FlatInContextFillsVariant.NotRead)
            FlatInContextFills.endInContextFills(to)
        }
    }

    fun inContextBreakdown(from: BreakdownOfContext): Int {
        val total = from.total?.let { inContextTokens(it) } ?: 0
        val windowFrom = from.windowFrom?.let { inContextWindowFrom(it) } ?: 0
        val used = from.used?.let { inContextShare(it) } ?: 0
        val parts = places(from.parts) { inContextPartRow(it) }
        val rest = from.rest?.let { inContextTokens(it) } ?: 0
        val stretches = places(from.stretches) { inContextStretch(it) }
        FlatInContextBreakdown.startInContextBreakdown(to)
        FlatInContextBreakdown.addTotal(to, total)
        from.window?.let { present { FlatInContextBreakdown.addWindow(to, it) } }
        FlatInContextBreakdown.addWindowFrom(to, windowFrom)
        FlatInContextBreakdown.addUsed(to, used)
        FlatInContextBreakdown.addIsPastTheWindow(to, from.isPastTheWindow)
        FlatInContextBreakdown.addParts(to, parts)
        FlatInContextBreakdown.addRest(to, rest)
        FlatInContextBreakdown.addStretches(to, stretches)
        FlatInContextBreakdown.addHasEstimates(to, from.hasEstimates)
        from.measuredAt?.let { present { FlatInContextBreakdown.addMeasuredAt(to, it) } }
        return FlatInContextBreakdown.endInContextBreakdown(to)
    }

    fun inContextWindowFrom(from: WindowFromOfContext): Int = when (from) {
        WindowFromOfContext.RefusedRequest -> {
            FlatInContextWindowFrom.startInContextWindowFrom(to)
            FlatInContextWindowFrom.addVariant(to, FlatInContextWindowFromVariant.RefusedRequest)
            FlatInContextWindowFrom.endInContextWindowFrom(to)
        }
        is WindowFromOfContext.Other -> {
            val word = text(from.word)
            FlatInContextWindowFrom.startInContextWindowFrom(to)
            FlatInContextWindowFrom.addVariant(to, FlatInContextWindowFromVariant.Other)
            FlatInContextWindowFrom.addWord(to, word)
            FlatInContextWindowFrom.endInContextWindowFrom(to)
        }
    }

    fun inContextPartRow(from: PartRowOfContext): Int {
        val part = inContextPart(from.part)
        val tokens = from.tokens?.let { inContextTokens(it) } ?: 0
        FlatInContextPartRow.startInContextPartRow(to)
        FlatInContextPartRow.addPart(to, part)
        FlatInContextPartRow.addTokens(to, tokens)
        from.things?.let { present { FlatInContextPartRow.addThings(to, it) } }
        return FlatInContextPartRow.endInContextPartRow(to)
    }

    fun inContextPart(from: PartOfContext): Int = when (from) {
        PartOfContext.SystemPrompt -> {
            FlatInContextPart.startInContextPart(to)
            FlatInContextPart.addVariant(to, FlatInContextPartVariant.SystemPrompt)
            FlatInContextPart.endInContextPart(to)
        }
        PartOfContext.ToolDefinitions -> {
            FlatInContextPart.startInContextPart(to)
            FlatInContextPart.addVariant(to, FlatInContextPartVariant.ToolDefinitions)
            FlatInContextPart.endInContextPart(to)
        }
        PartOfContext.Memory -> {
            FlatInContextPart.startInContextPart(to)
            FlatInContextPart.addVariant(to, FlatInContextPartVariant.Memory)
            FlatInContextPart.endInContextPart(to)
        }
        PartOfContext.ProjectDocs -> {
            FlatInContextPart.startInContextPart(to)
            FlatInContextPart.addVariant(to, FlatInContextPartVariant.ProjectDocs)
            FlatInContextPart.endInContextPart(to)
        }
        PartOfContext.UserProfile -> {
            FlatInContextPart.startInContextPart(to)
            FlatInContextPart.addVariant(to, FlatInContextPartVariant.UserProfile)
            FlatInContextPart.endInContextPart(to)
        }
        PartOfContext.Summaries -> {
            FlatInContextPart.startInContextPart(to)
            FlatInContextPart.addVariant(to, FlatInContextPartVariant.Summaries)
            FlatInContextPart.endInContextPart(to)
        }
        PartOfContext.RecentMessages -> {
            FlatInContextPart.startInContextPart(to)
            FlatInContextPart.addVariant(to, FlatInContextPartVariant.RecentMessages)
            FlatInContextPart.endInContextPart(to)
        }
        PartOfContext.ToolCalls -> {
            FlatInContextPart.startInContextPart(to)
            FlatInContextPart.addVariant(to, FlatInContextPartVariant.ToolCalls)
            FlatInContextPart.endInContextPart(to)
        }
        PartOfContext.Reasoning -> {
            FlatInContextPart.startInContextPart(to)
            FlatInContextPart.addVariant(to, FlatInContextPartVariant.Reasoning)
            FlatInContextPart.endInContextPart(to)
        }
        PartOfContext.LastMessage -> {
            FlatInContextPart.startInContextPart(to)
            FlatInContextPart.addVariant(to, FlatInContextPartVariant.LastMessage)
            FlatInContextPart.endInContextPart(to)
        }
        PartOfContext.YourMessages -> {
            FlatInContextPart.startInContextPart(to)
            FlatInContextPart.addVariant(to, FlatInContextPartVariant.YourMessages)
            FlatInContextPart.endInContextPart(to)
        }
        PartOfContext.Notices -> {
            FlatInContextPart.startInContextPart(to)
            FlatInContextPart.addVariant(to, FlatInContextPartVariant.Notices)
            FlatInContextPart.endInContextPart(to)
        }
        PartOfContext.RunnerNotes -> {
            FlatInContextPart.startInContextPart(to)
            FlatInContextPart.addVariant(to, FlatInContextPartVariant.RunnerNotes)
            FlatInContextPart.endInContextPart(to)
        }
        is PartOfContext.Other -> {
            val word = text(from.word)
            FlatInContextPart.startInContextPart(to)
            FlatInContextPart.addVariant(to, FlatInContextPartVariant.Other)
            FlatInContextPart.addWord(to, word)
            FlatInContextPart.endInContextPart(to)
        }
    }

    fun inContextStretch(from: StretchOfContext): Int {
        val part = from.part?.let { inContextPart(it) } ?: 0
        FlatInContextStretch.startInContextStretch(to)
        FlatInContextStretch.addPart(to, part)
        FlatInContextStretch.addShare(to, from.share)
        return FlatInContextStretch.endInContextStretch(to)
    }

    fun inContextSummary(from: SummaryOfContext): Int {
        val message = from.message?.let { text(it) } ?: 0
        val progress = from.progress?.let { inContextProgress(it) } ?: 0
        FlatInContextSummary.startInContextSummary(to)
        FlatInContextSummary.addStands(to, from.stands.ordinal)
        FlatInContextSummary.addMessage(to, message)
        FlatInContextSummary.addProgress(to, progress)
        from.waiting?.let { present { FlatInContextSummary.addWaiting(to, it) } }
        from.run?.let { present { FlatInContextSummary.addRun(to, it) } }
        from.beganAt?.let { present { FlatInContextSummary.addBeganAt(to, it) } }
        from.nextTry?.let { present { FlatInContextSummary.addNextTry(to, it) } }
        from.endedAt?.let { present { FlatInContextSummary.addEndedAt(to, it) } }
        return FlatInContextSummary.endInContextSummary(to)
    }

    fun inContextProgress(from: ProgressOfContext): Int {
        FlatInContextProgress.startInContextProgress(to)
        FlatInContextProgress.addDone(to, from.done)
        FlatInContextProgress.addAll(to, from.all)
        return FlatInContextProgress.endInContextProgress(to)
    }

    fun inContextPanelFills(from: PanelFillsOfContext): Int = when (from) {
        PanelFillsOfContext.Reading -> {
            FlatInContextPanelFills.startInContextPanelFills(to)
            FlatInContextPanelFills.addVariant(to, FlatInContextPanelFillsVariant.Reading)
            FlatInContextPanelFills.endInContextPanelFills(to)
        }
        is PanelFillsOfContext.Bar -> {
            val bar = inContextBar(from.bar)
            FlatInContextPanelFills.startInContextPanelFills(to)
            FlatInContextPanelFills.addVariant(to, FlatInContextPanelFillsVariant.Bar)
            FlatInContextPanelFills.addBar(to, bar)
            FlatInContextPanelFills.endInContextPanelFills(to)
        }
        is PanelFillsOfContext.NotManaged -> {
            val provider = from.provider?.let { inContextTokens(it) } ?: 0
            FlatInContextPanelFills.startInContextPanelFills(to)
            FlatInContextPanelFills.addVariant(to, FlatInContextPanelFillsVariant.NotManaged)
            FlatInContextPanelFills.addProvider(to, provider)
            FlatInContextPanelFills.endInContextPanelFills(to)
        }
        PanelFillsOfContext.CannotBreakDown -> {
            FlatInContextPanelFills.startInContextPanelFills(to)
            FlatInContextPanelFills.addVariant(to, FlatInContextPanelFillsVariant.CannotBreakDown)
            FlatInContextPanelFills.endInContextPanelFills(to)
        }
        PanelFillsOfContext.StartsWithNextMessage -> {
            FlatInContextPanelFills.startInContextPanelFills(to)
            FlatInContextPanelFills.addVariant(to, FlatInContextPanelFillsVariant.StartsWithNextMessage)
            FlatInContextPanelFills.endInContextPanelFills(to)
        }
        PanelFillsOfContext.NotRead -> {
            FlatInContextPanelFills.startInContextPanelFills(to)
            FlatInContextPanelFills.addVariant(to, FlatInContextPanelFillsVariant.NotRead)
            FlatInContextPanelFills.endInContextPanelFills(to)
        }
    }

    fun inContextBar(from: BarOfContext): Int {
        val total = from.total?.let { inContextTokens(it) } ?: 0
        val used = from.used?.let { inContextShare(it) } ?: 0
        val stretches = places(from.stretches) { inContextStretch(it) }
        FlatInContextBar.startInContextBar(to)
        FlatInContextBar.addTotal(to, total)
        from.window?.let { present { FlatInContextBar.addWindow(to, it) } }
        FlatInContextBar.addUsed(to, used)
        FlatInContextBar.addIsPastTheWindow(to, from.isPastTheWindow)
        from.measuredAt?.let { present { FlatInContextBar.addMeasuredAt(to, it) } }
        FlatInContextBar.addStretches(to, stretches)
        return FlatInContextBar.endInContextBar(to)
    }
}

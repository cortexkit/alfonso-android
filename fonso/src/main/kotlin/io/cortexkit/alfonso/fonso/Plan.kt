package io.cortexkit.alfonso.fonso

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.features.OnSetup
import io.cortexkit.alfonso.bridge.features.SetupPage
import io.cortexkit.alfonso.bridge.setup.ApplyButton
import io.cortexkit.alfonso.bridge.setup.Begins
import io.cortexkit.alfonso.bridge.setup.Change
import io.cortexkit.alfonso.bridge.setup.Line as Changed
import io.cortexkit.alfonso.bridge.setup.OnItsWay
import io.cortexkit.alfonso.bridge.setup.Plan
import io.cortexkit.alfonso.bridge.setup.PlanSheet as OpenPlan
import io.cortexkit.alfonso.bridge.setup.TextChange
import io.cortexkit.alfonso.bridge.setup.ToolChange
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.CodeBox
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Section
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.rememberSheet
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.Line
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.SetupWords

/** What changes with the plan that waits, when it begins by itself, and the two ways to have it sooner. */
@Composable
internal fun PlanSheet(sheet: OpenPlan, page: SetupPage, does: (OnSetup) -> Unit) {
    val plan = (sheet as? OpenPlan.Waits)?.plan
    Sheet(
        { does(OnSetup.ClosePlan) }, say(SetupWords.planSheetTitle(page.name)), SetupWords.planSheetNote(sheet, page.name, page.on)?.let { say(it) },
        // Another plan begins at its top: nobody has seen anything of it.
        state = rememberSheet(plan?.generation),
        foot = {
            if (plan != null && plan.buttons.isNotEmpty()) Buttons(plan, page, does)
            else if (sheet == OpenPlan.Failed) MainButton(say(R.string.try_again), { does(OnSetup.ReadAnew) })
        },
    ) {
        if (sheet == OpenPlan.Reading) RowsCard { Row(say(R.string.makeup_reading), start = Start.AWheel) }
        if (plan != null) Waiting(plan, page)
    }
}

@Composable
private fun Buttons(plan: Plan, page: SetupPage, does: (OnSetup) -> Unit) {
    // The core says that a tap is on its way, and not which one. After a new start of the app it's the first button.
    var tapped by rememberSaveable(plan.generation) { mutableStateOf<ApplyButton?>(null) }
    SetupWords.planCost(plan, page.name)?.let { Paragraphs(listOf(say(it)), Letters.Small) }
    if (plan.canTap) plan.buttons.forEachIndexed { at, button ->
        MainButton(
            say(SetupWords.applyButton(button)),
            {
                tapped = button
                plan.generation?.let { does(OnSetup.Apply(it, button)) }
            },
            look = if (at == 0) ButtonLook.Dark else ButtonLook.Plain,
        )
    } else {
        val press = if (plan.tap == OnItsWay.Sending) Press.UnderWay else Press.Unsure(say(R.string.setup_plan_checking))
        MainButton(say(SetupWords.applyButton(tapped?.takeIf { it in plan.buttons } ?: plan.buttons.first())), {}, press)
    }
}

@Composable
private fun ColumnScope.Waiting(plan: Plan, page: SetupPage) {
    val clock = clock()
    plan.news?.let { Wash(null) { Paragraph(say(SetupWords.planNews(it, page.name, page.on)), tone = Tone.Ink) } }
    // One or two sentences, and the second one has a time in it.
    val begins = listOf(0, 1).mapNotNull { at -> timed { now -> SetupWords.planIntro(plan, page.name, now, clock).getOrNull(at) } }
    Paragraphs(begins + listOfNotNull(
        // The first sentence says it already.
        if (plan.begins == Begins.CannotWait) null else SetupWords.planFootnote(plan), SetupWords.planBusy(plan), SetupWords.planThinking(plan, page.name),
    ).map { say(it) })
    val changes = plan.changes
    val model = SetupWords.planModelChange(plan, page.models)
    Paragraphs(listOf(say(R.string.setup_plan_what_changes)), Letters.Large)
    if (plan.isInternal || model != null || changes.notices) RowsCard {
        SetupWords.planInternal(plan)?.let { Row(say(it)) }
        if (model != null) Row(say(R.string.model_label), say(model), end = changeOf(Change.Changed))
        if (changes.notices) Row(say(R.string.setup_plan_notices), end = changeOf(Change.Changed))
    }
    if (changes.tools.isNotEmpty()) {
        Section(say(R.string.makeup_tab_tools))
        RowsCard { for (tool in changes.tools) OfTool(tool) }
    }
    if (changes.instructions.isNotEmpty()) {
        Section(say(R.string.setup_instructions))
        RowsCard { for (text in changes.instructions) OfText(text) }
    }
    SetupWords.model(plan.seesNow, page.models)?.let {
        Section(say(SetupWords.seesNow(page.name)))
        RowsCard { Row(say(it), SetupWords.stillUsing(plan, page.name)?.let { using -> say(using) }) }
    }
}

@Composable
private fun changeOf(change: Change) = End.Value(
    say(SetupWords.change(change)),
    when (change) {
        Change.Added -> Tone.Moss
        Change.Changed -> Tone.Link
        Change.Removed -> Tone.Brick
    },
)

/** A tool that changes. Its description before and after is long and in a computer's own form, so it only unfolds with a tap. */
@Composable
private fun OfTool(tool: ToolChange) = Column {
    var isOpen by remember(tool) { mutableStateOf(false) }
    val words = SetupWords.planToolWords(tool)
    val end = changeOf(tool.change)
    Row(
        say(SetupWords.planToolTitle(tool)), SetupWords.planModule(tool.module)?.let { say(it) },
        end = if (words.isEmpty()) end else end + End.Unfolds(isOpen), onTap = if (words.isEmpty()) null else ({ isOpen = !isOpen }),
    )
    if (isOpen) Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp), Arrangement.spacedBy(6.dp)) {
        for (line in words) when (line) {
            is Line.Own -> CodeBox(line.text)
            is Line.Ours -> Paragraph(say(line), Letters.Small)
        }
    }
}

@Composable
private fun OfText(text: TextChange) = Column {
    Row(say(SetupWords.textPart(text.part)), SetupWords.planModule(text.module)?.let { say(it) }, end = changeOf(text.change))
    Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp), Arrangement.spacedBy(3.dp)) {
        // The sentences come in the order of the lines, and below them what the app has to say about them.
        SetupWords.textChangeLines(text).forEachIndexed { at, line ->
            Paragraph(
                say(line), Letters.Small,
                when (text.lines?.getOrNull(at)) {
                    is Changed.Before -> Tone.Brick
                    is Changed.After -> Tone.Moss
                    null -> Tone.Soft
                },
            )
        }
    }
}

/** Words on a sheet, between its title and its cards. */
@Composable
internal fun Paragraphs(words: List<Words>, letters: Letters = Letters.Second) {
    if (words.isEmpty()) return
    Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 10.dp), Arrangement.spacedBy(6.dp)) { for (one in words) Paragraph(one, letters) }
}

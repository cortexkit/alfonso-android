package io.cortexkit.alfonso.catalog

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.connections.ChangeState
import io.cortexkit.alfonso.bridge.connections.DraftPage
import io.cortexkit.alfonso.bridge.connections.Edit
import io.cortexkit.alfonso.bridge.connections.Missing
import io.cortexkit.alfonso.bridge.connections.Refused
import io.cortexkit.alfonso.bridge.connections.RuleEffect
import io.cortexkit.alfonso.bridge.connections.TargetKind
import io.cortexkit.alfonso.bridge.connections.UsePage
import io.cortexkit.alfonso.bridge.connections.Who
import io.cortexkit.alfonso.bridge.features.ConnectionsPage
import io.cortexkit.alfonso.bridge.features.FaceOf
import io.cortexkit.alfonso.bridge.features.OnConnections
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Field
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.MayRow
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.OnlyThisWindow
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Seen
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Steps3
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Typed
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.TroubleLines
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.ConnectionWords
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence

private enum class Picks { Nothing, Who, What, To }

/**
 * A new exception. The core holds the draft with every letter, and says itself what is missing and what the rule would mean. Nobody is chosen at
 * first, so that no rule is ever saved for everybody by mistake.
 */
@Composable
internal fun DraftSheet(draft: DraftPage, page: ConnectionsPage, means: Means, does: (OnConnections) -> Unit, actions: TroubleActions?) {
    OnlyThisWindow()
    var picks by rememberSaveable { mutableStateOf(Picks.Nothing) }
    val target = listOf(draft.action?.id, draft.kind?.name)
    var beforeTarget by rememberSaveable { mutableStateOf<List<String?>?>(null) }
    val edits: (Edit) -> Unit = {
        // A new list of actions from the computer isn't an edit. Remember the defaults when someone starts choosing.
        if ((it is Edit.Action || it is Edit.Kind) && beforeTarget == null) beforeTarget = target
        does(OnConnections.Draft(it))
    }
    val closes = { does(OnConnections.EndRule) }
    val rests = if (page.isAdding) Press.UnderWay else Press.Yes
    Sheet(
        closes, say(ConnectionWords.sheetTitle()), foot = { close -> DraftButtons(draft, page, means, does, close) },
        isUnkept = {
            !page.isAdding && draft.state != ChangeState.Checking && draft.state != ChangeState.NotKnown && draft.state !is ChangeState.Saving &&
                (draft.who != null || beforeTarget?.let { it != target } == true ||
                    draft.text.isNotEmpty() || draft.wholeDomain || draft.effect != RuleEffect.Allow)
        },
    ) {
        RowsCard {
            Row(draft.who?.let { say(ConnectionWords.whoLine(it)) } ?: say(ConnectionWords.whoPlaceholder()), over = say(ConnectionWords.whoLabel()), end = End.Arrow, onTap = { picks = Picks.Who }, press = rests, tone = toneOf(draft.who))
            Row(draft.action?.let { say(ConnectionWords.actionChoiceLine(it)) } ?: say(ConnectionWords.actionPlaceholder()), over = say(ConnectionWords.whatLabel()), end = End.Arrow, onTap = { picks = Picks.What }, press = rests, tone = toneOf(draft.action))
            // Nothing to choose, as long as the action has no targets.
            if (draft.kindChoices.isNotEmpty()) Row(say(toOf(draft)), over = say(ConnectionWords.toLabel()), end = End.Arrow, onTap = { picks = Picks.To }, press = rests, tone = toneOf(draft.kind))
        }
        draft.kind?.let { kind ->
            val refused = draft.state as? ChangeState.Refused
            val wrong = if (page.draftExplanation != null && refused?.refused is Refused.Other) null
                else refused?.let { ConnectionWords.changeState(it, addingRule = true, targetKind = kind) } ?: ConnectionWords.clearFirst(draft.clearFirst)
            Field(
                say(ConnectionWords.fieldTitle(kind)!!), draft.text, { edits(Edit.Text(it)) }, wrong = wrong?.let { say(it) }, typed = if (kind == TargetKind.Address) Typed.Email else Typed.Address, press = rests,
                isKept = true,
            )
        }
        Column(Modifier.padding(horizontal = 16.dp).padding(bottom = 12.dp)) {
            val effects = RuleEffect.entries
            Steps3(effects.map { say(ConnectionWords.draftEffect(it)) }, effects.indexOf(draft.effect), { edits(Edit.Effect(effects[it])) }, rests)
        }
        // Exactly what would be saved, as one sentence, before anybody saves it.
        ConnectionWords.draftPreview(draft, draft.title.name?.text)?.let { Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 14.dp)) { Paragraph(say(it), Letters.Second, Tone.Ink) } }
        Said(draft, page.draftExplanation, actions)
    }
    if (picks != Picks.Nothing) PicksSheet(picks, draft, page.faces, edits) { picks = Picks.Nothing }
}

/** Whom or what the rule is for: one address, one site, or a whole domain. */
private fun toOf(draft: DraftPage): Sentence {
    val kind = draft.kind ?: return ConnectionWords.missing(Missing.TargetKind)!!
    return if (draft.wholeDomain) ConnectionWords.domainTitle(kind) else ConnectionWords.fieldTitle(kind)!!
}

private fun toneOf(chosen: Any?) = if (chosen == null) Tone.Soft else Tone.Ink

/** What became of the last try, where that isn't about the field. */
@Composable
private fun Said(draft: DraftPage, explanation: Trouble?, actions: TroubleActions?) {
    val state = draft.state ?: return
    if (state is ChangeState.Saving || explanation == null && state is ChangeState.Refused && draft.kind != null && ConnectionWords.refusedOwn(state.refused) == null) return
    // Why the computer has refused it stands below the field already, in red.
    val words = if (state is ChangeState.Refused && (draft.kind != null || explanation != null && state.refused is Refused.Other)) null else ConnectionWords.changeState(state, addingRule = true, targetKind = draft.kind)
    val own = (state as? ChangeState.Refused)?.let { ConnectionWords.refusedOwn(it.refused) }
    if (words == null && own == null && explanation == null) return
    Wash(null) {
        if (words != null) Paragraph(say(words), tone = Tone.Ink)
        if (explanation != null) TroubleLines(explanation, actions, inCard = true)
        else if (own != null) Paragraph(say(own))
    }
}

@Composable
private fun DraftButtons(draft: DraftPage, page: ConnectionsPage, means: Means, does: (OnConnections) -> Unit, onClose: () -> Unit) {
    val missing = ConnectionWords.missing(draft.missing)
    val press = when {
        page.isAdding -> Press.UnderWay
        draft.canAdd -> Press.Yes
        missing != null -> Press.Not(say(missing))
        else -> Press.Not(say(draft.kind?.let(ConnectionWords::fieldTitle) ?: ConnectionWords.actionPlaceholder()))
    }
    Seen(draft.stamp) { seen ->
        MainButton(say(ConnectionWords.addRuleButton(draft.asksThePerson, means)), { does(OnConnections.AddRule(seen())) }, press, sign = if (draft.asksThePerson) Sign.Finger else null)
    }
    MainButton(say(R.string.cancel), onClose, look = ButtonLook.Plain)
}

@Composable
private fun PicksSheet(picks: Picks, draft: DraftPage, faces: List<FaceOf>, edits: (Edit) -> Unit, onClose: () -> Unit) = ListSheet(
    onClose,
    say(
        when (picks) {
            Picks.Who -> ConnectionWords.whoLabel()
            Picks.What, Picks.Nothing -> ConnectionWords.whatLabel()
            Picks.To -> ConnectionWords.toLabel()
        },
    ), { RoundButton(Sign.Close, say(R.string.page_close), onClose) }, isAboutOne = true,
) {
    if (picks == Picks.To) rowsCard(targetsOf(draft), { "to $it" }) { (kind, isWhole) ->
        Row(say(if (isWhole) ConnectionWords.domainTitle(kind) else ConnectionWords.fieldTitle(kind)!!), start = Start.AChoice(kind == draft.kind && isWhole == draft.wholeDomain), onTap = {
            if (kind != draft.kind) edits(Edit.Kind(kind))
            else if (isWhole != draft.wholeDomain) edits(Edit.WholeDomain(isWhole))
            onClose()
        })
    } else if (picks == Picks.Who) rowsCard(draft.whoChoices.withIndex().toList(), { "who ${it.index}" }) { (_, who) ->
        Row(say(ConnectionWords.whoLine(who)), start = startOf(who, faces), end = End.Tick(who == draft.who), onTap = {
            when (who) {
                is Who.Fonso -> edits(Edit.Fonso(who.id.text))
                Who.AnyFonso -> edits(Edit.AnyFonso)
                // The core offers nobody else.
                Who.Module, is Who.OtherComputer, Who.Unknown -> Unit
            }
            onClose()
        })
    } else rowsCard(draft.actionChoices, { "what ${it.id}" }) { what ->
        Row(say(ConnectionWords.actionChoiceLine(what)), start = Start.AChoice(what.id == draft.action?.id), onTap = {
            edits(Edit.Action(what.id))
            onClose()
        })
    }
}

/** The kinds that the action has. A whole domain is offered only where the core says that it can be one. */
private fun targetsOf(draft: DraftPage): List<Pair<TargetKind, Boolean>> = draft.kindChoices.flatMap { kind ->
    listOfNotNull(kind to false, (kind to true).takeIf { kind == draft.kind && (draft.canBeWholeDomain || draft.wholeDomain) })
}

/** One use whole: to whom, by which rule, and how it ended. What was written isn't here, because nobody keeps it. */
@Composable
internal fun UseSheet(use: UsePage, faces: List<FaceOf>, onClose: () -> Unit) {
    val clock = clock()
    Sheet(onClose, say(ConnectionWords.useTitleLines(use.row).first()), foot = { MainButton(say(R.string.page_close), onClose, look = ButtonLook.Plain) }) {
        RowsCard {
            Row(say(ConnectionWords.whoLine(use.row.who)), timed { clock.dayAndTime(use.row.at, it) }, startOf(use.row.who, faces))
            for (target in use.targets) MayRow(
                ConnectionWords.targetKindLabel(target.kind)?.let { say(it) } ?: say(ConnectionWords.toLabel()),
                listOf(target.value?.let { exact(it.text) } ?: say(ConnectionWords.targetLine(target))) + ConnectionWords.byRuleLines(target.byRule).map { say(it) },
            )
            use.byRule?.let { by -> MayRow(say(ConnectionWords.ruleHeading()), ConnectionWords.byRuleLines(by).map { say(it) }) }
            Row(say(ConnectionWords.useVerdict(use.row)), ConnectionWords.useReason(use.row)?.let { say(it) }, note = say(ConnectionWords.useEnding(use)), noteTone = Tone.Soft)
            use.code?.let { MayRow(say(ConnectionWords.refusalCodeLabel()), listOf(exact(it.text))) }
        }
        Note(say(ConnectionWords.usesFooter()))
    }
}

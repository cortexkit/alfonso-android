package io.cortexkit.alfonso.approvals

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.approval.CardText
import io.cortexkit.alfonso.bridge.approval.Change
import io.cortexkit.alfonso.bridge.approval.Choosing
import io.cortexkit.alfonso.bridge.approval.Command
import io.cortexkit.alfonso.bridge.approval.Comparison
import io.cortexkit.alfonso.bridge.approval.DryRun
import io.cortexkit.alfonso.bridge.approval.Fact
import io.cortexkit.alfonso.bridge.approval.Labeled
import io.cortexkit.alfonso.bridge.approval.OnlyDecline
import io.cortexkit.alfonso.bridge.approval.OpenedText
import io.cortexkit.alfonso.bridge.approval.Page
import io.cortexkit.alfonso.bridge.approval.Programs
import io.cortexkit.alfonso.bridge.approval.ProgramsAre
import io.cortexkit.alfonso.bridge.approval.Source
import io.cortexkit.alfonso.bridge.approval.State
import io.cortexkit.alfonso.bridge.approval.TextIs
import io.cortexkit.alfonso.bridge.approval.TicksAllow
import io.cortexkit.alfonso.bridge.approval.Tool
import io.cortexkit.alfonso.bridge.approval.What
import io.cortexkit.alfonso.bridge.approval.Who
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.CodeBox
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Line
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Revealed
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SignOf
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.plus
import io.cortexkit.alfonso.ui.revealed
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.things.Allowed
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.ApprovalWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.SignedWords
import io.cortexkit.alfonso.ui.Fact as FactLine
import io.cortexkit.alfonso.words.Line as Said

/**
 * The page above its foot: the question, what it's about, what there is to choose and to read, and last what goes further than what was asked.
 *
 * @param end the key of the last piece of what a yes allows. What goes further, and has a button of its own, comes after it.
 *
 * Whatever a yes allows stands here unfolded. A part that isn't seen because it's closed would be one that nobody has allowed.
 */
internal fun PageScope.approval(
    page: Page, text: OpenedText?, lines: List<Revealed>?, isExact: Boolean, turnsExact: () -> Unit, faces: (String) -> Face?, foot: Foot, taps: Taps,
    end: String,
) {
    val what = page.what ?: return
    val signed = page.signed
    if (signed != null) signed(page, signed, isExact, turnsExact, taps, end)
    else {
        item("question") { Question(page, what) }
        what.command?.let { item("command") { ACommand(it, page) } }
        val facts = facts(what)
        if (what.target != null || what.tool != null || facts.isNotEmpty()) item("about") { About(what, facts) }
        what.command?.reason?.takeIf { it.isSeen }?.let { reason -> item("reason") { InTheirWords(say(SignedWords.why(nameOf(page))), reason.text) } }
        what.note?.takeIf { note -> facts.none { it.value == note } }?.let { note -> item("note") { InTheirWords(say(SignedWords.why(nameOf(page))), note.text) } }
        toRead(page, text, lines, taps)
        for (choosing in page.sections) choosing(choosing, faces, taps)
        ticksAllow(page, taps)
        labeled("explanation", what.explanation)
        labeled("changes", what.changes)
        what.comparison?.let { comparison(it) }
        capabilities(what.capabilities)
        labeled("preview", what.preview)
        what.dryRun?.let { trial(it) }
        what.source?.let { source(it) }
        endsHere(end)
        page.programs?.let { programs(it, page, foot, taps) }
        dangerous(page, foot)
    }
    // The request supplies this name, so it stays separate from the facts the person can approve.
    ApprovalWords.requestName(page)?.let { note(say(it)) }
}

/** Everything that a yes allows stands above this. */
internal fun PageScope.endsHere(end: String) = item(end) { Spacer(Modifier.height(1.dp)) }

internal val CardText.isSeen get() = text.isNotBlank()

/** A fact in which nothing stands is left out. */
private fun facts(what: What) = what.facts.filter { it.value.isSeen || it.label.isSeen }

private fun nameOf(page: Page) = when (val who = page.who) {
    is Who.Fonso -> who.fonso.name
    is Who.Worker -> who.of.name
    else -> null
}

/** What is asked for, how long there is for an answer, and what comes without one. */
@Composable
private fun Question(page: Page, what: What) {
    val title = ApprovalWords.question(what.kind)?.let { Said.Ours(it) } ?: what.title?.takeIf { it.isSeen }?.let { Said.Own(it.text) }
    // The app says of a command outside the sandbox what it means, and the card's own words would say it once more.
    val meaning = ApprovalWords.warning(what.kind)?.let { Said.Ours(it) } ?: what.prompt?.takeIf { it.isSeen }?.let { Said.Own(it.text) }
    if (page.saysNothing) return Unreadable(page)
    Wash(null) {
        if (title != null) Box(Modifier.semantics(mergeDescendants = true) { heading() }) { Paragraph(say(title), Letters.Large) }
        // Some services write the same into both.
        if (meaning != null && meaning != title) Paragraph(say(meaning), if (title == null) Letters.Body else Letters.Second, if (title == null) Tone.Ink else Tone.Soft)
        for (warning in what.warnings) Paragraph(own(warning.text), Letters.Second, Tone.Amber)
        Times(page)
    }
}

internal fun PageScope.capabilities(facts: List<Fact>) {
    if (facts.isEmpty()) return
    section(say(R.string.approval_capabilities))
    item("capabilities") { RowsCard { for (fact in facts) Line(own(fact.label.text), own(fact.value.text)) } }
}

internal fun PageScope.comparison(comparison: Comparison) {
    section(say(R.string.flow_what_changed))
    comparison.note?.let { note -> textCard("comparison note", revealed(note.text), Letters.Second) }
    item("comparison") {
        RowsCard {
            for (row in comparison.rows) {
                val texts = when (val change = row.change) {
                    is Change.Changed -> listOfNotNull(change.before?.let { say(R.string.pkg_before) + own(it.text) }, say(R.string.pkg_after) + own(change.after.text))
                    is Change.Added -> listOf(say(R.string.pkg_change_added) + own(change.text.text))
                    is Change.Removed -> listOf(say(R.string.pkg_change_removed) + own(change.text.text))
                    is Change.Other -> change.list.map { own(it.text) }
                }
                Line(own(row.label.text), io.cortexkit.alfonso.ui.dotted(texts))
            }
        }
    }
    note(say(ApprovalWords.comparedWith(comparison.against.text)))
}

/** A card of which this version can say nothing but that it's there, and why it can only be declined. */
internal val Page.saysNothing: Boolean
    get() = onlyDecline != null && what?.let { it.title?.isSeen != true && it.prompt?.isSeen != true && ApprovalWords.question(it.kind) == null } == true

@Composable
private fun Unreadable(page: Page) = Wash(null) {
    Box(Modifier.fillMaxWidth().padding(vertical = 6.dp), Alignment.Center) { SignOf(Sign.Devices, 30.dp, Tone.Amber) }
    if (page.onlyDecline != OnlyDecline.NoDecline) Box(Modifier.semantics(mergeDescendants = true) { heading() }) { Paragraph(say(R.string.approval_elsewhere), Letters.Large, isCentered = true) }
    page.onlyDecline?.let { Paragraph(say(ApprovalWords.onlyDecline(it, page.who)), isCentered = true) }
    Times(page)
}

@Composable
internal fun Times(page: Page) {
    // Once it's answered, no time counts any more.
    if (page.state is State.Settled || page.state is State.Gone || page.state == State.Unreadable) return
    timed(isSteady = true) { ApprovalWords.end(page.end, it) }?.let { FactLine(Sign.Clock, it, Tone.Amber) }
    timed(isSteady = true) { ApprovalWords.continueUntil(page, it) }?.let { FactLine(Sign.Timer, it, Tone.Amber) }
    ApprovalWords.silence(page.silence)?.let { Paragraph(say(it), Letters.Small) }
}

@Composable
private fun ACommand(command: Command, page: Page) = Card {
    // All of it at once, because the end of a command that somebody allows mustn't stand out of sight.
    CodeBox(command.marked.lines.map { it.shown(markLookalikes = true) })
    ApprovalWords.lookalikes(page)?.let { Paragraph(say(it), Letters.Second, Tone.Soft) }
    command.note?.let { Paragraph(own(it.text), Letters.Second, Tone.Soft) }
    if (command.folder.isSeen) Box(Modifier.padding(top = 6.dp)) { FactLine(Sign.Folder, exact(listOf(command.marked.folder.shown(markLookalikes = true)))) }
    if (command.shell.isSeen) FactLine(Sign.Terminal, exact(listOf(command.marked.shell.shown(markLookalikes = true))))
    ApprovalWords.keepsRunning(command)?.let { FactLine(Sign.Again, say(it)) }
}

/** What somebody gives as their reason. It stands apart from what is known, in the letters in which a Fonso speaks. */
@Composable
internal fun InTheirWords(whose: Words, text: String) = Card {
    Paragraph(whose, Letters.Small)
    Box(Modifier.padding(top = 4.dp)) { Paragraph(own(text), Letters.Voice) }
}

/** What a request is about, with every fact of the card. */
@Composable
private fun About(what: What, facts: List<Fact>) = RowsCard {
    val said = facts.map { it.value.text }.toSet()
    what.target?.takeIf { it.label.isSeen }?.let { target ->
        Box(Modifier.padding(horizontal = 16.dp, vertical = 10.dp)) { FactLine(signOf(target.kind), wordsOf(target.label.text), Tone.Ink) }
    }
    what.tool?.let { AboutTool(it, said) }
    for (fact in facts) Line(own(fact.label.text), wordsOf(fact.value.text))
}

/** The facts nearly always name it, too. Only what they leave out stands here. */
@Composable
private fun AboutTool(tool: Tool, said: Set<String>) {
    val command = tool.command?.text?.takeIf { it !in said }
    val paths = tool.paths.map { it.text }.filter { path -> said.none { path in it } }
    if (command != null) Box(Modifier.padding(horizontal = 16.dp, vertical = 10.dp)) { CodeBox(command, isWhole = true) }
    if (paths.isNotEmpty()) Column(Modifier.padding(horizontal = 16.dp, vertical = 8.dp)) { for (path in paths) FactLine(Sign.Folder, exact(path)) }
}

/** An address or a path may break where it has a sign for it. In a sentence nothing of that is needed. */
internal fun wordsOf(text: String) = if (text.any(Char::isWhitespace)) own(text) else exact(text)

/** New sorts can come at any time, and then there's the sign of no particular thing. */
private fun signOf(kind: String) = when (kind) {
    "browser", "site", "website", "url" -> Sign.Globe
    "app", "service", "plugin", "package" -> Sign.Plug
    "file" -> Sign.File
    "folder", "path" -> Sign.Folder
    "email", "mail" -> Sign.Mail
    "sandbox_escape", "command", "shell" -> Sign.Terminal
    "flow" -> Sign.Flow
    else -> Sign.Box
}

// ---- What has to be read ----

private fun PageScope.toRead(page: Page, text: OpenedText?, lines: List<Revealed>?, taps: Taps) {
    val toRead = page.text ?: return
    section(say(ApprovalWords.textLabel(toRead)))
    val how = toRead.`is`
    when {
        text != null && lines != null && how is TextIs.Here -> textCard(textKey(how.text), lines)
        how == TextIs.Failed || how == TextIs.NotOnThisPhone -> item("text failed") {
            News {
                Card {
                    Paragraph(say(R.string.text_not_opened), Letters.Body)
                    if (how == TextIs.Failed) SmallButton(say(R.string.try_again), taps::lookAgain)
                }
            }
        }
        else -> item("text opening") { RowsCard { Row(say(R.string.text_opening), start = Start.AWheel) } }
    }
}

private fun PageScope.labeled(key: String, text: Labeled?) {
    if (text == null || !text.text.isSeen) return
    section(own(text.label.text))
    textCard(key, revealed(text.text.text), Letters.Second)
}

internal fun PageScope.trial(run: DryRun) {
    section(say(R.string.approval_trial))
    item("trial") {
        Card {
            Paragraph(own(run.summary.text), Letters.Body)
            for (one in run.would) FactLine(Sign.Arrow, own(one.text))
            for (one in run.problems) FactLine(Sign.Warning, own(one.text), Tone.Amber)
        }
    }
}

internal fun PageScope.source(source: Source) {
    section(say(ApprovalWords.source(source)))
    textCard("source", revealed(source.text.text))
}

// ---- What there is to choose ----

private fun PageScope.choosing(choosing: Choosing, faces: (String) -> Face?, taps: Taps) {
    val section = choosing.section
    section(own(section.label.text))
    val hasFaces = section.options.any { faces(it.id) != null }
    rowsCard(section.options, { "thing ${section.key} ${it.id}" }) { thing ->
        val isOn = thing.id in choosing.chosen
        val face = if (hasFaces) Start.AFace((faces(thing.id) ?: Face(null, null)).shown()) else null
        Row(own(thing.label.text), start = face, end = End.Check(isOn), onTap = { taps.pick(section.key, thing.id, !isOn) })
    }
    note(say(ApprovalWords.limit(section)))
}

private fun PageScope.ticksAllow(page: Page, taps: Taps) {
    val ticks = page.ticksAllow ?: return
    section(say(R.string.install_you_allow))
    item(ticksKey(page)) {
        val why = ApprovalWords.ticks(ticks)
        when (ticks) {
            is TicksAllow.These -> Card { Allowed(ticks.permissions) }
            TicksAllow.Reading -> News { RowsCard { Row(say(why!!), start = Start.AWheel) } }
            TicksAllow.NotRead -> News {
                Card {
                    Paragraph(say(why!!), Letters.Body)
                    SmallButton(say(R.string.try_again), taps::lookAgain)
                }
            }
            is TicksAllow.CannotBeSigned -> News { Card { FactLine(Sign.Warning, say(why!!), Tone.Ink) } }
        }
    }
}

// ---- What goes further ----

private fun PageScope.programs(programs: Programs, page: Page, foot: Foot, taps: Taps) {
    section(say(R.string.programs_from_now_on))
    item("programs") {
        RowsCard {
            Line(say(R.string.programs_project), exact(listOf(programs.markedProject.shown(markLookalikes = true))))
            ListedWords(say(R.string.programs_programs), programs.markedPrograms.map { exact(listOf(it.shown(markLookalikes = true))) })
            programs.worktrees?.let { trees ->
                val folders = exact(trees.markedFolders.map { it.shown(markLookalikes = true) })
                val canChange = programs.are == ProgramsAre.Offered && page.state is State.Open
                if (canChange) Row(say(R.string.programs_worktrees), folders, Start.ACheck(trees.isTicked), onTap = { taps.worktrees(!trees.isTicked) })
                else if (trees.isTicked || programs.are != ProgramsAre.Allowed) Row(say(R.string.programs_worktrees), folders)
            }
        }
    }
    if (programs.are == ProgramsAre.Offered) for (one in foot.dangerous) item("option ${one.id}") { foot.Dangerous(one) }
    ApprovalWords.programs(programs.are)?.let { why ->
        item("programs warn") { Card { FactLine(Sign.Warning, say(why), if (programs.are == ProgramsAre.Offered) Tone.Brick else Tone.Ink) } }
    }
}

/** Several things without a space, each on lines of its own. */
@Composable
internal fun Listed(name: Words, things: List<String>) = ListedWords(name, things.map { exact(it) })

@Composable
private fun ListedWords(name: Words, things: List<Words>) = Column(Modifier.semantics(mergeDescendants = true) {}.padding(horizontal = 16.dp, vertical = 12.dp)) {
    Paragraph(name, Letters.Body)
    for (one in things) Paragraph(one, Letters.Code, Tone.Soft)
}

private fun PageScope.dangerous(page: Page, foot: Foot) {
    if (foot.dangerous.isEmpty() || page.programs?.are == ProgramsAre.Offered) return
    section(say(R.string.offer_danger))
    note(say(R.string.offer_danger_explained))
    for (one in foot.dangerous) item("option ${one.id}") { foot.Dangerous(one) }
}

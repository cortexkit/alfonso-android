package io.cortexkit.alfonso.approvals

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.approval.ChangeRow
import io.cortexkit.alfonso.bridge.approval.Page
import io.cortexkit.alfonso.bridge.approval.Part
import io.cortexkit.alfonso.bridge.approval.Signed
import io.cortexkit.alfonso.bridge.signed.Change
import io.cortexkit.alfonso.bridge.signed.Entry
import io.cortexkit.alfonso.bridge.signed.ModuleStart
import io.cortexkit.alfonso.bridge.signed.Policy
import io.cortexkit.alfonso.bridge.signed.Settings
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Fact
import io.cortexkit.alfonso.ui.InLine
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Line
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SignOf
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.plus
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.SettingsWords
import io.cortexkit.alfonso.words.partName
import io.cortexkit.alfonso.words.Line as Said

/**
 * The changes of a computer's settings, those that loosen a protection first. The computer says them in words, and nobody has signed the words. So
 * the path and the raw values are one press away, for all of them at once, and stand in place of words where there are none.
 *
 * Then everything else that a yes does: a part that this page left out would be one that nobody has allowed.
 */
internal fun PageScope.settings(page: Page, signed: Signed, settings: Settings, isExact: Boolean, turnsExact: () -> Unit) {
    val rows = signed.changes
    // The rows stand in the order of the core. A module begins a card each time it comes.
    var at = 0
    while (at < rows.size) {
        val module = moduleOf(rows[at], settings)
        val end = (at until rows.size).firstOrNull { moduleOf(rows[it], settings) != module } ?: rows.size
        val some = rows.subList(at, end)
        section(some.first().words?.module?.let { own(it.written()) } ?: say(partName(module)))
        rowsCard(some, { "change ${it.change}" }) { row -> AChange(row, settings.changes.getOrNull(row.change.toInt()), isExact, page) }
        at = end
    }
    if (rows.any { it.words != null }) item("exact") {
        Column(Modifier.padding(horizontal = 22.dp)) { TextLink(say(R.string.settings_exact), turnsExact) }
    }
    also(page, settings)
}

private fun moduleOf(row: ChangeRow, settings: Settings) = settings.changes.getOrNull(row.change.toInt())?.moduleId.orEmpty()

/** A sign that nobody can see is a code in it already. */
internal fun List<Part>.written() = joinToString("") {
    when (it) {
        is Part.Words -> it.text
        is Part.Code -> it.text
        is Part.Lookalike -> it.text
    }
}

@Composable
private fun AChange(row: ChangeRow, change: Change?, isExact: Boolean, page: Page) = Column(Modifier.padding(horizontal = 16.dp, vertical = 12.dp)) {
    val words = row.words
    if (words != null) {
        Paragraph(own(words.title.written()), Letters.Title)
        FromTo(own(words.from.written()), own(words.to.written()))
    }
    if (change != null && (words == null || isExact)) {
        // Without the computer's words nothing else says which module it is, if the app has no name for it.
        Paragraph(if (words == null) exact(change.moduleId) + exact(change.path) else exact(change.path), Letters.Code, if (words == null) Tone.Ink else Tone.Soft)
        val (from, to) = SettingsWords.values(change)
        FromTo(say(from), say(to))
        FromTo(say(SettingsWords.source(change.oldSource)), say(SettingsWords.source(change.newSource)), isSmall = true)
        change.projectId?.let { Fact(Sign.Folder, exact(it)) }
        Paragraph(say(SettingsWords.applies(change, page.computer)), Letters.Small)
    }
    if (row.loosens) Fact(Sign.Warning, say(R.string.settings_loosens), Tone.Amber)
}

/** The value before and the one after it, as one thing for TalkBack. */
@Composable
private fun FromTo(from: Words, to: Words, isSmall: Boolean = false) = Column(Modifier.semantics(mergeDescendants = true) {}) {
    InLine {
        Paragraph(from, if (isSmall) Letters.Small else Letters.Second)
        SignOf(Sign.Arrow, 13.dp, Tone.Faint)
        Paragraph(to, if (isSmall) Letters.Small else Letters.Second, if (isSmall) Tone.Soft else Tone.Ink)
    }
}

private fun PageScope.also(page: Page, settings: Settings) {
    val computer = page.computer
    settings.safetyLevel?.let { level ->
        section(say(R.string.settings_safety))
        item("safety") { Card { Paragraph(say(SettingsWords.safetyLevel(level)), Letters.Title) } }
    }
    settings.replaces?.let { one ->
        item("replaces") {
            Card {
                Fact(Sign.Warning, say(SettingsWords.replaces(one, computer)), Tone.Amber)
                Fact(Sign.Box, exact(one.moduleId))
                one.path?.let { Fact(Sign.File, exact(it)) }
                if (one.message.isNotBlank()) Paragraph(own(one.message), Letters.Code, Tone.Soft)
            }
        }
    }
    settings.policies.forEachIndexed { at, policy ->
        section(say(SettingsWords.policy(policy)))
        item("policy $at") { APolicy(policy) }
    }
    if (settings.starts.isNotEmpty()) section(say(R.string.settings_programs))
    settings.starts.forEachIndexed { at, start -> item("start $at") { AStart(start) } }
    if (settings.files.isNotEmpty()) {
        section(say(R.string.settings_files))
        rowsCard(settings.files.withIndex().toList(), { "file ${it.index}" }) { (_, file) ->
            Row(say(SettingsWords.file(file)), exact("${file.folder}/${file.file}"), Start.ASign(Sign.File), over = say(SettingsWords.scope(file.scope)))
        }
    }
    if (settings.projects.isNotEmpty()) {
        section(say(R.string.folders_projects))
        item("projects") { Card { for (one in settings.projects) Fact(Sign.Folder, exact(one)) } }
    }
    settings.effect?.let { effect ->
        val whole = SettingsWords.effect(effect)
        if (whole.isNotEmpty() || effect.modules.isNotEmpty()) section(say(R.string.settings_when))
        if (whole.isNotEmpty()) item("effect") { Card { for (one in whole) Fact(Sign.Clock, say(one)) } }
        rowsCard(effect.modules.withIndex().toList(), { "module ${it.index}" }) { (_, module) ->
            Column(Modifier.padding(horizontal = 16.dp, vertical = 12.dp)) {
                Paragraph(say(partName(module.moduleId)), Letters.Title)
                for (one in SettingsWords.effect(module, computer)) Paragraph(say(one))
                for (one in module.held) Paragraph(exact(one), Letters.Code, Tone.Soft)
                if (module.explanation.isNotBlank()) Paragraph(own(module.explanation), Letters.Small)
            }
        }
        effect.programs.forEachIndexed { at, one ->
            item("back $at") {
                Card {
                    Paragraph(say(partName(one.moduleId)), Letters.Title)
                    Paragraph(own(one.input), Letters.Small)
                    FromTo(say(SettingsWords.program(one.approvedThen)), say(SettingsWords.program(one.onDiskNow)))
                }
            }
        }
    }
    if (settings.notShown.isNotEmpty()) {
        section(say(R.string.settings_not_shown))
        item("not shown") { Card { for (one in settings.notShown) Fact(Sign.Warning, own(one), Tone.Ink) } }
    }
}

@Composable
private fun APolicy(policy: Policy) = Card {
    SettingsWords.policyNote(policy)?.let { Paragraph(say(it), Letters.Body) }
    when (policy) {
        is Policy.Declaration -> for (one in policy.entries) AnEntry(one)
        is Policy.OwnSettings -> for (one in policy.entries.orEmpty()) AnEntry(one)
        is Policy.ReviewedProgram -> FromTo(policy.old?.let(::exact) ?: say(R.string.program_none), policy.new?.let(::exact) ?: say(R.string.program_none))
        is Policy.LayerFile -> Unit
    }
    val reason = when (policy) {
        is Policy.Declaration -> policy.reason
        is Policy.OwnSettings -> policy.reason
        is Policy.ReviewedProgram -> policy.reason
        is Policy.LayerFile -> null
    }
    if (!reason.isNullOrBlank()) Paragraph(own(reason), Letters.Small)
}

@Composable
private fun AnEntry(entry: Entry) = Column(Modifier.padding(vertical = 4.dp)) {
    Paragraph(exact(entry.path.joinToString(".")), Letters.Code)
    val (from, to) = SettingsWords.values(entry)
    if (from != null && to != null) FromTo(say(from), say(to))
    else {
        Paragraph(say(SettingsWords.entry(entry)), Letters.Small)
        (from ?: to)?.let { Paragraph(say(it)) }
    }
}

@Composable
private fun AStart(start: ModuleStart) = Card {
    Paragraph(say(partName(start.moduleId)), Letters.Title)
    SettingsWords.start(start)?.let { Paragraph(say(it)) }
    for (one in start.programs) {
        Paragraph(own(one.input), Letters.Small)
        for ((launch, tone) in listOf(one.old to Tone.Soft, one.new to Tone.Ink)) Launched(SettingsWords.program(launch), tone)
    }
}

/** Each part that a program is started with on a line of its own: one can have spaces in it. */
@Composable
private fun Launched(parts: List<Said>, tone: Tone) = Column(Modifier.padding(vertical = 4.dp)) {
    for (part in parts) if (part is Said.Own) Paragraph(exact(part.text), Letters.Code, tone) else Paragraph(say(part), tone = tone)
}

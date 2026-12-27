package io.cortexkit.alfonso.approvals.legacy

import io.cortexkit.alfonso.words.*

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.signed.Applies
import io.cortexkit.alfonso.bridge.signed.Change
import io.cortexkit.alfonso.bridge.signed.Compared
import io.cortexkit.alfonso.bridge.signed.Entry
import io.cortexkit.alfonso.bridge.signed.File
import io.cortexkit.alfonso.bridge.signed.FileOperation
import io.cortexkit.alfonso.bridge.signed.FileScope
import io.cortexkit.alfonso.bridge.signed.Launch
import io.cortexkit.alfonso.bridge.signed.ModuleEffect
import io.cortexkit.alfonso.bridge.signed.ModuleStart
import io.cortexkit.alfonso.bridge.signed.Policy
import io.cortexkit.alfonso.bridge.signed.ProgramFile
import io.cortexkit.alfonso.bridge.signed.ReplacesUnreadable
import io.cortexkit.alfonso.bridge.signed.SafetyLevel
import io.cortexkit.alfonso.bridge.signed.SafetyLevelChange
import io.cortexkit.alfonso.bridge.signed.Source
import io.cortexkit.alfonso.bridge.signed.TakesEffect
import io.cortexkit.alfonso.bridge.signed.Transition
import io.cortexkit.alfonso.bridge.signed.Value

/**
 * The words for a card that asks for a change of the computer's settings. The names of the settings, their values, the programs and
 * the folders are what the person has to judge. They stand on the page as they are, and [partName] says to which part they belong.
 */
object SettingsWords {
    /** The large line at the top of a card about so many changes. It says that they were made and not that they are asked for: they stand in the files. */
    fun changed(changes: Long): Sentence = count(R.plurals.settings_changed_in_files, changes)

    /** What the changes are worth as long as nobody has answered. */
    fun notYet(changes: Long): Sentence = count(R.plurals.settings_not_yet, changes)

    /** What stands on the no. It says what it does, because a no takes the changes back. */
    fun undo(changes: Long): Sentence = count(R.plurals.settings_undo, changes)

    /** The value before a change and the one after it. */
    fun values(change: Change): Pair<Line, Line> = value(change.old) to after(change.old, change.new, change.compared)

    /** The same for a part of a file. Something that isn't there on one side has no value, and [entry] says so. */
    fun values(entry: Entry): Pair<Line?, Line?> = entry.old?.let(::value) to entry.new?.let { after(entry.old, it, entry.compared) }

    private fun after(old: Value?, new: Value, compared: Compared): Line {
        if (new !is Value.Hidden) return value(new)
        return Line.Ours(
            when {
                compared == Compared.NotKnown -> say(R.string.settings_hidden_unknown)
                old !is Value.Hidden -> say(R.string.settings_hidden)
                compared == Compared.Changed -> say(R.string.settings_hidden_other)
                else -> say(R.string.settings_hidden_same)
            },
        )
    }

    private fun value(value: Value): Line = when (value) {
        Value.Null -> Line.Ours(say(R.string.settings_not_set))
        is Value.Bool -> Line.Ours(say(if (value.on) R.string.settings_yes else R.string.settings_no))
        is Value.Hidden -> Line.Ours(say(R.string.settings_hidden))
        is Value.Number, is Value.Text, is Value.List, is Value.Object -> written(value).ifBlank { null }?.let(Line::Own) ?: Line.Ours(say(R.string.settings_empty))
    }

    /** A value as somebody would write it, a list with commas and members with their names. */
    private fun written(value: Value): String = when (value) {
        Value.Null -> "null"
        is Value.Bool -> value.on.toString()
        is Value.Number -> value.digits
        is Value.Text -> value.text
        is Value.List -> value.values.joinToString(transform = ::written)
        is Value.Object -> value.members.joinToString { (name, one) -> "$name: ${written(one)}" }
        is Value.Hidden -> "•••"
    }

    /** What has become of a part of a file. */
    fun entry(entry: Entry): Sentence = when {
        entry.old == null -> say(R.string.entry_added)
        entry.new == null -> say(R.string.entry_removed)
        else -> say(R.string.entry_changed)
    }

    /** Where a value comes from. */
    fun source(source: Source): Sentence = when (source) {
        Source.Default -> say(R.string.source_default)
        Source.User -> say(R.string.source_yours)
        Source.Workspace -> say(R.string.source_workspace)
        Source.Project -> say(R.string.source_project)
        is Source.Other -> say(R.string.source_unknown)
    }

    /** When a change takes effect. */
    fun applies(change: Change, computer: ComputerName?): Sentence = when (change.applies) {
        Applies.Live -> say(R.string.applies_now)
        Applies.ModuleRestart -> say(R.string.applies_restart, part(change.moduleId))
        Applies.DaemonRestart -> say(R.string.applies_core, computer.inside())
        Applies.NextStart -> say(R.string.applies_next, part(change.moduleId))
        Applies.RouteRebind -> say(R.string.applies_reconnect, part(change.moduleId))
        Applies.NewSessions -> say(R.string.applies_new_chats)
        is Applies.Other -> say(R.string.applies_unknown)
    }

    /** What happens to a part of CortexKit when the change takes effect, one line for each thing. */
    fun effect(effect: ModuleEffect, computer: ComputerName?): List<Sentence> = listOfNotNull(
        when (effect.transition) {
            Transition.Live -> say(R.string.applies_now)
            Transition.ModuleRestart -> say(R.string.effect_restart, part(effect.moduleId))
            Transition.RouteRebind -> say(R.string.effect_reconnect, part(effect.moduleId))
            Transition.NextStart -> say(R.string.applies_next, part(effect.moduleId))
            Transition.DaemonRestart -> say(R.string.effect_core, computer.inside())
        },
        if (effect.allTogether) say(R.string.effect_together, part(effect.moduleId)) else null,
        if (effect.waitsForStart) say(R.string.effect_waits_start, partFirst(effect.moduleId)) else null,
        if (effect.waitsForDaemon) say(R.string.effect_waits_core, computer.inside()) else null,
    )

    /** What the change does as a whole, above the parts. Empty when there's nothing to say. */
    fun effect(effect: TakesEffect): List<Sentence> = listOfNotNull(
        if (effect.rollsBackTo != null) say(R.string.effect_goes_back) else null,
        if (effect.reconciles) say(R.string.effect_matches) else null,
    )

    /** The heading of a change beside the settings. */
    fun policy(policy: Policy): Sentence = when (policy) {
        is Policy.Declaration -> say(R.string.policy_permissions, part(policy.moduleId))
        is Policy.OwnSettings -> say(R.string.policy_own)
        is Policy.ReviewedProgram -> say(R.string.policy_program, part(policy.moduleId))
        is Policy.LayerFile -> say(R.string.policy_file, part(policy.moduleId))
    }

    /** What stands below that heading when no single part of it is named. Null when each one stands there. */
    fun policyNote(policy: Policy): Sentence? = when (policy) {
        is Policy.Declaration -> if (policy.entries.isEmpty()) say(R.string.policy_same) else null
        is Policy.OwnSettings -> when (policy.entries?.size) {
            null -> say(R.string.policy_hidden)
            0 -> say(R.string.policy_same)
            else -> null
        }
        is Policy.ReviewedProgram -> null
        is Policy.LayerFile -> say(R.string.policy_same)
    }

    /** Why a part starts with another program although nobody has changed that. Null when there's no such reason. */
    fun start(start: ModuleStart): Sentence? = when {
        start.changedSinceTarget -> say(R.string.starts_changed_target)
        start.changedSinceActive -> say(R.string.starts_changed_active)
        else -> null
    }

    /** A program with everything that it's started with, each part by itself: a part can have spaces in it. */
    fun program(launch: Launch): List<Line> = when (launch) {
        Launch.Absent -> listOf(Line.Ours(say(R.string.program_none)))
        is Launch.Program -> (listOf(launch.program) + launch.arguments).map(Line::Own)
        is Launch.Other -> listOf(Line.Ours(say(R.string.program_unreadable)))
    }

    fun program(file: ProgramFile): Line = when (file) {
        ProgramFile.Absent -> Line.Ours(say(R.string.program_none))
        is ProgramFile.File -> Line.Own(file.program)
        is ProgramFile.Other -> Line.Ours(say(R.string.program_unreadable))
    }

    /** What happens to a settings file. Its folder and its name stand below. */
    fun file(file: File): Sentence = when (file.operation) {
        FileOperation.Write -> say(R.string.file_writes)
        FileOperation.Adopt -> say(R.string.file_adopts)
        FileOperation.Removed -> say(R.string.file_gone)
    }

    fun scope(scope: FileScope): Sentence = when (scope) {
        FileScope.Project -> say(R.string.scope_project)
        FileScope.Workspace -> say(R.string.scope_workspace)
    }

    /** "Balanced → Careful". Only the new level when nobody knows the one before. */
    fun safetyLevel(change: SafetyLevelChange): Sentence {
        val new = words(level(change.new))
        return change.old?.let { say(R.string.safety_from_to, words(level(it)), new) } ?: say(R.string.name_alone, new)
    }

    private fun level(level: SafetyLevel): Int = when (level) {
        SafetyLevel.Open -> R.string.safety_open
        SafetyLevel.Balanced -> R.string.safety_balanced
        SafetyLevel.Careful -> R.string.safety_careful
        SafetyLevel.Locked -> R.string.safety_locked
        SafetyLevel.Custom -> R.string.safety_custom
    }

    fun replaces(replaces: ReplacesUnreadable, computer: ComputerName?): Sentence =
        say(R.string.replaces_unreadable, part(replaces.moduleId), computer.inside())
}

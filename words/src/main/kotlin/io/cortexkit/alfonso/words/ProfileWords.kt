package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.profile.Known
import io.cortexkit.alfonso.bridge.profile.LineOfReplyLength
import io.cortexkit.alfonso.bridge.profile.LineOfTechnical
import io.cortexkit.alfonso.bridge.profile.LineOfText
import io.cortexkit.alfonso.bridge.profile.Lines
import io.cortexkit.alfonso.bridge.profile.Locked
import io.cortexkit.alfonso.bridge.profile.Page
import io.cortexkit.alfonso.bridge.profile.Place
import io.cortexkit.alfonso.bridge.profile.Problem
import io.cortexkit.alfonso.bridge.profile.ReplyLength
import io.cortexkit.alfonso.bridge.profile.SavedEnd
import io.cortexkit.alfonso.bridge.profile.ScopeKind
import io.cortexkit.alfonso.bridge.profile.Technical
import io.cortexkit.alfonso.bridge.profile.ValueOfReplyLength
import io.cortexkit.alfonso.bridge.profile.ValueOfTechnical
import io.cortexkit.alfonso.bridge.profile.ValueOfText
import io.cortexkit.alfonso.bridge.profile.What

/**
 * The words for "Personalization": what every Fonso knows about the person. What the person has written stands there as it is.
 *
 * @property computer the name of a paired computer, null when it isn't paired anymore.
 */
class ProfileWords(private val computer: (ComputerKey) -> ComputerName?) {
    /** What a row is called, and what it's for. */
    fun row(what: What): Heading = when (what) {
        What.Name -> Heading(say(R.string.profile_name), say(R.string.profile_name_text))
        What.Called -> Heading(say(R.string.profile_called), say(R.string.profile_called_text))
        What.Pronouns -> Heading(say(R.string.profile_pronouns), say(R.string.profile_pronouns_text))
        What.Technical -> Heading(say(R.string.profile_technical), say(R.string.profile_technical_text))
        What.ReplyLength -> Heading(say(R.string.profile_length), say(R.string.profile_length_text))
        What.TimeZone -> Heading(say(R.string.profile_zone), say(R.string.profile_zone_text))
        is What.Knows -> Heading(say(R.string.profile_knows), say(R.string.profile_knows_text))
    }

    // ---- What stands on a row ----

    fun value(line: LineOfText): Line = when {
        line.isSaving -> Line.Ours(say(R.string.makeup_saving))
        else -> when (val value = line.value) {
            ValueOfText.NotSet -> Line.Ours(say(R.string.project_not_set))
            is ValueOfText.Is -> own(value.value) ?: Line.Ours(say(R.string.project_not_set))
            ValueOfText.NotKnown -> Line.Ours(say(R.string.profile_newer))
        }
    }

    /** "Madrid", for the zone that the computers call "Europe/Madrid". */
    fun zone(line: LineOfText): Line = when (val value = value(line)) {
        is Line.Own -> Line.Own(value.text.substringAfterLast('/').replace('_', ' ').ifBlank { value.text })
        is Line.Ours -> value
    }

    fun value(line: LineOfTechnical): Sentence = if (line.isSaving) say(R.string.makeup_saving) else when (val value = line.value) {
        ValueOfTechnical.NotSet -> say(R.string.project_not_set)
        is ValueOfTechnical.Is -> technical(value.value)
        ValueOfTechnical.NotKnown -> say(R.string.profile_newer)
    }

    fun value(line: LineOfReplyLength): Sentence = if (line.isSaving) say(R.string.makeup_saving) else when (val value = line.value) {
        ValueOfReplyLength.NotSet -> say(R.string.project_not_set)
        is ValueOfReplyLength.Is -> length(value.value)
        ValueOfReplyLength.NotKnown -> say(R.string.profile_newer)
    }

    /** "2 lines", at "What you know". */
    fun known(lines: Lines): Sentence =
        if (lines.knownIn > 0) count(R.plurals.step_lines, lines.knownIn) else say(R.string.project_not_set)

    fun technical(technical: Technical): Sentence = when (technical) {
        Technical.Everyday -> say(R.string.profile_everyday)
        Technical.ComputerSavvy -> say(R.string.profile_savvy)
        Technical.Hacker -> say(R.string.profile_hacker)
    }

    fun length(length: ReplyLength): Sentence = when (length) {
        ReplyLength.Concise -> say(R.string.profile_concise)
        ReplyLength.Balanced -> say(R.string.profile_balanced)
        ReplyLength.Detailed -> say(R.string.profile_detailed)
    }

    // ---- Around the rows, and saving ----

    /** What has to be said about the page as a whole, one line for each thing. */
    fun notes(page: Page): List<Sentence> {
        val notRead = names(page.notRead)
        return listOfNotNull(
            when (page.locked) {
                Locked.NoComputer, Locked.NoneOfItsComputers -> say(R.string.profile_locked)
                // The row itself says that it's being saved.
                Locked.Saving, null -> null
            },
            notRead?.let { say(if (page.lines == null) R.string.profile_not_read else R.string.profile_maybe_old, it.inside) },
            if (page.lines == null && page.locked == null && notRead == null) say(R.string.makeup_reading) else null,
        )
    }

    /** Why a line of "What you know" can't be changed now. */
    fun locked(locked: Locked): Sentence = when (locked) {
        Locked.NoComputer -> say(R.string.profile_locked)
        Locked.NoneOfItsComputers -> say(R.string.profile_locked_here)
        Locked.Saving -> say(R.string.makeup_saving)
    }

    /** What is wrong with a text, while the person still writes it. */
    fun problem(problem: Problem): Sentence = when (problem) {
        is Problem.TooLong -> say(R.string.profile_too_long, number(problem.most))
        Problem.NotOneLine -> say(R.string.profile_one_line)
    }

    /** How a save has ended. Null when it's done, because the row has it then. */
    fun saved(end: SavedEnd): Sentence? = when (end) {
        SavedEnd.Done -> null
        is SavedEnd.Problem -> problem(end.problem)
        SavedEnd.UnknownTimeZone -> say(R.string.profile_no_zone)
        SavedEnd.PlaceGone -> say(R.string.profile_place_gone)
        SavedEnd.NotSaved -> say(R.string.profile_not_saved)
        SavedEnd.NotConfirmed -> say(R.string.profile_not_confirmed)
    }

    // ---- What the person knows ----

    /** The name of a workspace or project. Without one its id stands there, to be drawn as code: nobody else can say what it was. */
    fun place(place: Place): Line = own(place.name) ?: own(place.scope.id) ?: Line.Ours(kind(place.scope.kind))

    fun kind(kind: ScopeKind): Sentence = when (kind) {
        ScopeKind.Workspace -> say(R.string.scope_workspace)
        ScopeKind.Project -> say(R.string.scope_project)
    }

    /** What has to be said about the list as a whole: that it's being read, that it's empty, or that some may be missing. */
    fun notes(known: Known): List<Sentence> {
        val notRead = names(known.notRead)
        val away = names(known.away)
        val isWhole = notRead == null && away == null && !known.isReading
        return listOfNotNull(
            if (known.isReading && known.places.isEmpty()) say(R.string.makeup_reading) else null,
            if (isWhole && known.places.isEmpty()) say(R.string.profile_no_places) else null,
            notRead?.let { say(R.string.profile_places_not_read, it.inside) },
            away?.let { say(if (known.away.size == 1) R.string.profile_places_away_one else R.string.profile_places_away, it.first) },
        )
    }

    private class Names(val inside: Filling, val first: Filling)

    /** Null when there are none. */
    private fun names(computers: List<ComputerKey>): Names? {
        val names = computers.map(computer)
        val inside = listed(names.map { it.inside() }) ?: return null
        return Names(inside, listed(names.mapIndexed { place, name -> if (place == 0) name.first() else name.inside() })!!)
    }
}

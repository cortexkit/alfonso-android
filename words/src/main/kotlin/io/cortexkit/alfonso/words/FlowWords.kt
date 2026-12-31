package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.automations.Action
import io.cortexkit.alfonso.bridge.automations.Approval
import io.cortexkit.alfonso.bridge.automations.AsksFor
import io.cortexkit.alfonso.bridge.automations.Began
import io.cortexkit.alfonso.bridge.automations.CameFrom
import io.cortexkit.alfonso.bridge.automations.Card
import io.cortexkit.alfonso.bridge.automations.ComputerName
import io.cortexkit.alfonso.bridge.automations.Decline
import io.cortexkit.alfonso.bridge.automations.Details
import io.cortexkit.alfonso.bridge.automations.DurationBound
import io.cortexkit.alfonso.bridge.automations.DurationUnit
import io.cortexkit.alfonso.bridge.automations.Empty
import io.cortexkit.alfonso.bridge.automations.Filter
import io.cortexkit.alfonso.bridge.automations.Fires
import io.cortexkit.alfonso.bridge.automations.FiresOn
import io.cortexkit.alfonso.bridge.automations.Full
import io.cortexkit.alfonso.bridge.automations.GroupCard
import io.cortexkit.alfonso.bridge.automations.GroupKey
import io.cortexkit.alfonso.bridge.automations.Hold
import io.cortexkit.alfonso.bridge.automations.Install
import io.cortexkit.alfonso.bridge.automations.InstallState
import io.cortexkit.alfonso.bridge.automations.KeptBy
import io.cortexkit.alfonso.bridge.automations.KeyNeeded
import io.cortexkit.alfonso.bridge.automations.LastRun
import io.cortexkit.alfonso.bridge.automations.Maker
import io.cortexkit.alfonso.bridge.automations.Makers
import io.cortexkit.alfonso.bridge.automations.More
import io.cortexkit.alfonso.bridge.automations.Name
import io.cortexkit.alfonso.bridge.automations.NamePart
import io.cortexkit.alfonso.bridge.automations.Note
import io.cortexkit.alfonso.bridge.automations.Outcome
import io.cortexkit.alfonso.bridge.automations.ParamKind
import io.cortexkit.alfonso.bridge.automations.PersonaName
import io.cortexkit.alfonso.bridge.automations.Question
import io.cortexkit.alfonso.bridge.automations.Reaches
import io.cortexkit.alfonso.bridge.automations.Refusal
import io.cortexkit.alfonso.bridge.automations.RemovedOn
import io.cortexkit.alfonso.bridge.automations.Run
import io.cortexkit.alfonso.bridge.automations.Sheet
import io.cortexkit.alfonso.bridge.automations.Standing
import io.cortexkit.alfonso.bridge.automations.Tapped
import io.cortexkit.alfonso.bridge.automations.TemplateCard
import io.cortexkit.alfonso.bridge.automations.Update
import io.cortexkit.alfonso.bridge.automations.View
import io.cortexkit.alfonso.bridge.automations.Which
import java.time.DateTimeException
import java.time.DayOfWeek
import java.time.ZoneId
import io.cortexkit.alfonso.bridge.ComputerName as PairedName
import io.cortexkit.alfonso.bridge.automations.Heading as GroupHeading

/**
 * The words for the pages of the flows: what runs in the person's name on their computers. The core calls them automations.
 *
 * What a flow is called, what it does and what its author says about it are somebody else's words. They stand on the page as they are.
 *
 * @property fonso what a Fonso is called. The core names them only by their ids here, and the page has the names in `fonsos`.
 * @property computer what a computer is called, for the places in which the core gives only its key.
 */
class FlowWords(private val fonso: (FonsoId) -> String?, private val computer: (ComputerKey) -> PairedName?, private val clock: Clock) {
    // ---- One flow ----

    /**
     * What a flow is called, in one piece. A list can also put the parts together itself, to set found words in bold: then it writes
     * their texts as they are and takes [moment] for the others.
     */
    fun name(name: Name, now: Long): Timed =
        named(name, now).let { (words, changesAt) -> Timed(words?.let { say(R.string.name_alone, it) } ?: say(R.string.flow_name_unknown), changesAt) }

    /** A moment inside of a name. The word before it is in the name already: "18:00", "07:30 tomorrow", "09:00 on 27 Dec". */
    fun moment(at: Long, now: Long): Timed {
        val day = clock.dayOf(at, now)
        val time = Filling.Time(clock.time(at))
        val words = when (day.away) {
            0L -> say(R.string.flow_at_today, time)
            1L -> say(R.string.flow_at_tomorrow, time)
            -1L -> say(R.string.flow_at_yesterday, time)
            else -> say(R.string.flow_at_day, time, day.date)
        }
        return Timed(words, day.changesAt)
    }

    /** Without words when nothing of the name can be seen. */
    private fun named(name: Name, now: Long, isInside: Boolean = false): Pair<Filling?, Long?> {
        var changesAt: Long? = null
        val pieces = name.parts.map { part ->
            when (part) {
                is NamePart.Text -> pieceOf(part.theirWords.text).let { if (isInside) it else Filling.Name(it.text) }
                is NamePart.At -> moment(part.at, now).let {
                    changesAt = earliest(changesAt, it.changesAt)
                    Filling.Words(it.words)
                }
            }
        }
        val isEmpty = pieces.all { (it is Filling.Quoted && it.text.isBlank()) || (it is Filling.Name && it.text.isBlank()) }
        return if (isEmpty) null to null else Filling.Pieces(pieces) to changesAt
    }

    /** "Waiting · Reaches Juniper · last run succeeded 2h ago", the last line of a card. */
    fun line(card: Card, now: Long): Timed {
        val stands = standing(card).then(reachesLine(card.reaches))
        val run = card.lastRun?.let { lastRun(it, now) } ?: return stands.always()
        return Timed(stands.then(run.words), run.changesAt)
    }

    /** How it stands. */
    fun standing(card: Card): Sentence = when (val standing = card.standing) {
        Standing.Removed -> say(R.string.flow_removed)
        is Standing.TurnedOff -> standing.fonso?.let { say(R.string.flow_turned_off_for, called(it)) } ?: say(R.string.flow_turned_off)
        is Standing.Paused -> standing.by?.let { say(R.string.flow_paused_by, called(it)) } ?: say(R.string.flow_paused)
        is Standing.AfterMove -> say(R.string.flow_doesnt_run_here)
        Standing.WaitsAfterMove -> say(R.string.flow_waits_after_move)
        Standing.WaitsForApproval -> say(R.string.flow_waits_approval)
        is Standing.NotInstalled -> say(
            when (standing.decline) {
                Decline.KeysRefused -> R.string.flow_not_installed_key
                Decline.KeysTooLate -> R.string.flow_not_installed_late
                Decline.Other -> R.string.flow_not_installed
            },
        )
        Standing.WaitsForKey -> say(R.string.flow_waits_key)
        Standing.LastRunFailed -> say(R.string.flow_last_failed)
        Standing.Waiting -> say(R.string.flow_waiting)
        Standing.Running -> say(R.string.flow_running)
        Standing.NeedsReconciling -> say(R.string.flow_reconcile)
        is Standing.Other -> say(R.string.doing_unknown)
    }

    /** Below [standing] on the sheet: what a move changed about running it, with the way back where one is offered. Null for all others. */
    fun moved(sheet: Sheet): Sentence? = when (val standing = sheet.card.standing) {
        Standing.WaitsAfterMove -> {
            (sheet.card.reaches as? Reaches.Fonso)?.let { nameOf(fonso(it.fonso)) }?.let { say(R.string.flow_moved_here, it, called(sheet.computer)) }
                ?: say(R.string.flow_moved_here_unknown, called(sheet.computer))
        }
        // The computer's finished sentence says why it doesn't run here and what helps, and stays whole.
        is Standing.AfterMove -> reported(standing.says.text)
        else -> null
    }

    private fun called(fonso: FonsoId): Filling = calledFonso(this.fonso(fonso))

    /** Whom it serves, beside the label "Reaches". */
    fun reaches(reaches: Reaches): Sentence = when (reaches) {
        Reaches.EveryFonso -> say(R.string.flow_every_fonso)
        is Reaches.Fonso -> say(R.string.name_alone, calledFonso(fonso(reaches.fonso)))
        is Reaches.Workspace -> nameOf(reaches.name?.text)?.let { say(R.string.name_alone, it) } ?: say(R.string.flow_a_workspace)
        Reaches.Nobody -> say(R.string.flow_nobody)
        Reaches.Unknown -> say(R.string.flow_reaches_unknown)
    }

    /** "Reaches Juniper", as a part of a line. Null when it names nobody. */
    fun reachesLine(reaches: Reaches): Sentence? = when (reaches) {
        Reaches.EveryFonso -> say(R.string.flow_reaches_every)
        is Reaches.Fonso -> say(R.string.flow_reaches_name, called(reaches.fonso))
        is Reaches.Workspace -> quoted(reaches.name?.text)?.let { say(R.string.flow_reaches_workspace, it) } ?: say(R.string.flow_reaches_a_workspace)
        Reaches.Nobody -> null
        Reaches.Unknown -> say(R.string.flow_reaches_unknown)
    }

    /** "last run succeeded 2h ago". It never stands at the beginning of a line. */
    fun lastRun(run: LastRun, now: Long): Timed = Ages.changed(run.at, now).inside { age ->
        val how = when (run.outcome) {
            Outcome.Succeeded -> R.string.flow_last_run_succeeded
            Outcome.Failed -> R.string.flow_last_run_failed
            Outcome.Cancelled -> R.string.flow_last_run_cancelled
            Outcome.NeedsReconciling -> R.string.flow_last_run_reconcile
            Outcome.Pending, is Outcome.Other -> R.string.flow_ran_somehow
        }
        say(how, age)
    }

    /** "Version 2", for a flow that runs. */
    fun version(version: Long): Sentence = say(R.string.flow_version, number(version))

    /** "Version 3 is waiting for approval.": the line about a newer version. */
    fun update(update: Update): Sentence = when (update) {
        is Update.WaitsForKey -> say(R.string.flow_update_waits_key, number(update.version))
        is Update.WaitsForApproval -> say(R.string.flow_update_waits_approval, number(update.version))
        is Update.NeedsKey -> say(R.string.flow_update_needs_key, number(update.version))
        is Update.NotAsked -> say(R.string.flow_update_not_asked, number(update.version))
        is Update.NotInstalled -> say(
            when (update.decline) {
                Decline.KeysRefused -> R.string.flow_update_not_installed_key
                Decline.KeysTooLate -> R.string.flow_update_not_installed_late
                Decline.Other -> R.string.flow_update_not_installed
            },
        )
    }

    /** Why nothing runs for now. The title is enough on a card; the sheet has the text, too. */
    fun hold(hold: Hold, on: ComputerKey, now: Long): Heading {
        val since = hold.since?.let { clock.near(it, now) }
        val time = since?.let { Filling.Time(it.text) }
        val (title, text) = if (hold.waitsForComputer) {
            val until = if (time == null) say(R.string.flow_hold_until) else say(R.string.flow_hold_until_since, time)
            say(R.string.flow_hold, computer(on).calledComputer()) to until
        } else {
            say(R.string.flow_hold_other) to time?.let { say(R.string.flow_hold_since, it) }
        }
        return Heading(title, text, since?.changesAt)
    }

    // ---- The three buttons ----

    fun action(action: Action): Sentence = when (action) {
        Action.Pause -> say(R.string.flow_pause)
        Action.Resume -> say(R.string.flow_resume)
        Action.Uninstall -> say(R.string.flow_uninstall)
    }

    /** The line below a button. Null for [Action.Uninstall], which asks first. */
    fun note(action: Action): Sentence? = when (action) {
        Action.Pause -> say(R.string.flow_pause_note)
        Action.Resume -> say(R.string.flow_resume_note)
        Action.Uninstall -> null
    }

    /** What became of a tap. */
    fun tapped(tapped: Tapped, on: ComputerKey): Sentence = when (tapped) {
        is Tapped.UnderWay -> when (tapped.action) {
            Action.Pause -> say(R.string.flow_pausing)
            Action.Resume -> say(R.string.flow_resuming)
            Action.Uninstall -> say(R.string.flow_uninstalling)
        }
        is Tapped.NotKnown -> say(
            when (tapped.action) {
                Action.Pause -> R.string.flow_unsure_pause
                Action.Resume -> R.string.flow_unsure_resume
                Action.Uninstall -> R.string.flow_unsure_uninstall
            },
            computer(on).calledComputer(),
        )
        is Tapped.NotReached -> say(R.string.flow_not_reached, computer(on).calledComputer())
        is Tapped.Refused -> refusal(tapped.refusal, tapped.action, computer(on))
    }

    private fun refusal(refusal: Refusal, action: Action, computer: PairedName?): Sentence = when (refusal) {
        Refusal.ManagedByCore -> when (action) {
            Action.Uninstall -> say(R.string.flow_refused_managed, computer.calledComputer())
            Action.Pause, Action.Resume -> say(R.string.flow_refused_managed_other, computer.calledComputer())
        }
        Refusal.PersonaOff -> say(R.string.flow_refused_persona_off)
        Refusal.FonsoRetired -> say(R.string.flow_refused_retired)
        Refusal.Removed -> when (action) {
            Action.Resume -> say(R.string.flow_refused_removed)
            Action.Pause, Action.Uninstall -> say(R.string.flow_refused_already_removed)
        }
        Refusal.NotFound -> say(R.string.flow_refused_gone, computer.calledComputer())
        Refusal.NotPermitted -> say(R.string.flow_refused_owner, computer.calledComputer())
        Refusal.NotConfirmed -> say(R.string.flow_refused_unconfirmed, computer.calledComputer())
        is Refusal.Other -> say(R.string.flow_refused_other, computer.calledComputer())
    }

    /** The question before something is uninstalled. The yes is [action], the no is "Cancel". */
    fun question(question: Question, now: Long): Heading {
        val (name, changesAt) = named(question.name, now, isInside = true)
        val stops = if (question.forEveryFonso) R.string.flow_uninstall_stops_every else R.string.flow_uninstall_stops
        val ask = name?.let { say(R.string.flow_uninstall_ask, it) } ?: say(R.string.flow_uninstall_ask_unknown)
        return Heading(ask, say(stops, called(question.computer)), changesAt)
    }

    // ---- Groups and templates ----

    /** The small mark on the card of a group: "Alfonso persona", "Template". Null for a flow that stands alone. */
    fun kind(group: GroupCard): Sentence? = when (group.key) {
        is GroupKey.Persona -> nameOf(group.persona?.text)?.let { say(R.string.flow_persona, it) } ?: say(R.string.flow_a_persona)
        is GroupKey.Template -> say(R.string.flow_template)
        is GroupKey.Single -> null
    }

    /** The same mark on a flow that stands alone: "Installed by Harbour". Null when nobody has a name for whoever did it, and for all others. */
    fun installedBy(card: Card): Sentence? = nameOf(card.installerName)?.let { say(R.string.flow_installed_by, it) }

    /** Beside [kind]: "7 Fonsos" for what comes with a persona, and otherwise only the number of copies. */
    fun count(group: GroupCard): Sentence =
        if (group.key is GroupKey.Persona) count(R.plurals.computer_fonsos, group.fonsos) else say(R.string.name_alone, number(group.copies))

    /** "1 failed". Null when none has. */
    fun failed(group: GroupCard): Sentence? = if (group.failed > 0) say(R.string.flows_failed, number(group.failed)) else null

    /** "2 of 5 failed", over what was found in a group. Only for the filter that shows those that have failed. */
    fun found(heading: GroupHeading, filter: Filter): Sentence? =
        if (filter.which == Which.Failed) say(R.string.flows_failed_of, number(heading.found), number(heading.copies)) else null

    /** "12 made". */
    fun made(template: TemplateCard): Sentence =
        if (template.made > 0) say(R.string.template_made, number(template.made)) else say(R.string.template_none_made)

    /** Who may make a copy. */
    fun makers(makers: Makers): Sentence = when (makers) {
        Makers.EveryFonso -> say(R.string.template_every_fonso)
        Makers.NoFonso -> say(R.string.template_no_fonso)
        is Makers.Personas -> {
            val names = makers.list.mapNotNull { nameOf(it.title?.text) }
            when {
                makers.list.isEmpty() -> say(R.string.template_no_fonso)
                names.isEmpty() -> say(R.string.template_some_persona)
                names.size < makers.list.size -> say(R.string.template_persona_or_other, names.reduce<Filling, Filling> { all, next -> words(R.string.list_comma, all, next) })
                else -> say(R.string.template_persona, listed(names, alternatives = true)!!)
            }
        }
    }

    /** What kind of thing a template asks for. The values of a choice stand below as they are. */
    fun asksFor(asks: AsksFor): Labelled = when (val kind = asks.kind) {
        is ParamKind.Choice -> Labelled(say(R.string.template_one_of), kind.list.map { it.text })
        is ParamKind.Number -> Labelled(wholeNumber(kind.min, kind.max), emptyList())
        is ParamKind.Moment -> Labelled(kind.within?.let(::within) ?: say(R.string.template_moment), emptyList())
        is ParamKind.Duration -> Labelled(say(R.string.template_duration_between, durationBound(kind.min), durationBound(kind.max)), emptyList())
        is ParamKind.Other -> Labelled(say(R.string.template_something), emptyList())
    }

    private fun wholeNumber(min: Long?, max: Long?): Sentence = when {
        min != null && max != null -> say(R.string.template_number_between, number(min), number(max))
        min != null -> say(R.string.template_number_least, number(min))
        max != null -> say(R.string.template_number_most, number(max))
        else -> say(R.string.template_number)
    }

    private fun durationBound(bound: DurationBound): Filling.Span {
        val unit = when (bound.unit) {
            DurationUnit.Seconds -> R.plurals.span_seconds
            DurationUnit.Minutes -> R.plurals.span_minutes
            DurationUnit.Hours -> R.plurals.span_hours
            DurationUnit.Days -> R.plurals.span_days
        }
        return Filling.Span(count(unit, bound.count))
    }

    private fun within(seconds: Long): Sentence {
        val end = if (seconds > Long.MAX_VALUE / SECOND) null else Spans.inWords(seconds * SECOND, 0)
        return end?.let { say(R.string.template_moment_within, Filling.Span(it.words)) } ?: say(R.string.template_moment)
    }

    /** That a copy can do without it. Null when it can't. */
    fun optional(asks: AsksFor): Sentence? = if (asks.required) null else say(R.string.template_optional)

    // ---- What the page can't show ----

    /** "Removed · 369", the last row of the list. Null when there are none. */
    fun removedRow(removed: Long): Sentence? = if (removed > 0) say(R.string.flows_removed, number(removed)) else null

    /** What stands under the removed flows of one computer. Null when all of them are there. */
    fun removed(on: RemovedOn): Sentence? =
        on.total?.takeIf { it > on.here && on.here > 0 }?.let { say(R.string.flows_removed_shown, number(on.here), number(it)) }

    /** The way to the next ones, or how reading them goes. Null when there are none. Beside [More.NotRead] stands "Try again". */
    fun more(more: More): Sentence? = when (more) {
        More.No -> null
        More.Yes -> say(R.string.flows_removed_more)
        More.OnItsWay -> say(R.string.flows_removed_reading)
        More.NotRead -> say(R.string.flows_removed_unread)
    }

    /** "Checked 3 min ago". Null in the first minute. Both moments are on the steady clock. */
    fun checked(at: Long, now: Long): Timed? = if (between(at, now) < MINUTE) null else PermissionWords.checked(at, now)

    /** Something that the person has to know about the list. @param filter the Fonso of the filter, for [Note.MayReach]. */
    fun note(note: Note, filter: FonsoId?, now: Long): Heading = when (note) {
        is Note.NotYetRead -> Heading(say(R.string.perm_note_not_yet, called(note.computer)))
        is Note.Silent -> note.since?.let { clock.near(it, now) }?.let {
            Heading(say(R.string.bell_computer_silent, called(note.computer)), say(R.string.flow_note_from, Filling.Time(it.text)), it.changesAt)
        } ?: Heading(say(R.string.flow_note_silent, called(note.computer)))
        is Note.NotAllowed -> Heading(
            when (note.why) {
                Refusal.NotPermitted -> say(R.string.flow_refused_owner, called(note.computer))
                Refusal.NotConfirmed -> say(R.string.flow_refused_unconfirmed, called(note.computer))
                Refusal.ManagedByCore, Refusal.PersonaOff, Refusal.FonsoRetired, Refusal.Removed, Refusal.NotFound, is Refusal.Other ->
                    say(R.string.flow_note_closed, called(note.computer))
            },
        )
        is Note.NotOffered -> Heading(say(R.string.flow_note_closed, called(note.computer)))
        is Note.Unreadable -> Heading(say(R.string.flow_note_unreadable, number(note.count), called(note.computer)))
        is Note.NoTemplates -> Heading(say(R.string.flow_note_no_templates, called(note.computer)))
        is Note.TemplatesUnreadable -> Heading(count(R.plurals.flow_note_templates, note.count, called(note.computer)))
        is Note.MayReach -> Heading(
            filter?.let { nameOf(fonso(it)) }?.let { count(R.plurals.flow_note_may_reach, note.count, it) } ?: count(R.plurals.flow_note_may_reach_this, note.count),
        )
    }

    /** What stands in place of the lines. */
    fun empty(empty: Empty, view: View): Sentence = when (empty) {
        Empty.Reading -> say(R.string.flows_reading)
        Empty.Nothing -> when (view) {
            is View.Groups -> say(R.string.flows_none)
            is View.Templates -> say(R.string.flows_no_templates)
            is View.Group, is View.Template, View.Removed -> say(R.string.flows_none_here)
        }
        Empty.NoHits -> noHits(view)
        Empty.NotKnown -> say(R.string.flows_unread)
    }

    private fun noHits(view: View): Sentence = when (view) {
        is View.Groups -> quoted(view.search)?.let { say(R.string.flows_no_match, it) }
            ?: say(if (view.filter.which == Which.All && view.filter.fonso != null) R.string.flows_none_reach else R.string.flows_none_fit)
        is View.Templates -> quoted(view.search)?.let { say(R.string.flows_no_template_match, it) } ?: say(R.string.flows_none_fit)
        is View.Group, is View.Template, View.Removed -> say(R.string.flows_none_fit)
    }

    /** One line in the choice of the filter. */
    fun which(which: Which): Sentence = when (which) {
        Which.All -> say(R.string.flows_filter_all)
        Which.Running -> say(R.string.flows_filter_running)
        Which.Paused -> say(R.string.flows_filter_paused)
        Which.Failed -> say(R.string.flows_filter_failed)
    }

    /** What stands on the button of the filter: "All flows", "Failed · Juniper". */
    fun filter(filter: Filter): Sentence {
        val who = filter.fonso?.let { say(R.string.name_alone, calledFonso(fonso(it))) }
        return if (filter.which == Which.All) who ?: say(R.string.flows_all) else which(filter.which).then(who)
    }

    // ---- The sheet of one flow ----

    /** Beside "Came from". Null when nobody has recorded it. */
    fun cameFrom(sheet: Sheet, now: Long): Timed? = when (val from = sheet.cameFrom) {
        is CameFrom.Persona -> (persona(from.personaName)?.let { say(R.string.flow_from_persona, it) } ?: say(R.string.flow_from_a_persona)).always()
        is CameFrom.Template -> {
            val template = nameOf(from.title?.text)
            when (val by = from.by) {
                null -> template?.let { say(R.string.flow_from_template, it) } ?: say(R.string.flow_from_a_template)
                Maker.You -> template?.let { say(R.string.flow_from_template_you, it) } ?: say(R.string.flow_from_a_template_you)
                is Maker.Fonso -> template?.let { say(R.string.flow_from_template_by, it, called(by.fonso)) } ?: say(R.string.flow_from_a_template_by, called(by.fonso))
            }.always()
        }
        is CameFrom.Installed -> from.approvedAt?.let { clock.date(it, now) }?.let {
            Timed(say(R.string.flow_installed_approved, called(from.by), Filling.Time(it.text)), it.changesAt)
        } ?: say(R.string.flow_installed_by, called(from.by)).always()
        CameFrom.NotKnown -> null
    }

    private fun persona(persona: PersonaName): Filling? = nameOf(persona.title?.text)

    /** The label beside [fires]. */
    fun firesLabel(fires: Fires): Sentence = say(if (fires.on is FiresOn.Once) R.string.flow_fires else R.string.flow_runs_on)

    /** When or on what it runs. Null when only the computer's own line says it; then that line stands there as it is. */
    fun fires(fires: Fires, now: Long): Timed? = when (val on = fires.on) {
        is FiresOn.Once -> clock.dayAndTime(on.at, now)
        is FiresOn.Daily -> daily(on)?.always()
        is FiresOn.Weekly -> weekly(on)?.always()
        is FiresOn.Every -> every(on.seconds)?.always()
        is FiresOn.Event -> event(on)?.always() ?: if (fires.line == null) say(R.string.flow_on_event, part(on.module)).always() else null
        FiresOn.AsItSays -> null
    } ?: if (fires.line == null) say(R.string.flow_when_unknown).always() else null

    /** The zone stands there only if it's another one than the phone's. */
    private fun daily(daily: FiresOn.Daily): Sentence? {
        val zone = try { ZoneId.of(daily.zone) } catch (_: DateTimeException) { return null }
        val time = clock.hour(daily.hour, daily.minute) ?: return null
        val words = say(if (daily.onWeekdays) R.string.flow_weekdays else R.string.flow_daily, time)
        return if (zone == clock.zone) words else say(R.string.flow_in_zone, Filling.Words(words), Filling.Time(zone.id.replace('_', ' ')))
    }

    private fun weekly(weekly: FiresOn.Weekly): Sentence? {
        val zone = try { ZoneId.of(weekly.zone) } catch (_: DateTimeException) { return null }
        val time = clock.hour(weekly.hour, weekly.minute) ?: return null
        val day = clock.weekday(DayOfWeek.valueOf(weekly.day.name.uppercase()))
        val words = say(R.string.flow_weekly, day, time)
        // People name a city's zone by its city, as in "Every Monday at 09:00 (New York)", without "America/" in front.
        val place = zone.id.substringAfterLast('/').replace('_', ' ')
        return if (zone == clock.zone) words else say(R.string.flow_in_zone, Filling.Words(words), Filling.Time(place))
    }

    private fun every(seconds: Long): Sentence? {
        val (unit, words) = when {
            seconds <= 0 -> return null
            seconds % (DAY / SECOND) == 0L -> (DAY / SECOND) to R.plurals.flow_every_days
            seconds % (HOUR / SECOND) == 0L -> (HOUR / SECOND) to R.plurals.flow_every_hours
            seconds % (MINUTE / SECOND) == 0L -> (MINUTE / SECOND) to R.plurals.flow_every_minutes
            else -> 1L to R.plurals.flow_every_seconds
        }
        return count(words, seconds / unit)
    }

    private fun event(event: FiresOn.Event): Sentence? = when (event.module to event.name) {
        "plexus" to "pull_request_review" -> say(R.string.flow_on_feedback)
        "magic-context" to "docs_proposal" -> say(R.string.flow_on_proposal)
        "magic-context" to "memory_keeper_list" -> say(R.string.flow_on_review)
        else -> null
    }

    /** Beside "Stops", one line for each thing that ends it. Empty when it goes on. */
    fun stops(sheet: Sheet, now: Long): List<Timed> = listOfNotNull(
        if (sheet.endsWithFirstMatch) say(R.string.flow_stops_match).always() else null,
        sheet.endsAt?.let { clock.dayAndTime(it, now) },
    )

    /** Who would put it back. Null when nobody would. */
    fun keptBy(sheet: Sheet): Sentence? = when (val by = sheet.keptBy) {
        null -> null
        is KeptBy.Persona -> persona(by.personaName)?.let { say(R.string.flow_kept_by_persona, it) } ?: say(R.string.flow_kept_by_a_persona)
        is KeptBy.Module -> say(R.string.flow_kept_by, part(by.text))
        KeptBy.Other -> say(R.string.flow_kept_by_other, called(sheet.computer))
    }

    /** A key that is missing. The name of the connection stands below as it is. */
    fun key(key: KeyNeeded): Sentence = say(R.string.flow_key_of, quoted(key.provider) ?: Filling.Quoted("…"))

    /** The button that leads to the place for it. Null once the time to add it is over. */
    fun addKey(key: KeyNeeded, now: Long): Timed? = if (key.until?.let { it <= now } == true) null else Timed(say(R.string.flow_key_add), key.until)

    /** Until when a key can be added. Null when nobody says it. */
    fun keyUntil(key: KeyNeeded, now: Long): Timed? = key.until?.let { until ->
        if (until <= now) say(R.string.flow_key_over).always()
        else clock.near(until, now).let { Timed(say(R.string.flow_key_until, Filling.Time(it.text)), earliest(it.changesAt, until)) }
    }

    /** What stands in place of the details. Null when they are there. Beside [Details.NotRead] stands "Try again". */
    fun details(sheet: Sheet): Sentence? = when (sheet.details) {
        Details.Reading -> say(R.string.flow_details_reading)
        Details.NotRead -> say(R.string.flow_details_unread)
        Details.NotYet -> say(R.string.flow_details_later)
        Details.Gone -> say(R.string.flow_refused_gone, called(sheet.computer))
        is Details.Here -> null
    }

    /** Below the runs: that there are none. */
    fun noRuns(full: Full): Sentence? = if (full.runs.isEmpty()) say(R.string.flow_no_runs) else null

    /** How many runs and installs can't be shown. Null when all are there. */
    fun unreadable(full: Full): Sentence? = if (full.unreadable > 0) count(R.plurals.flow_unreadable, full.unreadable) else null

    /** How a run has ended or stands. */
    fun outcome(run: Run): Sentence = when (run.outcome) {
        Outcome.Succeeded -> say(R.string.flow_run_succeeded)
        Outcome.Failed -> say(R.string.flow_run_failed)
        Outcome.Cancelled -> say(R.string.flow_run_cancelled)
        Outcome.NeedsReconciling -> say(R.string.flow_run_reconcile)
        Outcome.Pending -> say(R.string.flow_run_pending)
        is Outcome.Other -> say(R.string.flow_run_unknown)
        null -> say(if (run.endedAt == null) R.string.flow_run_running else R.string.flow_run_ended)
    }

    /** "4m ago", since its end or, while it runs, since its beginning. */
    fun age(run: Run, now: Long): Timed? = (run.endedAt ?: run.at)?.let { Ages.changed(it, now) }

    /** Why a run began. The name of an event is the computer's own. Null when nobody says it. */
    fun began(began: Began): Line? = when (began) {
        Began.Schedule -> Line.Ours(say(R.string.flow_began_schedule))
        Began.ByHand -> Line.Ours(say(R.string.flow_began_by_hand))
        is Began.Event -> Line.Own(began.theirWords.text)
        Began.NotKnown -> null
    }

    /** "Version 3 · Approved". */
    fun install(install: Install, on: ComputerName): Sentence {
        val state = when (val state = install.state) {
            InstallState.Pending -> say(R.string.flow_install_pending)
            InstallState.Approved -> say(R.string.flow_install_approved)
            InstallState.Declined -> say(R.string.flow_install_declined)
            is InstallState.NotInstalled -> say(
                when (state.decline) {
                    Decline.KeysRefused -> R.string.flow_not_installed_key
                    Decline.KeysTooLate -> R.string.flow_not_installed_late
                    Decline.Other -> R.string.flow_not_installed
                },
            )
            InstallState.Expired -> say(R.string.flow_install_expired)
            InstallState.Rejected -> say(R.string.flow_install_rejected, called(on))
            InstallState.Stale -> say(R.string.flow_install_stale)
            is InstallState.Other -> say(R.string.flow_install_unknown)
        }
        return say(R.string.flow_install_head, number(install.version), Filling.Words(state))
    }

    fun age(install: Install, now: Long): Timed? = (install.decidedAt ?: install.askedAt)?.let { Ages.changed(it, now) }

    /** "Asked by Juniper · on an approval card". Null when nothing of it is known. */
    fun asked(install: Install): Sentence? {
        val by = when (val by = install.askedBy) {
            null -> null
            Maker.You -> say(R.string.flow_asked_by_you)
            is Maker.Fonso -> say(R.string.flow_asked_by, called(by.fonso))
        }
        val how = when (val approval = install.approval) {
            null, Approval.Other -> null
            Approval.Card -> say(R.string.flow_on_card)
            is Approval.EarlierCard -> approval.from?.let { say(R.string.flow_on_earlier_card, number(it)) } ?: say(R.string.flow_on_an_earlier_card)
            is Approval.Rule -> quoted(approval.theirWords?.text)?.let { say(R.string.flow_by_rule, it) } ?: say(R.string.flow_by_a_rule)
        }
        return by?.then(how) ?: how
    }

    private fun called(computer: ComputerName) = PairedName(computer.name, computer.mark).calledComputer()
}

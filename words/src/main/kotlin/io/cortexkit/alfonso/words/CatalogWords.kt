package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName as BridgeComputerName
import io.cortexkit.alfonso.bridge.catalog.Blocker
import io.cortexkit.alfonso.bridge.catalog.Button
import io.cortexkit.alfonso.bridge.catalog.ByItself
import io.cortexkit.alfonso.bridge.catalog.CheckTrouble
import io.cortexkit.alfonso.bridge.catalog.Chosen
import io.cortexkit.alfonso.bridge.catalog.ComputerName as CatalogComputerName
import io.cortexkit.alfonso.bridge.catalog.Filter
import io.cortexkit.alfonso.bridge.catalog.Kind
import io.cortexkit.alfonso.bridge.catalog.List as CatalogList
import io.cortexkit.alfonso.bridge.catalog.Memory
import io.cortexkit.alfonso.bridge.catalog.Module
import io.cortexkit.alfonso.bridge.catalog.Newer
import io.cortexkit.alfonso.bridge.catalog.NoButton
import io.cortexkit.alfonso.bridge.catalog.Note
import io.cortexkit.alfonso.bridge.catalog.OnComputer
import io.cortexkit.alfonso.bridge.catalog.OneVersion
import io.cortexkit.alfonso.bridge.catalog.Package
import io.cortexkit.alfonso.bridge.catalog.Platform
import io.cortexkit.alfonso.bridge.catalog.Public
import io.cortexkit.alfonso.bridge.catalog.PublicTrouble
import io.cortexkit.alfonso.bridge.catalog.Published
import io.cortexkit.alfonso.bridge.catalog.Reason as UpdateReason
import io.cortexkit.alfonso.bridge.catalog.Row
import io.cortexkit.alfonso.bridge.catalog.Seen
import io.cortexkit.alfonso.bridge.catalog.State
import io.cortexkit.alfonso.bridge.catalog.Switch
import io.cortexkit.alfonso.bridge.catalog.SwitchStatus
import io.cortexkit.alfonso.bridge.catalog.Title
import io.cortexkit.alfonso.bridge.catalog.Trouble
import io.cortexkit.alfonso.bridge.catalog.UpdateCheck
import io.cortexkit.alfonso.bridge.catalog.UpdateHow
import io.cortexkit.alfonso.bridge.catalog.Used
import io.cortexkit.alfonso.bridge.catalog.UsedByFonso
import io.cortexkit.alfonso.bridge.catalog.UsedInProject
import io.cortexkit.alfonso.bridge.catalog.Users
import io.cortexkit.alfonso.bridge.catalog.WhichComputer
import io.cortexkit.alfonso.bridge.features.PackagePage

/**
 * The words for the catalog: the list of packages, the switch for automatic updates, and the page of one package.
 *
 * Titles, package names, scopes, summaries and the words of a publisher stand on the page as they are, never inside our
 * sentences as if the app had said them. `List` and `State` below are the catalog's own.
 */
object CatalogWords {
    // ---- The list ----

    fun filter(filter: Filter): Sentence = when (filter) {
        Filter.All -> say(R.string.cat_filter_all)
        Filter.Plugins -> say(R.string.cat_filter_plugins)
        Filter.Skills -> say(R.string.cat_filter_skills)
        Filter.Flows -> say(R.string.cat_filter_flows)
        Filter.Personas -> say(R.string.cat_filter_personas)
        Filter.MemoryPacks -> say(R.string.cat_filter_memory_packs)
        Filter.Abilities -> say(R.string.cat_filter_abilities)
    }

    /** The kind of a package. A kind from a later catalog is a package, as on the iPhone. */
    fun kind(kind: Kind): Sentence = when (kind) {
        Kind.Plugin -> say(R.string.cat_kind_plugin)
        Kind.Skill -> say(R.string.cat_kind_skill)
        Kind.Flow -> say(R.string.cat_kind_flow)
        Kind.Persona -> say(R.string.cat_kind_persona)
        Kind.MemoryPack -> say(R.string.cat_kind_memory_pack)
        Kind.Ability -> say(R.string.cat_kind_ability)
        Kind.Other -> say(R.string.cat_kind_package)
    }

    /** The title as its publisher wrote it, on a row of its own. */
    fun title(title: Title): Line = own(title.text) ?: Line.Ours(say(R.string.cat_a_package))

    /** The publisher's scope beside a title that isn't CortexKit's. Null when there is none. */
    fun scope(title: Title): Line? = own(title.scope)

    fun summary(row: Row): Line? = own(row.summary)

    /** The exact name of the package, on a row of its own (it has a slash, so it never goes into a sentence). */
    fun packageName(row: Row): Line = own(row.id.name) ?: Line.Ours(say(R.string.cat_a_package))

    /**
     * What stands beside the kind of a row: "Flow · Used by 4 Fonsos", or "Plugin · Reads 2 · Not installed". What isn't known has no place there.
     * A plugin that changes nothing says so, because without a word it would look like one that hasn't told how much it changes.
     */
    fun rowDetail(row: Row): Sentence? = kind(row.kind)
        .then(row.reads?.let { say(R.string.cat_row_reads, Filling.Number(it)) })
        .then(row.changes?.let { say(R.string.cat_row_changes, Filling.Number(it)) })
        .then(used(row.used, row.soleFonsoName))

    fun updateLabel(update: Boolean): Sentence? = if (update) say(R.string.cat_update_available) else null

    /** The publisher under a title. Only a certified publisher gets the name CortexKit and its seal. */
    fun publisher(publisher: io.cortexkit.alfonso.bridge.catalog.Publisher?): Line? = when {
        publisher == null -> null
        publisher.isCertified -> Line.Ours(say(R.string.part_of_core))
        else -> own(publisher.name)
    }

    /** Where a package is used. What a computer hasn't said has no line. [soleFonso] is the name of the only Fonso, when it's known. */
    fun used(used: Used, soleFonso: String? = null): Sentence? = when (used) {
        Used.NotInstalled -> say(R.string.cat_not_installed)
        Used.ByNobody -> say(R.string.cat_not_in_use)
        Used.NotKnown -> null
        is Used.By -> countLine(used, nameOf(soleFonso))
    }

    internal fun usedByFonsos(fonsos: Long, isAll: Boolean): Sentence =
        count(if (isAll) R.plurals.cat_used_by_fonsos else R.plurals.cat_used_at_least_fonsos, fonsos)

    private fun countLine(used: Used.By, soleFonso: Filling?): Sentence? {
        val (fonsos, projects, computers, isAll) = used
        if (fonsos > 0 && projects > 0) return when {
            soleFonso != null -> count(if (isAll) R.plurals.cat_used_by_name_and_projects else R.plurals.cat_used_at_least_name_and_projects, projects, soleFonso)
            fonsos == 1L -> count(if (isAll) R.plurals.cat_used_by_one_fonso_and_projects else R.plurals.cat_used_at_least_one_fonso_and_projects, projects)
            else -> count(if (isAll) R.plurals.cat_used_by_fonsos_and_projects else R.plurals.cat_used_at_least_fonsos_and_projects, projects, number(fonsos))
        }
        if (fonsos > 0) return soleFonso?.let { say(if (isAll) R.string.cat_used_by else R.string.cat_used_at_least, it) } ?: usedByFonsos(fonsos, isAll)
        if (projects > 0) return count(if (isAll) R.plurals.cat_used_by_projects else R.plurals.cat_used_at_least_projects, projects)
        val personal = computers.map { personalUse(it) }.reduceOrNull { all, next -> all.then(next) }
        if (personal != null) return personal
        return if (isAll) say(R.string.cat_not_in_use) else say(R.string.cat_use_unknown)
    }

    private fun personalUse(computer: WhichComputer): Sentence {
        val paired = computer.paired
        return if (paired != null) say(R.string.cat_personal_on, paired.bridge().calledComputer())
        else say(R.string.cat_personal_unknown)
    }

    /** How the public catalog stands beside its rows. */
    fun publicNotes(public: Public): List<Sentence> {
        val lines = when (public.trouble) {
            null -> if (public.isReading) listOf(say(R.string.cat_public_reading)) else emptyList()
            PublicTrouble.NoAnswer, is PublicTrouble.Refused, PublicTrouble.Unreadable, PublicTrouble.Endless -> listOf(
                say(if (public.readAt != null) R.string.cat_public_stale else R.string.cat_public_unreachable),
            )
        }
        return lines + if (public.isPartial) listOf(say(R.string.cat_public_partial)) else emptyList()
    }

    /** "Showing what was there at 14:02" when what stands is from before. Null when there is no such moment. */
    fun readAt(public: Public, clock: Clock): Sentence? {
        val at = public.readAt ?: return null
        return if (public.trouble != null) say(R.string.cat_there_at, Filling.Time(clock.time(at))) else null
    }

    /** One computer that the list is still asking, that doesn't answer, or whose answer has a hole. */
    fun note(note: Note, clock: Clock): Sentence = when (note) {
        is Note.Checking -> say(R.string.cat_computer_stale)
        is Note.Silent -> note.since?.let {
            say(R.string.cat_computer_silent_at, note.computer.bridge().calledComputer(), Filling.Time(clock.time(it)))
        } ?: say(R.string.cat_computer_silent, note.computer.bridge().calledComputer())
        is Note.Refused -> say(R.string.cat_computer_refused, note.computer.bridge().calledComputer())
        is Note.Unreadable -> say(R.string.cat_computer_partial)
    }

    /** What stands in place of an empty list. Null as long as there may still be packages. */
    fun empty(list: CatalogList, search: String): Sentence? {
        if (!list.isSurelyEmpty) return null
        val query = quoted(search) ?: return say(R.string.cat_no_packages)
        return say(R.string.cat_no_match, query)
    }

    // ---- The switch for automatic updates ----

    fun switchStatus(switch: Switch?): Sentence? {
        val status = switch?.status ?: return null
        return when (status) {
            SwitchStatus.Unavailable -> say(R.string.cat_switch_unavailable)
            SwitchStatus.Checking -> say(R.string.cat_switch_checking)
            SwitchStatus.ChangedElsewhere -> say(R.string.cat_switch_elsewhere)
            SwitchStatus.NotConfirmed -> say(R.string.cat_switch_unconfirmed)
            SwitchStatus.NotChanged -> say(R.string.cat_switch_not_changed)
            SwitchStatus.NotReady -> say(R.string.cat_switch_not_ready)
            SwitchStatus.NotVerified -> say(R.string.cat_switch_not_verified)
        }
    }

    // ---- One package ----

    /** What stands in place of a package that neither the public catalog nor a computer has. Null when there is one. */
    fun packageMissing(page: PackagePage): Sentence? =
        if (page.its == null) say(R.string.cat_package_unavailable) else null

    /** "Not from CortexKit. ..." for a scope that isn't CortexKit's. Null for CortexKit and for GitHub packages. */
    fun publisherWarning(pkg: Package): Sentence? = pkg.outside?.let {
        say(R.string.cat_outside_publisher, marked(it))
    }

    fun versionLine(publisher: io.cortexkit.alfonso.bridge.catalog.Publisher?, version: String?): Sentence? {
        val v = nameOf(version) ?: Filling.Name("…")
        val by: Filling = when {
            publisher?.isCertified == true -> Filling.Words(say(R.string.part_of_core))
            publisher != null -> marked(publisher.name).let { Filling.Words(say(R.string.quoted, it)) }
            else -> return say(R.string.cat_version_label, v)
        }
        return say(R.string.parts, by, Filling.Words(say(R.string.cat_version_label, v)))
    }

    /** "Works on": the systems that a package runs on, or null when nobody said. */
    fun platforms(platforms: List<Platform>): Sentence? {
        val names = platforms.distinct().map { words(platformName(it)) }
        return listed(names)?.let { say(R.string.name_alone, it) }
    }

    private fun platformName(platform: Platform): Int = when (platform) {
        Platform.MacOs -> R.string.cat_platform_macos
        Platform.Windows -> R.string.cat_platform_windows
        Platform.Linux -> R.string.cat_platform_linux
        Platform.Other -> R.string.cat_platform_other
    }

    /** Label for "Published". The day itself stands beside it, written by `Clock.day` or `Clock.date`. */
    fun publishedLabel(): Sentence = say(R.string.cat_published_label)

    fun publishedDay(published: Published, now: Long, clock: Clock): Timed? {
        val at = published.at ?: return null
        val day = clock.date(at, now)
        return Timed(say(R.string.name_alone, Filling.Time(day.text)), day.changesAt)
    }

    fun labelWorksOn(): Sentence = say(R.string.cat_works_on)
    fun labelHere(): Sentence = say(R.string.cat_here_label)
    fun labelOnComputers(): Sentence = say(R.string.cat_on_computers)
    fun labelUsedBy(): Sentence = say(R.string.cat_used_by_label)
    fun canLabel(): Sentence = say(R.string.cat_can_label)
    fun turnOnForFonso(): Sentence = say(R.string.cat_turn_on_for)
    fun removeOnComputerLabel(): Sentence = say(R.string.cat_remove_on_computer)
    fun switchTitleLabel(): Sentence = say(R.string.cat_switch_title)
    fun switchScopeText(): Sentence = say(R.string.cat_switch_scope)
    fun switchAccessText(): Sentence = say(R.string.cat_switch_access)

    /** What it can read and change, as counted facts. The tools' own names are not in the catalog's page value. */
    fun toolFacts(published: Published, kind: Kind): List<Pair<Sentence, Sentence>> {
        if (published.actionsComeLater) return emptyList()
        val readLabel = if (kind == Kind.Ability) say(R.string.cat_read_tools) else say(R.string.cat_reads_label)
        val actLabel = if (kind == Kind.Ability) say(R.string.cat_action_tools) else say(R.string.cat_changes_label)
        return buildList {
            published.reads?.let { add(readLabel to say(R.string.name_alone, number(it))) }
            published.changes?.let { add(actLabel to say(R.string.name_alone, number(it))) }
        }
    }

    fun toolNote(published: Published): Sentence? =
        if (published.actionsComeLater) say(R.string.cat_tools_later) else null

    /** What a memory pack is for: "project", "agent" or "base". A word of a later version gets the general line. */
    fun memoryRole(role: String?): Sentence? = when (role) {
        null -> null
        "project" -> say(R.string.cat_role_project)
        "agent" -> say(R.string.cat_role_fonsos)
        "base" -> say(R.string.cat_role_base)
        else -> say(R.string.cat_role_other)
    }

    fun memorySummary(memory: Memory): Line? = own(memory.summary)

    /** How a package stands on one computer. */
    fun state(state: State): Sentence = when (state) {
        is State.Ready -> say(R.string.cat_state_ready).then(
            if (state.isGoing) say(R.string.cat_removal_pending) else null,
        )
        State.NeedsApproval -> say(R.string.cat_state_needs_approval)
        is State.NotReady -> {
            val names = state.waitsFor.map { serviceCalled(it.id) }
            val joined = listed(names)
            if (joined == null) say(R.string.cat_state_not_ready)
            else say(R.string.cat_not_ready_waiting, joined)
        }
        State.NotAvailable -> say(R.string.cat_state_not_available)
        State.NotInstalled -> say(R.string.cat_not_installed)
        State.Unknown -> say(R.string.cat_state_unknown)
        State.Offline -> say(R.string.cat_state_offline)
    }

    fun seen(seen: Seen): Sentence? = when (seen) {
        Seen.Now, Seen.Never -> null
        is Seen.Earlier -> say(R.string.cat_earlier_results)
    }

    fun chosen(chosen: Chosen): Sentence = when (chosen) {
        is Chosen.Version -> say(R.string.cat_version_label, nameOf(chosen.version) ?: Filling.Name("…"))
        Chosen.Nothing -> say(R.string.cat_not_selected)
        Chosen.Unknown -> say(R.string.cat_chosen_unknown)
    }

    fun blocker(blocker: Blocker?): Sentence? = blocker?.let { trouble(it.what, it.module) }

    fun trouble(trouble: Trouble, module: Module? = null): Sentence = when (trouble) {
        Trouble.ServiceSilent -> module?.let { say(R.string.cat_trouble_silent, part(it.id)) } ?: say(R.string.cat_trouble_silent_unknown)
        Trouble.ServiceRefused -> module?.let { say(R.string.cat_trouble_refused, part(it.id)) } ?: say(R.string.cat_trouble_refused_unknown)
        Trouble.ServiceUnclear -> module?.let { say(R.string.cat_trouble_unclear, part(it.id)) } ?: say(R.string.cat_trouble_unclear_unknown)
        Trouble.RegistrySilent -> say(R.string.cat_trouble_registry)
        Trouble.PublisherNotApproved -> say(R.string.cat_trouble_publisher)
        Trouble.ChosenAnew -> say(R.string.cat_trouble_chosen)
        is Trouble.Other -> say(R.string.cat_trouble_other)
    }

    /** A service of CortexKit by its id. The five that take packages have names; any other is "Unnamed service". */
    fun service(id: String): Sentence = say(R.string.name_alone, serviceCalled(id))

    private fun serviceCalled(id: String): Filling = when (id) {
        "automations" -> part("basal")
        "basal", "prefrontal", "plexus", "cerebellum", "magic-context" -> part(id)
        else -> calledService(null)
    }

    fun newerLine(newer: Newer): Sentence? = when (newer) {
        is Newer.Available -> say(R.string.cat_update_version, nameOf(newer.version) ?: Filling.Name("…"))
        Newer.None, Newer.Unknown -> null
    }

    fun newerUnknown(newer: Newer): Sentence? =
        if (newer is Newer.Unknown) say(R.string.cat_update_unknown) else null

    fun needsApprovalNote(newer: Newer): Sentence? =
        if (newer is Newer.Available && newer.needsApproval) say(R.string.cat_state_needs_approval) else null

    fun updateHow(how: UpdateHow, now: Long, clock: Clock): Timed? = when (how) {
        UpdateHow.ByItself -> Timed(say(R.string.cat_how_by_itself), null)
        is UpdateHow.ByHand -> reason(how.reason, now, clock)
        UpdateHow.NotSaid -> null
    }

    fun reason(reason: UpdateReason, now: Long, clock: Clock): Timed = when (reason) {
        UpdateReason.Major -> Timed(say(R.string.cat_reason_major), null)
        is UpdateReason.TooNew -> {
            val at = reason.at
            if (at == null) {
                Timed(say(R.string.cat_reason_person), null)
            } else {
                val near = clock.near(at, now)
                Timed(say(R.string.cat_reason_too_new, Filling.Time(near.text)), near.changesAt)
            }
        }
        UpdateReason.Publisher -> Timed(say(R.string.cat_reason_publisher), null)
        UpdateReason.Access -> Timed(say(R.string.cat_reason_access), null)
        UpdateReason.Choices -> Timed(say(R.string.cat_reason_choices), null)
        UpdateReason.Connection -> Timed(say(R.string.cat_reason_connection), null)
        UpdateReason.Removes -> Timed(say(R.string.cat_reason_removes), null)
        UpdateReason.Tried -> Timed(say(R.string.cat_reason_tried), null)
        UpdateReason.ReviewIncomplete -> Timed(say(R.string.cat_reason_incomplete), null)
        UpdateReason.Other -> Timed(say(R.string.cat_reason_person), null)
    }

    fun cameByItself(by: ByItself?, now: Long, clock: Clock): Timed? {
        by ?: return null
        val day = clock.date(by.at, now)
        return Timed(say(R.string.cat_came_by_itself, Filling.Time(day.text)), day.changesAt)
    }

    fun versionTitle(version: OneVersion): Line? = version.title?.let { title(it) }

    fun selection(isChosen: Boolean?): Sentence? = when (isChosen) {
        true -> say(R.string.cat_selected)
        false -> say(R.string.cat_not_selected)
        null -> null
    }

    fun wantedItself(isWanted: Boolean?): Sentence? =
        if (isWanted == false) say(R.string.cat_only_dependency) else null

    fun neededBy(version: OneVersion): List<Line> = version.neededBy.orEmpty().mapNotNull(::own)

    fun githubLines(version: OneVersion): List<Line> {
        val github = version.github ?: return emptyList()
        return listOfNotNull(own(github.repository), github.skill?.let(::own))
    }

    fun usersLine(users: Users): Sentence? =
        countLine(Used.By(users.fonsos.size.toLong(), users.projects.size.toLong(), users.computers, users.isAll), null)

    /** The last chip below a package that many Fonsos use: "Show all 44". */
    fun showAll(users: Users): Sentence = say(R.string.cat_show_all, number(users.fonsos.size.toLong()))

    fun userName(user: UsedByFonso): Line = own(user.name) ?: Line.Ours(say(R.string.a_fonso_first))

    fun projectName(project: UsedInProject): Line = own(project.name) ?: Line.Ours(say(R.string.cat_a_project))

    fun personalComputerLine(computer: WhichComputer): Sentence = personalUse(computer)

    fun checkNotes(check: UpdateCheck?): List<Sentence> {
        check ?: return emptyList()
        val failed = check.failed.map { trouble(it.why) }.distinct()
        return (if (check.complete) emptyList() else listOf(say(R.string.cat_check_incomplete))) + failed
    }

    fun checkWhom(failed: io.cortexkit.alfonso.bridge.catalog.FailedCheck): Line? = own(failed.whom)

    fun trouble(why: CheckTrouble): Sentence = when (why) {
        CheckTrouble.Unreachable -> say(R.string.cat_check_unreachable)
        CheckTrouble.Invalid -> say(R.string.cat_check_invalid)
        CheckTrouble.TooMany -> say(R.string.cat_check_toomany)
        CheckTrouble.NoRegistry -> say(R.string.cat_check_no_registry)
        CheckTrouble.Other -> say(R.string.cat_check_other)
    }

    // ---- The one button ----

    fun button(button: Button): Sentence? = when (button) {
        is Button.Install -> say(R.string.cat_review_install)
        is Button.Update -> say(R.string.cat_review_update_to, nameOf(button.to) ?: Filling.Name("…"))
        is Button.None -> noButton(button.why)
    }

    fun noButton(why: NoButton): Sentence? = when (why) {
        NoButton.Installed -> null
        NoButton.Checking -> say(R.string.cat_checking)
        NoButton.NotInTheCatalog -> say(R.string.cat_no_button_not_listed)
        NoButton.ListingIsOld -> say(R.string.cat_no_button_old)
        NoButton.NoComputerAnswers -> say(R.string.cat_no_button_no_answer)
        NoButton.NoComputer -> say(R.string.cat_no_button_no_computer)
        NoButton.NotFromThePhone -> say(R.string.cat_no_button_not_phone)
        NoButton.Unclear -> say(R.string.cat_no_button_unclear)
        NoButton.NotUnderstood -> say(R.string.cat_no_button_not_understood)
    }

    /** The way to a review on one computer that needs approval: "Review on attic…". */
    fun reviewOn(computer: CatalogComputerName): Sentence =
        say(R.string.cat_review_on, computer.bridge().calledComputer())
}

private fun CatalogComputerName.bridge() = BridgeComputerName(name, mark)

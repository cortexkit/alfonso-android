package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName as BridgeComputerName
import io.cortexkit.alfonso.bridge.approval.Pale
import io.cortexkit.alfonso.bridge.approval.Part as ApprovalPart
import io.cortexkit.alfonso.bridge.install.AccessBox
import io.cortexkit.alfonso.bridge.install.AccessChange
import io.cortexkit.alfonso.bridge.install.AccessOperation
import io.cortexkit.alfonso.bridge.install.Aspect
import io.cortexkit.alfonso.bridge.install.Asked
import io.cortexkit.alfonso.bridge.install.Changed
import io.cortexkit.alfonso.bridge.install.Choice
import io.cortexkit.alfonso.bridge.install.ChoiceKind
import io.cortexkit.alfonso.bridge.install.Choices
import io.cortexkit.alfonso.bridge.install.Choosing
import io.cortexkit.alfonso.bridge.install.Comparison
import io.cortexkit.alfonso.bridge.install.Content
import io.cortexkit.alfonso.bridge.install.Difference
import io.cortexkit.alfonso.bridge.install.End as InstallEnd
import io.cortexkit.alfonso.bridge.install.Failure
import io.cortexkit.alfonso.bridge.install.FileChange
import io.cortexkit.alfonso.bridge.install.FileState
import io.cortexkit.alfonso.bridge.install.Files
import io.cortexkit.alfonso.bridge.install.Flaw
import io.cortexkit.alfonso.bridge.install.Flow
import io.cortexkit.alfonso.bridge.install.FlowUpdate
import io.cortexkit.alfonso.bridge.install.FlowUpdateWhy
import io.cortexkit.alfonso.bridge.install.From
import io.cortexkit.alfonso.bridge.install.Here
import io.cortexkit.alfonso.bridge.install.Line as InstallLine
import io.cortexkit.alfonso.bridge.install.Mark
import io.cortexkit.alfonso.bridge.install.More
import io.cortexkit.alfonso.bridge.install.Need
import io.cortexkit.alfonso.bridge.install.NeededBy
import io.cortexkit.alfonso.bridge.install.NoYes
import io.cortexkit.alfonso.bridge.install.NotChecked
import io.cortexkit.alfonso.bridge.install.NotSent
import io.cortexkit.alfonso.bridge.install.Package as ReviewPackage
import io.cortexkit.alfonso.bridge.install.PackageKind
import io.cortexkit.alfonso.bridge.install.Page as InstallPage
import io.cortexkit.alfonso.bridge.install.Permissions
import io.cortexkit.alfonso.bridge.install.Plugin
import io.cortexkit.alfonso.bridge.install.PluginAction
import io.cortexkit.alfonso.bridge.install.PluginRow
import io.cortexkit.alfonso.bridge.install.PluginUpdate
import io.cortexkit.alfonso.bridge.install.Prose
import io.cortexkit.alfonso.bridge.install.Recipient
import io.cortexkit.alfonso.bridge.install.Refusal
import io.cortexkit.alfonso.bridge.install.Review
import io.cortexkit.alfonso.bridge.install.Risk
import io.cortexkit.alfonso.bridge.install.Row as FlowRow
import io.cortexkit.alfonso.bridge.install.Saved
import io.cortexkit.alfonso.bridge.install.Scope
import io.cortexkit.alfonso.bridge.install.ScopeRow
import io.cortexkit.alfonso.bridge.install.Section
import io.cortexkit.alfonso.bridge.install.Service
import io.cortexkit.alfonso.bridge.install.SignIn
import io.cortexkit.alfonso.bridge.install.Source
import io.cortexkit.alfonso.bridge.install.State as InstallState
import io.cortexkit.alfonso.bridge.install.Status
import io.cortexkit.alfonso.bridge.install.Subject
import io.cortexkit.alfonso.bridge.install.TextContent
import io.cortexkit.alfonso.bridge.install.TextOf
import io.cortexkit.alfonso.bridge.install.TextPage
import io.cortexkit.alfonso.bridge.install.TextState
import io.cortexkit.alfonso.bridge.install.Tools
import io.cortexkit.alfonso.bridge.install.UnderWay
import io.cortexkit.alfonso.bridge.install.UsedBy
import io.cortexkit.alfonso.bridge.install.User
import io.cortexkit.alfonso.bridge.install.What
import io.cortexkit.alfonso.bridge.install.Wrong

/**
 * The words of the sheet for installing, updating or approving a package, and of the review on it.
 *
 * What an author, a publisher or a computer has written stands as `Line.Own` on a row of its own, or between quotation
 * marks. A refusal that needs a newer app is `Refusal.NeedsNewerApp`; the sheet's own `Failure` has no variant for it.
 */
object InstallWords {
    // ---- Heading, the yes, and when it runs out ----

    fun title(asked: Asked): Sentence = title(asked.what, asked.kind, asked.computer)

    fun title(what: What, kind: PackageKind, computer: String? = null): Sentence = when (what) {
        What.Add -> say(addTitle(kind))
        is What.Update -> say(updateTitle(kind))
        What.ApproveHere -> say(approveHereTitle(kind), computerName(computer).calledComputer())
    }

    private fun addTitle(kind: PackageKind): Int = when (kind) {
        PackageKind.Plugin -> R.string.pkg_title_add_plugin
        PackageKind.Skill -> R.string.pkg_title_add_skill
        PackageKind.Flow -> R.string.pkg_title_add_flow
        PackageKind.Persona -> R.string.pkg_title_add_persona
        PackageKind.MemoryPack -> R.string.pkg_title_add_memory_pack
        PackageKind.Ability -> R.string.pkg_title_add_ability
        is PackageKind.Other -> R.string.pkg_title_add_package
    }

    private fun updateTitle(kind: PackageKind): Int = when (kind) {
        PackageKind.Plugin -> R.string.pkg_title_update_plugin
        PackageKind.Skill -> R.string.pkg_title_update_skill
        PackageKind.Flow -> R.string.pkg_title_update_flow
        PackageKind.Persona -> R.string.pkg_title_update_persona
        PackageKind.MemoryPack -> R.string.pkg_title_update_memory_pack
        PackageKind.Ability -> R.string.pkg_title_update_ability
        is PackageKind.Other -> R.string.pkg_title_update_package
    }

    private fun approveHereTitle(kind: PackageKind): Int = when (kind) {
        PackageKind.Plugin -> R.string.pkg_title_allow_plugin
        PackageKind.Skill -> R.string.pkg_title_allow_skill
        PackageKind.Flow -> R.string.pkg_title_allow_flow
        PackageKind.Persona -> R.string.pkg_title_allow_persona
        PackageKind.MemoryPack -> R.string.pkg_title_allow_memory_pack
        PackageKind.Ability -> R.string.pkg_title_allow_ability
        is PackageKind.Other -> R.string.pkg_title_allow_package
    }

    /** The kind word of a package in a review. A sort that this version doesn't know is a package. */
    fun kind(kind: PackageKind): Sentence = when (kind) {
        PackageKind.Plugin -> say(R.string.cat_kind_plugin)
        PackageKind.Skill -> say(R.string.cat_kind_skill)
        PackageKind.Flow -> say(R.string.cat_kind_flow)
        PackageKind.Persona -> say(R.string.cat_kind_persona)
        PackageKind.MemoryPack -> say(R.string.cat_kind_memory_pack)
        PackageKind.Ability -> say(R.string.cat_kind_ability)
        is PackageKind.Other -> say(R.string.cat_kind_package)
    }

    /** The yes on the button. When the person will be asked twice it says so on the button. */
    fun yes(what: What, computer: String?, asksTwice: Boolean, means: Means): Sentence {
        val base = when (what) {
            What.Add -> say(R.string.pkg_yes_base_install)
            is What.Update -> say(R.string.pkg_yes_base_update)
            What.ApproveHere -> say(R.string.pkg_yes_base_allow_on, computerName(computer).calledComputer())
        }
        val once = means.with(base)
        return if (asksTwice) say(R.string.pkg_yes_twice, Filling.Words(once)) else once
    }

    /** Above or below the button when the person will be asked twice. Null when once is enough. */
    fun twiceNote(asksTwice: Boolean, computer: String?): Sentence? =
        if (asksTwice) say(R.string.pkg_asks_twice_note, computerName(computer).calledComputer()) else null

    /** "Expires in 5 min." with whole minutes rounded up. Null when no time is shown or the review is over. */
    fun expires(end: InstallEnd?, steady: Long): Timed? {
        val at = (end as? InstallEnd.At)?.at ?: return null
        val left = Spans.countdown(at, steady, seconds = false) ?: return null
        return left.insideSpan { say(R.string.verify_expires, it) }
    }

    fun endNote(end: InstallEnd?): Sentence? = when (end) {
        null, is InstallEnd.At -> null
        InstallEnd.NotKnown -> say(R.string.pkg_end_not_known)
    }

    // ---- How the sheet stands ----

    fun state(page: InstallPage): List<Sentence> =
        state(page.state, page.computer.name, page.asked.kind, page.asked.what)

    fun state(
        state: InstallState,
        computer: String? = null,
        kind: PackageKind? = null,
        what: What? = null,
    ): List<Sentence> = when (state) {
        InstallState.Checking -> listOf(say(R.string.pkg_state_checking))
        InstallState.Reviewing -> emptyList()
        InstallState.Signing -> listOf(say(R.string.approval_verifying))
        is InstallState.Failed -> failureLines(state.failure, computer)
        InstallState.Saving -> listOf(
            say(if (what is What.ApproveHere) R.string.pkg_saving_approval else R.string.pkg_saving),
            say(R.string.pkg_you_can_close),
        )
        is InstallState.NoReply -> listOf(
            say(R.string.pkg_no_reply, computerName(computer).calledComputer()),
            say(if (state.isAsking) R.string.pkg_no_reply_looking else R.string.pkg_no_reply_check),
        )
        InstallState.NeverArrived -> listOf(
            say(R.string.pkg_never_arrived, computerName(computer).calledComputer()),
        )
        is InstallState.Saved -> savedLines(state.saved, kind)
        is InstallState.Refused -> listOf(refusal(state.refusal, computer), say(R.string.pkg_nothing_installed))
        is InstallState.NotSent -> listOf(notSent(state.notSent, computer))
    }

    private fun savedLines(saved: Saved, kind: PackageKind?): List<Sentence> = listOfNotNull(
        say(R.string.pkg_saved_version, nameOf(saved.version) ?: Filling.Name("…")),
        if (kind == PackageKind.Persona) say(R.string.pkg_saved_no_hire) else null,
    )

    /** How a package stands on one computer after a yes, such as "Ready to use" or "Not ready yet". */
    fun here(here: Here): Sentence = when (here) {
        Here.Ready -> say(R.string.cat_state_ready)
        is Here.Waiting -> {
            val names = here.modules.mapNotNull { nameOf(it) }.let { list -> if (list.isEmpty()) null else listed(list) }
            if (names == null) say(R.string.cat_state_not_ready) else say(R.string.cat_not_ready_waiting, names)
        }
        Here.NeedsApproval -> say(R.string.cat_state_needs_approval)
        Here.NotAvailable -> say(R.string.cat_state_not_available)
        Here.NotKnown -> say(R.string.cat_state_unknown)
        Here.Offline -> say(R.string.cat_state_offline)
    }

    fun failureLines(failure: Failure, computer: String? = null): List<Sentence> = when (failure) {
        Failure.NoAnswer -> listOf(say(R.string.pkg_failure_no_answer, computerName(computer).calledComputer()))
        Failure.NotReadable -> listOf(say(R.string.pkg_not_readable))
        Failure.OldReview -> listOf(say(R.string.pkg_failure_old, computerName(computer).calledComputer()))
        is Failure.FileMismatch -> listOf(say(R.string.pkg_file_mismatch))
        is Failure.Refused -> listOf(refusal(failure.refusal, computer), say(R.string.pkg_nothing_installed))
    }

    fun failureTitle(failure: Failure, computer: String? = null): Sentence = failureLines(failure, computer).first()

    fun notSent(notSent: NotSent, computer: String? = null): Sentence = when (notSent) {
        NotSent.NotStored -> say(R.string.pkg_not_sent_stored)
        NotSent.NoWay -> say(R.string.pkg_not_sent_way, computerName(computer).calledComputer())
        NotSent.Expired -> say(R.string.pkg_not_sent_over)
    }

    fun noYes(page: InstallPage): Sentence? = noYes(page.noYes, page.review, page.computer.name)

    fun noYes(noYes: NoYes?, review: Review? = null, computer: String? = null): Sentence? = when (noYes) {
        null -> null
        NoYes.ReadingTicks -> null
        NoYes.NoComputerName -> say(R.string.pkg_no_computer)
        NoYes.NotWhatWasAsked -> say(R.string.pkg_not_what_asked)
        NoYes.ForAProposal -> say(R.string.pkg_for_proposal)
        is NoYes.UpdateTheApp -> say(R.string.pkg_no_yes_update_app)
        is NoYes.NotClear -> say(R.string.pkg_no_yes_not_clear)
        is NoYes.Hidden -> say(R.string.pkg_no_yes_hidden)
        is NoYes.Incomplete -> count(R.plurals.pkg_no_yes_incomplete, noYes.packages, computerName(computer).calledComputer())
        is NoYes.FlowUpdate -> flowUpdateWhy(noYes.why, computer)
        // The box that isn't ticked yet has its own words, so the button needs none.
        NoYes.AllowMoreAccess -> null
        NoYes.Expired -> say(R.string.pkg_no_yes_over)
        NoYes.TicksNotRead -> say(R.string.ticks_not_read)
        is NoYes.CannotSign -> cannotSign(noYes.pale, computer)
        NoYes.TooLarge -> say(R.string.pkg_ticks_too_large)
        is NoYes.Choose -> chooseNoYes(noYes, review)
    }

    fun flowUpdateWhy(why: FlowUpdateWhy, computer: String? = null): Sentence = when (why) {
        FlowUpdateWhy.ErasesValues -> say(R.string.pkg_flow_erases)
        FlowUpdateWhy.NotCompared -> say(R.string.pkg_flow_not_compared, computerName(computer).calledComputer())
    }

    private fun cannotSign(pale: Pale, computer: String?): Sentence {
        val comp = computerName(computer)
        return when (pale) {
            is Pale.CannotBeSigned -> say(R.string.choice_unreadable)
            Pale.ComputerTooOld -> say(R.string.no_too_old, comp.calledComputer())
            Pale.NotReadYet -> say(R.string.no_not_read_yet, comp.calledComputer())
            is Pale.NotHere -> OutsideApprovalWords.notHere(pale.why, comp, comp)
        }
    }

    /** @param list the heading of the list, where the sentence stands away from it. */
    private fun limitText(least: Long, most: Long, options: Long, list: Filling? = null): Sentence {
        fun limit(alone: Int, inList: Int, vararg numbers: Filling) = if (list == null) say(alone, *numbers) else say(inList, *numbers, list)
        return when {
            least == 0L && most == 0L -> limit(R.string.pick_none, R.string.pkg_pick_none_in)
            least == 0L -> limit(R.string.pick_up_to, R.string.pkg_pick_up_to_in, number(most))
            least == most -> limit(R.string.pick_exactly, R.string.pkg_pick_exactly_in, number(least))
            least == 1L && most == 2L -> limit(R.string.pick_one_or_two, R.string.pkg_pick_one_or_two_in)
            most >= options && options > 0 -> limit(R.string.pick_at_least, R.string.pkg_pick_at_least_in, number(least))
            else -> limit(R.string.pick_between, R.string.pkg_pick_between_in, number(least), number(most))
        }
    }

    private fun chooseNoYes(why: NoYes.Choose, review: Review?): Sentence {
        val list = review?.choices?.firstOrNull { it.key == why.list }
        return limitText(why.least, why.most, list?.options?.size?.toLong() ?: maxOf(why.most, 1L), list?.label?.let(::marked))
    }

    // ---- The line at the bottom of the sheet ----

    fun line(line: InstallLine, computer: String? = null): Sentence = when (line) {
        InstallLine.ReviewChanged -> say(R.string.pkg_review_changed)
        is InstallLine.NotSent -> notSent(line.notSent, computer)
        InstallLine.NoAnswer -> say(R.string.pkg_line_no_answer, computerName(computer).calledComputer())
        InstallLine.PermissionsChanged -> say(R.string.pkg_permissions_changed)
        InstallLine.NothingApproved -> say(R.string.line_nothing_approved)
        is InstallLine.NoCheck -> OutsideApprovalWords.noCheck(line.why)
        // A review is signed for the computer that has made it, so the vault in these sentences is always that computer's.
        is InstallLine.Signed -> computerName(computer).takeIf { !computer.isNullOrBlank() }.let { OutsideApprovalWords.line(line.line, it, it) }
    }

    fun changedBanner(page: InstallPage): Sentence? = if (page.changed != null) say(R.string.pkg_review_changed) else null

    fun permissionsCount(permissions: Permissions?): Sentence? = permissions?.let {
        count(R.plurals.pkg_permissions_count, it.ticked)
    }

    fun permissionsSize(permissions: Permissions?): Sentence? {
        val size = permissions?.size ?: return null
        return say(R.string.pkg_permissions_size, sized(size))
    }

    fun permissionsTooMany(permissions: Permissions?): Sentence? {
        permissions ?: return null
        return if (permissions.ticked > permissions.most) {
            say(R.string.pkg_permissions_too_many, number(permissions.ticked), number(permissions.most))
        } else null
    }

    /** "Only on studio" under a chosen Fonso whose permission counts on this computer only. Null for the others. */
    fun onlyHere(choosing: Choosing, choiceId: String, computer: String?): Sentence? =
        if (choiceId in choosing.onlyHere) say(R.string.perm_only_on, computerName(computer).calledComputer()) else null

    fun underWay(underWay: UnderWay): Sentence? =
        if (underWay.isInstalling) say(R.string.pkg_installing) else null

    // ---- Why a computer refused ----

    /** The reason in words. Above or below it stands "Nothing has been installed." when it came with a yes. */
    fun refusal(why: Refusal, computer: String? = null): Sentence = when (why) {
        Refusal.Changed, Refusal.Replaced -> say(R.string.pkg_refusal_changed)
        Refusal.Expired -> say(R.string.pkg_refusal_over)
        Refusal.NotThere -> say(R.string.pkg_refusal_not_there)
        is Refusal.Incomplete -> say(R.string.pkg_refusal_incomplete)
        Refusal.ForAProposal -> say(R.string.pkg_for_proposal)
        Refusal.Declined -> say(R.string.pkg_refusal_declined)
        is Refusal.NobodyToAsk -> say(R.string.pkg_refusal_nobody)
        Refusal.NotNeeded -> say(R.string.pkg_refusal_not_needed, computerName(computer).calledComputer())
        is Refusal.WrongChoice -> say(R.string.pkg_refusal_wrong_choice)
        Refusal.OtherPermissions -> say(R.string.pkg_refusal_permissions)
        Refusal.Applying -> say(R.string.pkg_refusal_applying)
        Refusal.KeyWasUsed -> say(R.string.pkg_refusal_key)
        is Refusal.TooLarge -> say(R.string.pkg_refusal_too_large)
        is Refusal.ModuleSilent -> why.module?.let { say(R.string.pkg_refusal_mod_silent, part(it)) } ?: say(R.string.pkg_refusal_mod_silent_unknown)
        is Refusal.ModuleRefused -> why.module?.let { say(R.string.pkg_refusal_mod_refused, part(it)) } ?: say(R.string.pkg_refusal_mod_refused_unknown)
        is Refusal.ModuleBroken -> why.module?.let { say(R.string.pkg_refusal_mod_broken, part(it)) } ?: say(R.string.pkg_refusal_mod_broken_unknown)
        is Refusal.HeldByAnother -> say(R.string.pkg_refusal_held)
        is Refusal.NeedsNewerApp -> say(R.string.pkg_refusal_needs_newer)
        Refusal.NotAllowed -> say(R.string.pkg_refusal_not_allowed, computerName(computer).calledComputer())
        is Refusal.Other -> say(R.string.pkg_refusal_other)
    }

    fun refusalPackages(packages: List<Pair<String, String>>): List<Line> =
        packages.map { (name, version) -> packageVersionLine(name, version) }

    // ---- Packages that couldn't be checked ----

    /** The heading above the unchecked packages, at most [limit] lines and then "and N more". */
    fun notCheckedLines(items: List<NotChecked>, computer: BridgeComputerName?, limit: Int = 5): List<Sentence> {
        if (items.isEmpty()) return emptyList()
        val take = limit.coerceAtLeast(0)
        val lines = items.take(take).map { notCheckedLine(it, computer) }
        val rest = (items.size.toLong() - take.toLong()).coerceAtLeast(0)
        val tail = if (rest > 0) listOf(say(R.string.pkg_and_more, number(rest))) else emptyList()
        return listOf(say(R.string.pkg_refusal_incomplete)) + lines + tail
    }

    fun notCheckedLine(item: NotChecked, computer: BridgeComputerName?): Sentence {
        val pkg = marked(item.`package`)
        val version = nameOf(item.version) ?: Filling.Name("…")
        val computerInside = computer.calledComputer()
        val mod = item.module
        return when (item.code) {
            "capability_missing" -> if (mod != null) {
                say(R.string.pkg_check_too_old, part(mod), computerInside, pkg, version)
            } else {
                say(R.string.pkg_check_cant_on, pkg, version, computerInside)
            }
            "consumer_unavailable" -> if (mod != null) {
                say(R.string.pkg_check_unavailable, part(mod), pkg, version)
            } else {
                say(R.string.pkg_check_cant_on, pkg, version, computerInside)
            }
            "module_off" -> if (mod != null) {
                say(R.string.pkg_check_off, part(mod), computerInside, pkg, version)
            } else {
                say(R.string.pkg_check_cant_on, pkg, version, computerInside)
            }
            "no_consumer" -> say(R.string.pkg_check_no_service, computerInside, pkg, version)
            "dependent_skipped" -> say(R.string.pkg_check_dep, pkg, version)
            "role_not_provided" -> say(R.string.pkg_check_role, computerInside, pkg, version)
            else -> say(R.string.pkg_check_other, pkg, version)
        }
    }

    // ---- Review: packages, sign-ins, choices, flaws ----

    /** "Will install", "There already", "Will update", and what a package that goes says. */
    fun status(status: Status, needsApprovalHere: Boolean = false): Sentence = when (status) {
        Status.Added -> say(R.string.pkg_status_will_install)
        Status.Present -> if (needsApprovalHere) say(R.string.cat_state_needs_approval) else say(R.string.pkg_status_present)
        is Status.Updated -> say(R.string.pkg_status_will_update)
        Status.Removed -> say(R.string.pkg_status_removed)
        is Status.Other -> say(R.string.cat_state_unknown)
    }

    /** "CortexKit · 1.0.0", or "CortexKit · 4.8.0 → 5.0.0" for an update. */
    fun publisherLine(from: From, version: String, fromVersion: String? = null): Sentence {
        val by: Filling = when (from) {
            is From.Publisher -> if (from.isCertified) {
                Filling.Words(say(R.string.part_of_core))
            } else {
                Filling.Name(scopeOrDots(from.scope))
            }
            is From.GitHub -> Filling.Words(say(R.string.pkg_from_github))
        }
        val v: Filling = if (fromVersion != null) {
            Filling.Words(
                say(
                    R.string.pkg_version_from_to,
                    nameOf(fromVersion) ?: Filling.Name("…"),
                    nameOf(version) ?: Filling.Name("…"),
                ),
            )
        } else {
            nameOf(version) ?: Filling.Name("…")
        }
        return say(R.string.parts, by, v)
    }

    fun fromIsOutside(from: From): Sentence? = when (from) {
        is From.Publisher -> if (from.isCertified) null else say(R.string.pkg_outside_publisher)
        is From.GitHub -> say(R.string.pkg_outside_publisher)
    }

    private fun scopeOrDots(scope: String): String = if (nameOf(scope) != null) scope else "…"

    fun packageNameLine(pkg: ReviewPackage): Line = own(pkg.name) ?: Line.Ours(say(R.string.cat_a_package))
    fun subjectTitleLine(subject: Subject): Line = own(subject.title) ?: own(subject.name) ?: Line.Ours(say(R.string.cat_a_package))
    fun subjectSummary(subject: Subject): List<Line> = prose(subject.summary)
    fun packageSummary(pkg: ReviewPackage): List<Line> = prose(pkg.summary)
    fun packageParents(pkg: ReviewPackage): List<Line> = pkg.parents.mapNotNull(::own)
    fun packageSkills(pkg: ReviewPackage): List<Line> = pkg.skills.mapNotNull(::own)

    fun versionLine(version: String): Sentence =
        say(R.string.cat_version_label, nameOf(version) ?: Filling.Name("…"))

    fun packageVersionLine(name: String, version: String): Line =
        Line.Ours(say(R.string.pkg_package_version, marked(name), nameOf(version) ?: Filling.Name("…")))

    fun sectionLabel(section: Section): Line = own(section.label) ?: Line.Ours(say(R.string.details))

    fun needLine(need: Need, serviceName: String? = null): Line = when {
        need.address != null -> own(need.address) ?: Line.Ours(say(R.string.pkg_signin_fallback))
        need.provider == "google-workspace" -> Line.Ours(say(R.string.pkg_provider_google))
        need.provider == "slack" -> Line.Ours(say(R.string.pkg_provider_slack))
        else -> own(serviceName) ?: own(need.provider) ?: Line.Ours(say(R.string.pkg_signin_fallback))
    }

    fun neededByLines(signIn: SignIn): List<Line> = signIn.neededBy.map(::neededByLine)

    fun neededByLine(needed: NeededBy): Line = packageVersionLine(needed.`package`, needed.version)

    fun choiceHeading(choices: Choices): Line = own(choices.label) ?: Line.Ours(say(R.string.pkg_choices_heading))
    fun choiceNote(choices: Choices): List<Line> = choices.note?.let(::prose).orEmpty()
    fun choicePackages(choices: Choices): List<Line> =
        choices.packages.map { (name, version) -> packageVersionLine(name, version) }
    fun choiceLimit(choices: Choices): Sentence = limitText(choices.least, choices.most, choices.options.size.toLong())
    fun choiceText(choice: Choice): Line = own(choice.label) ?: Line.Ours(say(R.string.pkg_choice_unnamed))
    fun choiceId(choice: Choice): Line? = if (choice.needsItsId) own(choice.id) else null

    fun choiceKind(kind: ChoiceKind): Sentence = when (kind) {
        is ChoiceKind.Ability -> say(R.string.name_alone, part(kind.module))
        ChoiceKind.Destination -> say(R.string.pkg_choice_dest)
        ChoiceKind.Fonsos -> say(R.string.pkg_choice_fonsos)
        is ChoiceKind.Other -> say(R.string.pkg_choices_heading)
    }

    fun aspect(aspect: Aspect): Sentence = when (aspect) {
        Aspect.Package -> say(R.string.pkg_aspect_package)
        Aspect.Version -> say(R.string.pkg_aspect_version)
        Aspect.Publisher -> say(R.string.pkg_aspect_publisher)
        Aspect.Access -> say(R.string.pkg_aspect_access)
        Aspect.Warnings -> say(R.string.pkg_aspect_warnings)
        Aspect.Files -> say(R.string.pkg_aspect_files)
        Aspect.Skills -> say(R.string.pkg_aspect_skills)
        Aspect.SignIns -> say(R.string.pkg_aspect_signins)
        Aspect.Choices -> say(R.string.pkg_choices_heading)
        Aspect.UsedBy -> say(R.string.cat_used_by_label)
        Aspect.Checks -> say(R.string.pkg_aspect_checks)
        Aspect.Words -> say(R.string.pkg_aspect_words)
    }

    fun differenceLines(differences: List<Difference>): List<Pair<Line, List<Sentence>>> =
        differences.map { diff ->
            (own(diff.`package`) ?: Line.Ours(say(R.string.cat_a_package))) to diff.aspects.map(::aspect)
        }

    fun wrong(wrong: Wrong): Sentence = when (wrong) {
        is Wrong.NotKnown -> say(R.string.pkg_wrong_newer)
        Wrong.NotReadable -> say(R.string.pkg_wrong_unreadable)
        Wrong.Contradicts -> say(R.string.pkg_wrong_contradicts)
        Wrong.Hidden -> say(R.string.pkg_wrong_hidden)
    }

    fun flaws(flaws: List<Flaw>): List<Sentence> = flaws.map { wrong(it.wrong) }.distinct()

    fun proposalNote(review: Review, fonsoName: (String) -> String? = { null }): Sentence? {
        val by = review.proposal?.askedBy ?: return null
        val name = fonsoName(by)
        return nameOf(name)?.let { say(R.string.pkg_requested_by, it) } ?: say(R.string.pkg_requested_by_unknown)
    }

    // ---- Words of authors and packages ----

    /** The author's words, each paragraph as its own plain text. Never Markdown and never a link. */
    fun prose(prose: Prose): List<Line> = prose.paragraphs.mapNotNull { line ->
        own(line.parts.joinToString("", transform = ::partText))
    }

    /** Lines that have to stay one for one, such as source code and a comparison of files. */
    fun verbatim(prose: Prose): List<Line> = prose.paragraphs.map { line ->
        Line.Own(line.parts.joinToString("", transform = ::partText))
    }

    private fun partText(part: ApprovalPart): String = when (part) {
        is ApprovalPart.Words -> part.text
        is ApprovalPart.Code -> part.text
        is ApprovalPart.Lookalike -> part.text
    }

    /** "Nothing" or the lines that a flow can read or change. */
    fun accessLines(values: List<String>): List<Line> {
        val lines = values.mapNotNull(::own)
        return if (lines.isEmpty()) listOf(Line.Ours(say(R.string.pkg_nothing_value))) else lines
    }

    fun canReadLabel(): Sentence = say(R.string.pkg_can_read)
    fun canChangeLabel(): Sentence = say(R.string.pkg_can_change)
    fun beforeLabel(): Sentence = say(R.string.pkg_before)
    fun afterLabel(): Sentence = say(R.string.pkg_after)
    fun detailsLabel(): Sentence = say(R.string.pkg_details)
    fun sourceLabel(): Sentence = say(R.string.pkg_source_title)
    fun compareLabel(): Sentence = say(R.string.pkg_compare_title)
    fun usedByLabel(): Sentence = say(R.string.cat_used_by_label)

    // ---- Texts of their own page: source and comparison ----

    fun textTitle(of: TextOf): Sentence = when (of) {
        is TextOf.Source -> say(R.string.pkg_source_title)
        is TextOf.Files -> say(R.string.pkg_compare_title)
    }

    fun textState(page: TextPage): Sentence? = textState(page.state, page.of)

    fun textState(state: TextState, of: TextOf): Sentence? = when (state) {
        is TextState.Loading -> say(if (of is TextOf.Source) R.string.pkg_loading_source else R.string.pkg_loading_compare)
        TextState.Ready -> null
        TextState.Failed -> say(if (of is TextOf.Source) R.string.pkg_fail_source else R.string.pkg_fail_compare)
    }

    /** How much of a text has arrived, in sizes of `Sizes.kt`. */
    fun textLoaded(state: TextState): Sentence? =
        (state as? TextState.Loading)?.let { if (it.of > 0) loaded(it.here, it.of) else null }

    fun textLanguage(content: TextContent): Line? =
        (content as? TextContent.Source)?.let { own(it.language) }

    fun textLines(content: TextContent): List<Line> = when (content) {
        is TextContent.Source -> verbatim(content.text)
        is TextContent.Files -> emptyList()
    }

    fun comparisonCut(comparison: Comparison): Sentence? =
        if (comparison.filesAreCut) say(R.string.pkg_compare_cut) else null

    fun filesComparable(files: Files): Sentence? =
        if (files.canBeCompared) null else say(R.string.pkg_cant_compare)

    fun filePath(file: FileChange): Line = own(file.path) ?: Line.Ours(say(R.string.pkg_a_file))

    fun fileSide(state: FileState?): List<Line> {
        state ?: return listOf(Line.Own("—"))
        return listOf(Line.Ours(say(R.string.name_alone, sized(state.bytes))), Line.Own(state.digest))
    }

    fun fileDiff(file: FileChange): List<Line> = file.lines?.let(::verbatim).orEmpty()

    fun fileNoDiff(file: FileChange): Sentence? =
        if (file.lines == null) say(R.string.pkg_no_diff_lines) else null

    fun usedByTotal(usedBy: UsedBy?): Sentence = when {
        usedBy == null -> say(R.string.pkg_usage_not_reported)
        usedBy.isCut -> say(R.string.pkg_used_of_total, number(usedBy.users.size.toLong()), number(usedBy.total))
        else -> count(R.plurals.pkg_used_total, usedBy.total)
    }

    /** The heading above them. It counts each Fonso once, and says "at least" when the computer hasn't named all of them. */
    fun usedByHeading(usedBy: UsedBy?): Sentence {
        usedBy ?: return say(R.string.cat_used_by_label)
        return CatalogWords.usedByFonsos(usedBy.users.distinctBy { it.fonso }.size.toLong(), isAll = !usedBy.isCut)
    }

    fun showAll(usedBy: UsedBy): Sentence = say(R.string.cat_show_all, number(usedBy.users.distinctBy { it.fonso }.size.toLong()))

    fun usedByCutNote(usedBy: UsedBy?, computer: String?): Sentence? =
        if (usedBy?.isCut == true) say(R.string.pkg_used_by_cut, computerName(computer).calledComputer()) else null

    fun userName(user: User, fonsoName: (String) -> String? = { null }): Line =
        own(fonsoName(user.fonso)) ?: Line.Ours(say(R.string.a_fonso_first))

    fun userPackage(user: User): Line = own(user.`package`) ?: Line.Ours(say(R.string.cat_a_package))

    fun detach(detach: String): Sentence = when (detach) {
        "auto" -> say(R.string.pkg_detach_auto)
        else -> say(R.string.pkg_detach_other)
    }

    // ---- Flows and plugins in a review ----

    fun flowWarnings(flow: Flow): List<Line> = flow.warnings.flatMap(::prose)
    fun pluginWarnings(plugin: Plugin): List<Line> = plugin.warnings.flatMap(::prose)

    fun flowUpdateChanges(update: FlowUpdate): List<Line> = update.changes?.let(::prose).orEmpty()

    fun changed(change: Changed): Sentence = when (change) {
        Changed.Added -> say(R.string.pkg_change_added)
        Changed.Removed -> say(R.string.pkg_change_removed)
        Changed.Changed -> say(R.string.pkg_change_changed)
        is Changed.Other -> say(R.string.pkg_change_other)
    }

    fun flowRowLabel(row: FlowRow): Line? = own(row.label)
    fun flowRowChange(row: FlowRow): Sentence = changed(row.change)
    fun flowRowBefore(row: FlowRow): Line = valueOrDash(row.before)
    fun flowRowAfter(row: FlowRow): Line = valueOrDash(row.after)

    /** What was there and what would be there, one below the other: "Before: Nothing", "Now: Posts to one room". */
    fun flowRowValues(row: FlowRow): List<Sentence> = listOfNotNull(
        say(R.string.pkg_before_value, nameOf(row.before) ?: words(R.string.pkg_nothing_value)),
        say(R.string.pkg_now_value, nameOf(row.after) ?: words(R.string.pkg_nothing_value)),
    )

    private fun valueOrDash(text: String?): Line = own(text) ?: Line.Own("—")

    /** What a flow's update means for what it may do. Null for the computer's missing comparison says so. */
    fun accessChange(access: AccessChange?): List<Sentence> {
        access ?: return listOf(say(R.string.pkg_access_unknown))
        val head = buildList {
            if (access.erasesValues) add(say(R.string.pkg_access_erases))
            if (access.more.isEmpty()) add(say(R.string.pkg_access_no_more)) else add(say(R.string.pkg_access_new))
        }
        return head + access.more.distinct().map(::moreLine)
    }

    /** "GitHub activity can do more after this update", above the box that allows it. */
    fun accessTitle(box: AccessBox): Sentence = say(R.string.pkg_access_title, titleOf(box))

    /** The words beside the box itself. */
    fun accessAllow(box: AccessBox): Sentence = say(R.string.pkg_access_allow, titleOf(box))

    /** Without a title it's the exact name of the package, marked as such. */
    private fun titleOf(box: AccessBox): Filling =
        nameOf(prose(box.title).filterIsInstance<Line.Own>().joinToString(" ") { it.text }) ?: words(R.string.quoted, marked(box.`package`))

    /** One new thing that a flow may do. [moreName] stands below it. */
    fun moreLine(more: More): Sentence = when (more) {
        is More.OperationAdded -> operation(more.operation, R.string.pkg_more_op_added_text, R.string.pkg_more_op_added)
        is More.OperationMutates -> operation(more.operation, R.string.pkg_more_op_mutate_text, R.string.pkg_more_op_mutate)
        is More.ModelSpend -> textOf(more.text)?.let { say(R.string.pkg_more_spend_text, it) } ?: say(R.string.pkg_more_spend_money)
        is More.OperationSpends -> operation(more.operation, R.string.pkg_more_spend_text, R.string.pkg_more_spend_with)
        is More.DelegateAdded -> operation(more.operation, R.string.pkg_more_delegate_text, R.string.pkg_more_delegate)
        More.AdditionalBoards -> say(R.string.pkg_more_target_board)
        More.ReadAdditionalBoards -> say(R.string.pkg_more_target_board_read)
        More.AdditionalStatus -> say(R.string.pkg_more_target_status)
        is More.MoreFonsosPerRun -> say(R.string.pkg_more_max_targets, number(more.most))
        More.DifferentFonso -> say(R.string.pkg_more_aud_agent)
        More.NewWorkspace -> say(R.string.pkg_more_aud_ws)
        More.AllWorkspaces -> say(R.string.pkg_more_aud_global)
        More.AdditionalSummaryRecipient -> say(R.string.pkg_more_sink_digest)
        More.AdditionalRoom -> say(R.string.pkg_more_sink_room)
        More.EndWaits -> say(R.string.pkg_more_sink_wait)
        More.WakeForSummary -> say(R.string.pkg_more_digest_wake)
        More.SummaryWithMessage -> say(R.string.pkg_more_digest_piggy)
        More.SilentSummary -> say(R.string.pkg_more_digest_silent)
        More.OwnerNotices -> say(R.string.pkg_more_notice_sink)
        More.AttentionNotices -> say(R.string.pkg_more_notice_louder)
        is More.BreakThrough -> when (val whom = more.recipient) {
            Recipient.Running -> say(R.string.pkg_more_break_self)
            Recipient.Audience -> say(R.string.pkg_more_break_audience)
            is Recipient.Named -> say(R.string.pkg_more_break_named, marked(whom.name))
        }
        is More.RoomMentions -> say(R.string.pkg_more_mentions, marked(more.room))
        More.ReadFacts -> say(R.string.pkg_more_facts)
        is More.FactsAbout -> when (val whom = more.recipient) {
            Recipient.Running -> say(R.string.pkg_more_facts_target_self)
            Recipient.Audience -> say(R.string.pkg_more_facts_target_audience)
            is Recipient.Named -> say(R.string.pkg_more_facts_target_named, marked(whom.name))
        }
        More.ReadFactsText -> say(R.string.pkg_more_facts_text)
        is More.Claim -> when (val whom = more.recipient) {
            Recipient.Running -> say(R.string.pkg_more_claims_self, marked(more.sourceKind))
            Recipient.Audience -> say(R.string.pkg_more_claims_audience, marked(more.sourceKind))
            is Recipient.Named -> say(R.string.pkg_more_claims_named, marked(more.sourceKind), marked(whom.name))
        }
        is More.FolderAdded -> say(R.string.pkg_more_root_added, marked(more.folder))
        is More.FolderWider -> say(R.string.pkg_more_root_wider, marked(more.folder))
        is More.FolderWrite -> say(R.string.pkg_more_root_write, marked(more.folder))
        is More.SiteAdded -> say(R.string.pkg_more_web_host, marked(more.host))
        is More.SiteMethod -> say(R.string.pkg_more_web_method, marked(more.method), marked(more.host))
        More.KeyAdded -> say(R.string.pkg_more_secret_added)
        More.KeyWider -> say(R.string.pkg_more_secret_changed)
        is More.PrivateProvider -> say(R.string.pkg_more_private_provider, marked(more.provider))
        More.SpendingLimitRemoved -> say(R.string.pkg_more_cap_removed)
        More.MoreSpendingPerRun -> say(R.string.pkg_more_cap_run)
        More.MoreSpending -> say(R.string.pkg_more_cap_usd)
        More.ShorterSpendingWindow -> say(R.string.pkg_more_cap_window)
        is More.EventTrigger -> say(R.string.pkg_more_event, marked(more.source))
        More.TemplateSettingsChanged -> say(R.string.pkg_more_template_params)
        More.TemplateChanged -> say(R.string.pkg_more_template_body)
    }

    /**
     * The exact name of an operation, small below [moreLine]. **It's never left out:** the readable words are the publisher's own, and they could
     * say too little.
     */
    fun moreName(more: More): String? = when (more) {
        is More.OperationAdded -> nameOf(more.operation)
        is More.OperationMutates -> nameOf(more.operation)
        is More.OperationSpends -> nameOf(more.operation)
        is More.DelegateAdded -> nameOf(more.operation)
        else -> null
    }

    private fun nameOf(operation: AccessOperation) = "${operation.service}.${operation.name}"

    /** The publisher's words begin with the name of the service: "Example Forge: Read issues and comments". */
    private fun operation(operation: AccessOperation, withText: Int, withName: Int): Sentence =
        textOf(operation.text)?.let { say(withText, it) } ?: say(withName, marked(nameOf(operation)))

    private fun textOf(text: Prose?): Filling? = text?.let { nameOf(prose(it).filterIsInstance<Line.Own>().joinToString(" ") { line -> line.text }) }

    // ---- Plugins in a review ----

    fun pluginServiceLines(service: Service?): List<Line> = service?.let {
        listOfNotNull(own(it.name), own(it.address))
    } ?: listOf(Line.Ours(say(R.string.pkg_no_connection)))

    fun pluginTools(tools: Tools): Sentence = when (tools) {
        is Tools.Reviewed -> count(R.plurals.pkg_tools_reads, tools.reads)
            .then(count(R.plurals.pkg_tools_writes, tools.writes))
        Tools.FromTheServer -> say(R.string.pkg_tools_from_server)
        is Tools.Other -> say(R.string.pkg_tools_other)
    }

    fun pluginToolFacts(tools: Tools): List<Pair<Sentence, Sentence>> = when (tools) {
        is Tools.Reviewed -> listOf(
            say(R.string.pkg_reads_fact) to say(R.string.name_alone, number(tools.reads)),
            say(R.string.pkg_writes_fact) to say(R.string.name_alone, number(tools.writes)),
        )
        Tools.FromTheServer, is Tools.Other -> emptyList()
    }

    /** The heading above what a plugin asks for at the person's account. */
    fun scopesLabel(isUpdate: Boolean): Sentence = say(if (isUpdate) R.string.pkg_scopes_changed else R.string.pkg_scopes_asked)

    fun scopeText(scope: Scope): Line = own(scope.label) ?: own(scope.scope) ?: Line.Ours(say(R.string.pkg_a_permission))
    fun scopeCode(scope: Scope): Line = own(scope.scope) ?: Line.Ours(say(R.string.pkg_a_permission))

    fun scopeMark(row: ScopeRow): Sentence? = mark(row.mark)

    fun mark(mark: Mark?): Sentence? = when (mark) {
        null -> null
        Mark.New -> say(R.string.pkg_mark_new)
        Mark.Removed -> say(R.string.pkg_mark_removed)
        Mark.Kept -> say(R.string.pkg_mark_kept)
    }

    fun keepsAccess(update: PluginUpdate, hasService: Boolean): Sentence = when {
        update.keepsAccess -> say(R.string.pkg_keeps_access)
        !hasService -> say(R.string.pkg_loses_plugin)
        else -> say(R.string.pkg_needs_permission_again)
    }

    fun pluginUpdateNote(plugin: Plugin): Sentence? = plugin.update?.let {
        keepsAccess(it, plugin.service != null)
    }

    fun pluginRowMark(row: PluginRow): Sentence = when (row) {
        is PluginRow.ServiceAdded -> changed(Changed.Added)
        is PluginRow.ServiceRemoved -> changed(Changed.Removed)
        is PluginRow.Address -> changed(Changed.Changed)
        is PluginRow.Tools -> changed(Changed.Changed)
        is PluginRow.SignIn ->
            if (row.before != null && row.before == row.after) say(R.string.pkg_signin_method_changed)
            else changed(Changed.Changed)
        is PluginRow.Action -> changed(row.change)
    }

    fun pluginRowTitle(row: PluginRow): Line = when (row) {
        is PluginRow.ServiceAdded -> own(row.service.name) ?: Line.Ours(say(R.string.pkg_service_label))
        is PluginRow.ServiceRemoved -> own(row.service.name) ?: Line.Ours(say(R.string.pkg_service_label))
        is PluginRow.Address -> say(R.string.pkg_url_label).let { Line.Ours(it) }
        is PluginRow.Tools -> Line.Ours(say(R.string.pkg_tools_label))
        is PluginRow.SignIn -> Line.Ours(say(R.string.pkg_signin_label))
        is PluginRow.Action -> own(row.after?.title ?: row.before?.title) ?: own(row.name)
            ?: Line.Ours(say(R.string.pkg_action_unnamed))
    }

    fun pluginRowBefore(row: PluginRow): List<Line> = when (row) {
        is PluginRow.ServiceAdded -> emptyList()
        is PluginRow.ServiceRemoved -> pluginServiceLines(row.service)
        is PluginRow.Address -> listOf(valueOrDash(row.before))
        is PluginRow.Tools -> listOf(toolsSource(row.before))
        is PluginRow.SignIn -> row.before?.let { listOf(needLine(it)) }.orEmpty()
        is PluginRow.Action -> row.before?.let { a -> actionLines(a).map { Line.Ours(it) } }.orEmpty()
    }

    fun pluginRowAfter(row: PluginRow): List<Line> = when (row) {
        is PluginRow.ServiceAdded -> pluginServiceLines(row.service)
        is PluginRow.ServiceRemoved -> emptyList()
        is PluginRow.Address -> listOf(valueOrDash(row.after))
        is PluginRow.Tools -> listOf(toolsSource(row.after))
        is PluginRow.SignIn -> row.after?.let { listOf(needLine(it)) }.orEmpty()
        is PluginRow.Action -> row.after?.let { a -> actionLines(a).map { Line.Ours(it) } }.orEmpty()
    }

    fun toolsSource(word: String): Line = when (word) {
        "from_server" -> Line.Ours(say(R.string.pkg_tools_from_server))
        "reviewed" -> Line.Ours(say(R.string.pkg_tools_reviewed_label))
        else -> own(word) ?: Line.Own("—")
    }

    fun risk(risk: Risk): Sentence = when (risk) {
        Risk.Read -> say(R.string.pkg_risk_read)
        Risk.Write -> say(R.string.pkg_risk_write)
        Risk.Destructive -> say(R.string.pkg_risk_destructive)
        is Risk.Other -> say(R.string.pkg_risk_other)
    }

    fun targetLine(targets: List<String>): Sentence? {
        val words = targets.map { word ->
            when (word) {
                "email" -> words(R.string.pkg_target_email)
                "web.host" -> words(R.string.pkg_target_web)
                else -> words(R.string.pkg_target_other)
            }
        }.distinct()
        val joined = listed(words) ?: return null
        return say(if (words.size == 1) R.string.pkg_target_one else R.string.pkg_target_many, joined)
    }

    fun actionLines(action: PluginAction): List<Sentence> {
        var summary = risk(action.risk)
        if (!action.sendsEmail) {
            summary = summary.then(say(if (action.asksFirst) R.string.pkg_asks_first else R.string.pkg_does_not_ask))
        }
        if (action.isUnavailable || action.returnsCredentials) {
            summary = summary.then(say(R.string.pkg_blocked))
        }
        return buildList {
            add(summary)
            targetLine(action.targets)?.let { add(it) }
            if (action.sendsEmail) add(say(R.string.pkg_sends_email))
            if (action.isUnavailable) add(say(R.string.pkg_action_unavailable))
            if (action.returnsCredentials) add(say(R.string.pkg_returns_keys))
            if (action.hasLimitedInputs) add(say(R.string.pkg_limited_inputs))
        }
    }

    fun alsoChanged(also: List<String>): List<Sentence> = also.distinct().map { reason ->
        when (reason) {
            "inputs" -> say(R.string.pkg_also_inputs)
            "destinations" -> say(R.string.pkg_also_destinations)
            "wording" -> say(R.string.pkg_also_wording)
            "preview" -> say(R.string.pkg_also_preview)
            "risk_source" -> say(R.string.pkg_also_risk_source)
            else -> say(R.string.pkg_also_other)
        }
    }

    fun sectionProseLines(section: Section): List<Line> = when (val content = section.content) {
        is Content.Text -> prose(content.text)
        is Content.Flows, is Content.Plugins -> emptyList()
    }

    fun sourceInfo(source: Source): Line? = own(source.language)

    // ---- Static buttons and labels (also in resources for screens that draw them directly) ----

    fun progressTitle(): Sentence = say(R.string.pkg_sheet_installation)
    fun tryAgain(): Sentence = say(R.string.pkg_try_again)
    fun checkAgain(): Sentence = say(R.string.pkg_check_again)
    fun checkStatus(): Sentence = say(R.string.pkg_check_status)
    fun close(): Sentence = say(R.string.pkg_close)
    fun cancel(): Sentence = say(R.string.pkg_cancel)
    fun doneLabel(): Sentence = say(R.string.pkg_done)
    fun partOfRequestLabel(): Sentence = say(R.string.pkg_part_of_request)
    fun includedWithParentLabel(): Sentence = say(R.string.pkg_included_with_parent)
    fun connectHeading(): Sentence = say(R.string.pkg_connect_heading)
    fun approveBeforeNote(inlineSignInsEmpty: Boolean): Sentence =
        say(if (inlineSignInsEmpty) R.string.pkg_approve_before else R.string.pkg_approve_before_some)

    /**
     * What a computer is called for all functions here that take it as a text. Two that share a name have a mark behind it, because "Allow on
     * studio" could mean either of them.
     */
    fun computerText(computer: BridgeComputerName?): String? = computer?.let { listOfNotNull(it.name, it.mark).joinToString(" · ") }

    private fun computerName(name: String?): BridgeComputerName =
        BridgeComputerName(name.orEmpty(), null)
}

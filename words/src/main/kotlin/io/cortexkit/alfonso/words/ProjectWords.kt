package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.LastKind
import io.cortexkit.alfonso.bridge.features.ProjectPage
import io.cortexkit.alfonso.bridge.project.DefaultPack
import io.cortexkit.alfonso.bridge.project.Ending
import io.cortexkit.alfonso.bridge.project.FactOfDefaultPack
import io.cortexkit.alfonso.bridge.project.FactOfFolders
import io.cortexkit.alfonso.bridge.project.FactOfListOfMember
import io.cortexkit.alfonso.bridge.project.FactOfMaybeKind
import io.cortexkit.alfonso.bridge.project.FactOfPackNow
import io.cortexkit.alfonso.bridge.project.Kind
import io.cortexkit.alfonso.bridge.project.Mark
import io.cortexkit.alfonso.bridge.project.Meaning
import io.cortexkit.alfonso.bridge.project.Member
import io.cortexkit.alfonso.bridge.project.Origin
import io.cortexkit.alfonso.bridge.project.Outside
import io.cortexkit.alfonso.bridge.project.Pack
import io.cortexkit.alfonso.bridge.project.PackNow
import io.cortexkit.alfonso.bridge.project.PackStatus
import io.cortexkit.alfonso.bridge.project.Question
import io.cortexkit.alfonso.bridge.project.Refusal
import io.cortexkit.alfonso.bridge.project.Step
import io.cortexkit.alfonso.bridge.project.Subject
import io.cortexkit.alfonso.bridge.project.Choice

/**
 * The words for a project's page. The folders, the names of kinds and memory packs and what they say about themselves stand on the
 * page as they are.
 */
class ProjectWords(private val page: ProjectPage) {
    private val computer = ComputerName(page.page.computer, page.mark)

    /** The name of the project, at the top. */
    fun title(): Line = own(page.page.name) ?: Line.Ours(say(R.string.scope_project))

    /** That the computer doesn't have it anymore. Then nothing else counts. */
    fun gone(): Sentence? = if (page.page.isGone) say(R.string.project_gone, computer.calledComputer()) else null

    /** What has to be said about the folders. Null when they simply stand there. */
    fun folders(): Sentence? = when (val fact = page.page.folders) {
        FactOfFolders.Reading -> say(R.string.project_reading_folders)
        is FactOfFolders.Is -> when {
            fact.value.paths.isNotEmpty() -> null
            fact.value.neverHasAny -> say(R.string.project_no_folders)
            else -> say(R.string.project_no_folders_here, computer.calledComputer())
        }
        is FactOfFolders.CantRead -> say(if (fact.last?.paths.isNullOrEmpty()) R.string.project_folders_not_read else R.string.project_folders_old)
    }

    /** What has to be said about the Fonsos that work there. Null when they simply stand there. */
    fun fonsos(): Sentence? = when (val fact = page.page.members) {
        FactOfListOfMember.Reading -> say(R.string.makeup_reading)
        is FactOfListOfMember.Is -> if (fact.value.isEmpty()) say(R.string.project_no_fonsos) else null
        is FactOfListOfMember.CantRead -> say(if (fact.last.isNullOrEmpty()) R.string.project_fonsos_not_read else R.string.project_fonsos_old)
    }

    fun role(member: Member): Sentence? = if (member.leads) say(R.string.project_head) else null

    // ---- Its kind and its memory pack ----

    /** The kind, as the value of its row. */
    fun kind(): Line = when (val fact = page.page.kind) {
        FactOfMaybeKind.Reading -> Line.Ours(say(R.string.makeup_reading))
        is FactOfMaybeKind.Is -> kind(fact.value)
        is FactOfMaybeKind.CantRead -> when (val last = fact.last) {
            null -> Line.Ours(say(R.string.project_kind_not_read))
            LastKind.NoKind -> kind(null)
            is LastKind.Is -> kind(last.kind)
        }
    }

    /** A kind without a title has only its id, and that is what tells it from the others. */
    private fun kind(kind: Kind?): Line = kind?.let { own(it.title) ?: own(it.id) } ?: Line.Ours(say(R.string.project_not_set))

    /** That what stands there may have changed. */
    fun isKindOld(): Sentence? = (page.page.kind as? FactOfMaybeKind.CantRead)?.last?.let { say(R.string.project_maybe_old) }

    /** The name of the memory pack, or what stands in its place. */
    fun pack(): Line = when (val fact = page.page.pack) {
        FactOfPackNow.Reading -> Line.Ours(say(R.string.makeup_reading))
        is FactOfPackNow.Is -> pack(fact.value)
        is FactOfPackNow.CantRead -> fact.last?.let(::pack) ?: Line.Ours(say(R.string.project_pack_not_read))
    }

    private fun pack(now: PackNow): Line = when (now) {
        is PackNow.Chosen -> name(now.pack)
        is PackNow.Default -> when (val fact = now.fact) {
            FactOfDefaultPack.Reading -> Line.Ours(say(R.string.makeup_reading))
            is FactOfDefaultPack.Is -> default(fact.value)
            is FactOfDefaultPack.CantRead -> fact.last?.let(::default) ?: Line.Ours(say(R.string.project_pack_not_read))
        }
    }

    private fun default(default: DefaultPack): Line = when (default) {
        is DefaultPack.Pack -> name(default.pack)
        DefaultPack.Nothing -> Line.Ours(say(R.string.project_not_set))
    }

    /** Everything below that, one line for each thing: the version, why it's this one, and what is wrong with it. */
    fun packNotes(): List<Sentence> {
        val fact = page.page.pack
        val now = when (fact) {
            FactOfPackNow.Reading -> null
            is FactOfPackNow.Is -> fact.value
            is FactOfPackNow.CantRead -> fact.last
        } ?: return emptyList()
        var isOld = fact is FactOfPackNow.CantRead
        val notes = when (now) {
            is PackNow.Chosen -> listOfNotNull(version(now.pack), status(now.status))
            is PackNow.Default -> {
                val default = when (val its = now.fact) {
                    FactOfDefaultPack.Reading -> null
                    is FactOfDefaultPack.Is -> its.value
                    is FactOfDefaultPack.CantRead -> its.last.also { if (it != null) isOld = true }
                }
                when (default) {
                    null -> emptyList()
                    is DefaultPack.Pack -> listOf(version(default.pack), from(default.from))
                    DefaultPack.Nothing -> listOf(say(R.string.project_no_default))
                }
            }
        }
        return if (isOld) notes + say(R.string.project_maybe_old) else notes
    }

    /** What a memory pack is called. Without a title, that is the name of its package. */
    fun name(pack: Pack): Line = own(pack.title) ?: own(pack.id.name) ?: Line.Ours(say(R.string.project_pack))

    /** "CortexKit · Version 2.1.0". Who has published it stands beside every title, because anybody can call a package anything. */
    fun version(pack: Pack): Sentence {
        val version = say(R.string.makeup_pack_version, nameOf(pack.id.version) ?: Filling.Name("…"))
        val by = nameOf(pack.publisher)?.let { say(R.string.name_alone, it) }
            ?: if (pack.mark == Mark.Certified) say(R.string.part_of_core) else return version
        return by.then(version)
    }

    /** What the mark beside a publisher means, for somebody who listens. Null when there's no mark. */
    fun mark(mark: Mark): Sentence? = when (mark) {
        Mark.Certified -> say(R.string.project_certified)
        Mark.NotCertified, Mark.NotKnown -> null
    }

    private fun status(status: PackStatus): Sentence? = when (status) {
        PackStatus.Ready -> null
        PackStatus.Blocked -> say(R.string.project_pack_blocked)
        PackStatus.NotHere -> say(R.string.project_pack_missing, computer.calledComputer())
        PackStatus.NotKnown -> say(R.string.makeup_state_unknown)
    }

    private fun from(origin: Origin): Sentence = when (origin) {
        Origin.Chosen -> say(R.string.project_default_chosen)
        Origin.KindDefault -> say(R.string.project_default_kind)
        Origin.BuiltIn -> say(R.string.project_default_built_in)
    }

    /** That the phone can't change any of it. */
    fun onlyThere(): Sentence? = if (page.page.onlyAtTheComputer) say(R.string.project_only_there) else null

    // ---- Choosing another one ----

    /** What a line of the two lists is called. */
    fun choice(subject: Subject): Line = when (subject) {
        is Subject.Kind -> kind(subject.kind)
        is Subject.Pack -> name(subject.pack)
        Subject.DefaultPack -> Line.Ours(say(R.string.project_use_default))
    }

    /** What stands below it, one line for each thing. */
    fun choiceNotes(choice: Choice): List<Sentence> = when (val subject = choice.subject) {
        is Subject.Kind -> emptyList()
        is Subject.Pack -> listOf(version(subject.pack))
        Subject.DefaultPack -> listOf(say(if (choice.isCurrent) R.string.project_follows else R.string.project_follow))
    } + if (choice.isCurrent) listOf(say(R.string.project_in_use)) else emptyList()

    /** "Back to “Software engineering”…". Null when nothing was changed from this page. */
    fun back(): Sentence? = when (val subject = page.page.back) {
        null -> null
        is Subject.Kind -> subject.kind?.let { say(R.string.project_back, marked(it.title ?: it.id)) } ?: say(R.string.project_back_none)
        is Subject.Pack -> say(R.string.project_back, marked(subject.pack.title ?: subject.pack.id.name))
        Subject.DefaultPack -> say(R.string.project_back_default)
    }

    /** What a change is, as the title above everything that has to be said of it. */
    fun title(subject: Subject): Sentence = when (subject) {
        is Subject.Kind -> subject.kind?.let { say(R.string.project_ask_kind, marked(it.title ?: it.id)) } ?: say(R.string.project_ask_clear)
        is Subject.Pack -> say(R.string.project_ask_pack)
        Subject.DefaultPack -> say(R.string.project_ask_default)
    }

    /** What it means for the memories that are there, one sentence for each thing. The pack itself stands between them. */
    fun meaning(question: Question): List<Sentence> = when (val meaning = question.meaning) {
        is Meaning.PackStays -> listOfNotNull(say(R.string.project_pack_stays), status(meaning.status))
        is Meaning.Uses -> listOfNotNull(
            when (question.subject) {
                is Subject.Kind -> say(if (meaning.from == Origin.KindDefault) R.string.project_new_default else R.string.project_new_pack)
                is Subject.Pack -> null
                Subject.DefaultPack -> from(meaning.from)
            },
            when (val outside = meaning.outside) {
                Outside.None -> if (question.subject is Subject.Kind) null else say(R.string.project_none_outside)
                is Outside.Memories -> count(R.plurals.project_outside, outside.number)
                Outside.CantRead -> say(R.string.project_outside_unknown)
            },
        )
        is Meaning.StopsSaving -> listOfNotNull(
            say(R.string.project_stops), if (meaning.memories > 0) count(R.plurals.project_stops_skips, meaning.memories) else null,
        )
        Meaning.NotKnown -> listOf(say(R.string.project_not_checked_kind))
    }

    /** "Use it with your fingerprint". */
    fun yes(subject: Subject, means: Means): Sentence {
        val action = when (subject) {
            is Subject.Kind -> if (subject.kind == null) R.string.project_yes_clear else R.string.project_yes_kind
            is Subject.Pack, Subject.DefaultPack -> R.string.project_yes_use
        }
        val with = when (means) {
            Means.Fingerprint -> R.string.with_fingerprint
            Means.Face -> R.string.with_face
            Means.ScreenLock -> R.string.with_screen_lock
        }
        return say(with, words(action))
    }

    /** How far a change is, or how it has ended. Null while the person is asked, because then [meaning] stands there. */
    fun step(step: Step): Sentence? = when (step) {
        is Step.Checking -> say(R.string.project_checking)
        is Step.Ask -> null
        is Step.CantCheck -> say(R.string.project_cant_check)
        Step.NoReplacement -> say(R.string.project_no_replacement)
        is Step.Sending -> say(R.string.pairing_waiting, computer.calledComputer())
        is Step.NotKnown -> say(if (step.isLooking) R.string.project_looking else R.string.project_reply_lost)
        is Step.Ended -> ending(step.ending)
    }

    private fun ending(ending: Ending): Sentence = when (ending) {
        Ending.Saved -> say(R.string.makeup_saved)
        Ending.Declined -> say(R.string.project_declined)
        Ending.Changed -> say(R.string.project_changed)
        is Ending.Refused -> refused(ending.why)
        Ending.NotSent -> say(R.string.project_not_sent)
    }

    private fun refused(why: Refusal): Sentence = when (why) {
        Refusal.ProjectGone -> say(R.string.project_gone, computer.calledComputer())
        Refusal.NotInstalled -> say(R.string.project_no_pack, computer.calledComputer())
        Refusal.VersionBlocked -> say(R.string.project_pack_blocked)
        Refusal.NotForProjects -> say(R.string.project_not_for_projects)
        Refusal.PublisherNotTrusted -> say(R.string.project_not_trusted, computer.calledComputer())
        Refusal.CantVerify -> say(R.string.project_cant_verify, computer.calledComputer())
        Refusal.VerifyingAnother -> say(R.string.project_verifying_another, computer.calledComputer())
        Refusal.NotAllowed -> say(R.string.project_not_allowed, computer.calledComputer())
        Refusal.Other -> say(R.string.project_refused)
    }

    /** On the page itself while the sheet of a change is closed. Behind it stands "Show". Null when nothing is open. */
    fun status(): Sentence? = when (val step = page.page.step) {
        null, is Step.Checking, is Step.Ask -> null
        is Step.Sending -> say(R.string.project_status_checking)
        is Step.CantCheck, Step.NoReplacement, is Step.NotKnown -> say(R.string.project_status_ended)
        is Step.Ended -> if (step.ending == Ending.Saved) null else say(R.string.project_status_ended)
    }
}

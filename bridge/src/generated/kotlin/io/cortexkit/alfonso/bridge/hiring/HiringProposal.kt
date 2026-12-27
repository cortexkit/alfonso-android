// Made by rust/phone-mirror from rust/phone-hiring/src/proposal.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.hiring

import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.Asker
import io.cortexkit.alfonso.bridge.FonsoId

/** A persona that a Fonso has written. */
data class Written(
    /** Its title. */
    val title: String,
    /** What it's for. */
    val summary: Words?,
    /** The persona that it's built on. */
    val basedOn: String?,
    /** What it brings along beside its text: each of them is on the page. */
    val parts: List<Part>,
    /** Its text: the places of these files among the attachments of the question. Each opens on its own page. */
    val files: List<Long>,
)

/** Something that a written persona brings along. */
data class Part(
    /** What it is. */
    val kind: PartKind,
    /** Its title, or its id if the computer has given none. */
    val title: String,
)

/** What a persona is made of. */
enum class PartKind {
    /** Something that it can do. */
    Capability,

    /** Something that runs for it. */
    Flow,

    /** Something that it has read how to do. */
    Skill,

    /** Something that can be chosen about it. */
    Option,
}

/** One change from the persona's defaults: "Code reading: off". */
data class Change(
    /** What it's about. */
    val kind: PartKind,
    /** Its title as the computer names it, or its id if the computer has given none. */
    val title: String,
    /** Whether it's on. */
    val on: Boolean,
    /** How the thing is given, when the computer names a way. */
    val delivery: Delivery?,
)

/** How something from the persona is made available to the Fonso. */
enum class Delivery {
    /** It is there to use directly. */
    Direct,

    /** A shortcut to it is pinned. */
    Pinned,

    /** The Fonso finds it with search when needed. */
    Search,
}

/** The page of a proposal. */
data class ProposalPage(
    /** What is proposed. */
    val proposed: Proposed,
    /** Why, in the words of the Fonso that proposes it. */
    val reason: io.cortexkit.alfonso.bridge.words.Written?,
    /** How it has ended. `null` while it waits for the person. */
    val ended: Ended?,
    /** The computer takes a "Decline". */
    val canDecline: Boolean,
)

/** What is proposed. */
sealed interface Proposed {
    /** To hire a Fonso. */
    data class Hire(val toHire: ToHire) : Proposed

    /** To retire one. */
    data class Retire(val toRetire: ToRetire) : Proposed
}

/** The facts about a Fonso that would be hired. */
data class ToHire(
    /** Its name. */
    val name: String,
    /** "Known as @issue-triage": only when it's another word than the name. */
    val knownAs: String?,
    /** The project or the workspace. */
    val place: Named?,
    /** The place is a workspace. */
    val isWorkspace: Boolean,
    /** Whom it reports to. */
    val reportsTo: Named?,
    /** The folder that its chat starts in, exactly as the computer writes it. */
    val startsIn: String?,
    /** What it's in charge of. */
    val purpose: Words?,
    /** Its persona. */
    val persona: PersonaShown?,
    /**
     * The changes from the persona's defaults that can be shown. Without any, and with none hidden, it has "The
     * persona's defaults".
     */
    val changes: List<Change>,
    /** "2 more changes this phone can't show yet." */
    val hidden: Long,
    /** Its runner. */
    val runner: Named?,
    /** Its model. */
    val model: Named?,
    /** Whether "Hire" and "Change first…" are there, or why not. */
    val canHire: Allowed<CannotHire>,
)

/** The persona of a proposal. */
sealed interface PersonaShown {
    /** One that the computer has, or that comes from the catalog. */
    data class Known(
        /** Its id, with its title if the app knows it. */
        val persona: Named,
        /** The version that is meant, if the proposal names one. */
        val version: String?,
    ) : PersonaShown

    /** "New persona, written by Juniper. Saved in the Harbour workspace if you hire." */
    data class Written(val written: io.cortexkit.alfonso.bridge.hiring.Written) : PersonaShown
}

/** Why there's no "Hire". */
enum class CannotHire {
    /**
     * "This persona asks you to choose options when it's installed. Install it from the Catalog first, then hire it."
     */
    HasChoices,

    /**
     * "Checking…" Names on the page are still being read. Afterwards there is a "Hire", or another reason stands here.
     */
    StillReading,

    /** "You can't approve a hire until you can review every change." */
    NotAllShown,

    /** The computer doesn't take a yes. */
    NotOffered,
}

/** The facts about a Fonso that would be retired. */
data class ToRetire(
    /** Its name as the app knows it. The one in the proposal's own text only as long as the app has none. */
    val name: String,
    /** The Fonso as the app knows it. */
    val fonso: Asker?,
    /** What it does and where, as far as the app knows it. */
    val atWork: AtWork,
    /** Whether it can be retired from here. Never before the app knows its name. */
    val canRetire: Boolean,
    /** "Checking…" Something about it is still being read, and until then it can't be retired. */
    val isReading: Boolean,
)

/** How a proposal has ended. */
sealed interface Ended {
    /** The person has said yes, and the computer is at it. */
    data object UnderWay : Ended

    /** "Harbour-signs is hired." */
    data class Hired(
        /** The new Fonso. */
        val fonso: FonsoId?,
    ) : Ended

    /** "Declined." */
    data class Declined(
        /** What the person has said about it. */
        val reply: Words?,
    ) : Ended

    /** "The hire stopped: …" */
    data class Stopped(
        /** The computer's code for the reason. */
        val code: String,
        /** The Fonso that is there all the same, and how much of it. Only when the computer has named it. */
        val there: Pair<FonsoId, Exists>?,
    ) : Ended

    /** "Harbour-signs is retired." */
    data object Retired : Ended

    /** "Harbour-signs had been merged into another Fonso, so there was nothing to retire." */
    data object WasMerged : Ended

    /** "Harbour-signs still has heads reporting to it: Juniper, Wren. Move or retire them first." */
    data class HasReports(
        /** Their names, as far as the computer has said them. */
        val names: List<String>,
    ) : Ended

    /** "Harbour-signs wasn't retired." */
    data object NotRetired : Ended

    /** "This ask is no longer open." */
    data object Closed : Ended
}

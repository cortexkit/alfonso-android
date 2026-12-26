// Made by rust/phone-mirror from rust/phone-profile/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.profile

import io.cortexkit.alfonso.bridge.ComputerKey

/** The page "Personalization". */
data class Page(
    /**
     * The lines. `null` until a computer has said them, now or before the last end of the app: an empty profile looks
     * different.
     */
    val lines: Lines?,
    /** Why nothing can be changed now, if so. For what the person knows, each place says it by itself. */
    val locked: Locked?,
    /** The save that is under way. Its line is marked. */
    val saving: SaveId?,
    /** How the last save has ended. It stays until the next one, so that its sheet can see it. */
    val saved: Saved?,
    /**
     * These computers are there and were asked, and none has said the profile. So the lines can be old, or missing.
     * Empty as soon as any computer says it: there's one profile for all of them.
     */
    val notRead: List<ComputerKey>,
)

/** The lines of the profile. */
data class Lines(
    /** The full name. */
    val name: LineOfText,
    /** What Fonsos call the person. */
    val called: LineOfText,
    /** The pronouns. */
    val pronouns: LineOfText,
    /** How technical the person is. */
    val technical: LineOfTechnical,
    /** How long replies are. */
    val replyLength: LineOfReplyLength,
    /** The zone's name, such as `Europe/Berlin`. */
    val timeZone: LineOfText,
    /** In how many workspaces and projects the person has written something. */
    val knownIn: Long,
)

/** One line of the profile. */
data class LineOfText(
    /** What stands there. */
    val value: ValueOfText,
    /** The person has just saved this, and no computer has said it yet. "Saving…" */
    val isSaving: Boolean,
)

/** One line of the profile. */
data class LineOfTechnical(
    /** What stands there. */
    val value: ValueOfTechnical,
    /** The person has just saved this, and no computer has said it yet. "Saving…" */
    val isSaving: Boolean,
)

/** One line of the profile. */
data class LineOfReplyLength(
    /** What stands there. */
    val value: ValueOfReplyLength,
    /** The person has just saved this, and no computer has said it yet. "Saving…" */
    val isSaving: Boolean,
)

/** What stands on a line. */
sealed interface ValueOfText {
    /** "Not set" */
    data object NotSet : ValueOfText

    /** This. */
    data class Is(
        /** What stands there. */
        val value: String,
    ) : ValueOfText

    /** Something that this version of the app doesn't know. It's set, so "Not set" would be wrong. */
    data object NotKnown : ValueOfText
}

/** What stands on a line. */
sealed interface ValueOfTechnical {
    /** "Not set" */
    data object NotSet : ValueOfTechnical

    /** This. */
    data class Is(
        /** What stands there. */
        val value: Technical,
    ) : ValueOfTechnical

    /** Something that this version of the app doesn't know. It's set, so "Not set" would be wrong. */
    data object NotKnown : ValueOfTechnical
}

/** What stands on a line. */
sealed interface ValueOfReplyLength {
    /** "Not set" */
    data object NotSet : ValueOfReplyLength

    /** This. */
    data class Is(
        /** What stands there. */
        val value: ReplyLength,
    ) : ValueOfReplyLength

    /** Something that this version of the app doesn't know. It's set, so "Not set" would be wrong. */
    data object NotKnown : ValueOfReplyLength
}

/** Why something can't be changed now. */
enum class Locked {
    /** "You can change these when a paired computer answers." */
    NoComputer,

    /** None of the computers that have this workspace or project is there. Another one would refuse the change. */
    NoneOfItsComputers,

    /** Something is being saved. */
    Saving,
}

/** How a save has ended. */
data class Saved(
    /** The tap. */
    val id: SaveId,
    /** The line. */
    val what: What,
    /** What became of it. */
    val end: SavedEnd,
)

/** What became of a save. */
sealed interface SavedEnd {
    /** A computer has it. If the line says something else, another device has changed it since. */
    data object Done : SavedEnd

    /** It wasn't saved, and the person can change the text. */
    data class Problem(val problem: io.cortexkit.alfonso.bridge.profile.Problem) : SavedEnd

    /** "Choose a known time zone." */
    data object UnknownTimeZone : SavedEnd

    /** "This workspace or project is no longer available." */
    data object PlaceGone : SavedEnd

    /** It wasn't saved. "This change couldn't be saved." */
    data object NotSaved : SavedEnd

    /**
     * Nobody knows whether it was saved: the answer was lost, and the profile that was read afterwards doesn't have it.
     * "This change couldn't be confirmed."
     */
    data object NotConfirmed : SavedEnd
}

/** The list "What you know". */
data class Known(
    /** The workspaces, then the projects, each by name. Each stands there once, whichever computers have it. */
    val places: List<Place>,
    /** A computer is being asked for its workspaces and projects, so there may be more in a moment. */
    val isReading: Boolean,
    /**
     * These computers are there, and couldn't be asked for their workspaces and projects. **So some can be missing,**
     * and the list mustn't look complete.
     */
    val notRead: List<ComputerKey>,
    /** These don't answer, and haven't said theirs since the app was started. Some can be missing for that, too. */
    val away: List<ComputerKey>,
)

/** A workspace or a project. */
data class Place(
    /** Which one. */
    val scope: Scope,
    /** Its name. `null` if no computer has said it: then something was written about it, and nobody here has it. */
    val name: String?,
    /** What the person knows there. */
    val text: LineOfText,
    /** Why it can't be changed now, if so. */
    val locked: Locked?,
)

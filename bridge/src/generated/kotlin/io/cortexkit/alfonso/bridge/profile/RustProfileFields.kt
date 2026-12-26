// Made by rust/phone-mirror from rust/phone-profile/src/fields.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.profile

/**
 * A workspace or a project, in which the person knows something. Two computers that have the same one call it by the
 * same id.
 */
data class Scope(
    /** Which of the two it is. */
    val kind: ScopeKind,
    /** Its id. */
    val id: String,
)

/** What somebody knows something in. */
enum class ScopeKind {
    /** A workspace. It counts in all of its projects that have no line of their own. */
    Workspace,

    /** A project. */
    Project,
}

/** How technical the person is. This also decides what the app itself shows. */
enum class Technical {
    /** "Everyday" */
    Everyday,

    /** "Computer-savvy" */
    ComputerSavvy,

    /** "Hacker" */
    Hacker,
}

/** How long the replies of Fonsos are. */
enum class ReplyLength {
    /** "Concise" */
    Concise,

    /** "Balanced" */
    Balanced,

    /** "Detailed" */
    Detailed,
}

/** One line of the profile. */
sealed interface What {
    /** The full name. */
    data object Name : What

    /** What Fonsos call the person. */
    data object Called : What

    /** The pronouns. */
    data object Pronouns : What

    /** How technical the person is. */
    data object Technical : What

    /** How long replies are. */
    data object ReplyLength : What

    /** The time zone. */
    data object TimeZone : What

    /** What the person knows in this workspace or project. */
    data class Knows(val scope: Scope) : What
}

/**
 * What the person wants a line to be.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Change {
    /** The full name. An empty text clears it, like each of the texts here. */
    data class Name(val text: String) : Change {
        override fun toString() = "Name(..)"
    }

    /** What Fonsos call the person. */
    data class Called(val text: String) : Change {
        override fun toString() = "Called(..)"
    }

    /** The pronouns. */
    data class Pronouns(val text: String) : Change {
        override fun toString() = "Pronouns(..)"
    }

    /** How technical the person is. */
    data class Technical(val technical: io.cortexkit.alfonso.bridge.profile.Technical) : Change {
        override fun toString() = "Technical(..)"
    }

    /** How long replies are. */
    data class ReplyLength(val replyLength: io.cortexkit.alfonso.bridge.profile.ReplyLength) : Change {
        override fun toString() = "ReplyLength(..)"
    }

    /** A zone's name as Android has it, such as `Europe/Berlin`. `null` clears it, which no screen offers today. */
    data class TimeZone(val text: String?) : Change {
        override fun toString() = "TimeZone(..)"
    }

    /** What the person knows in a workspace or a project. */
    data class Knows(val scope: Scope, val text: String) : Change {
        override fun toString() = "Knows(..)"
    }
}

/** What is wrong with a text, before anybody has seen it. */
sealed interface Problem {
    /** "Use at most 64 characters.", with the number that holds for this line. */
    data class TooLong(
        /** The number. */
        val most: Long,
    ) : Problem

    /** "Use one line." */
    data object NotOneLine : Problem
}

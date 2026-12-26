// Made by rust/phone-mirror from rust/phone-reach/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.reach

import io.cortexkit.alfonso.bridge.ComputerKey

/** The page "What this phone may use" of one computer. */
data class Page(
    /** The computer. */
    val computer: ComputerKey,
    /**
     * Its services, in the order of the computer. `null` until it has answered: no answer isn't the same as no service.
     */
    val services: List<ServiceRow>?,
    /** How sure all of this is. It holds for the pages of the services and groups, too. */
    val reading: Reading,
)

/** How sure is what the pages show. */
data class Reading(
    /** The computer is being asked. */
    val isUnderWay: Boolean,
    /** When it has answered last. "Not checked since 14:05" */
    val checkedAt: Long?,
    /** Why the last answer isn't the newest that there could be, if so. What is shown stays. */
    val trouble: Trouble?,
    /** So many services and things of the answer can't be shown. */
    val unreadable: Long,
)

/** Why there is no new answer. */
enum class Trouble {
    /** There's no session with the computer. It's asked by itself as soon as there is one. */
    Away,

    /** The computer is too old for this page. */
    NotOffered,

    /** It hasn't answered in time. */
    NoAnswer,

    /** It has refused to say it. */
    Refused,

    /** Its answer can't be read. */
    Unreadable,
}

/** What a service or a group allows this phone. */
enum class Stands {
    /** "All on" */
    AllOn,

    /** "Some on" */
    SomeOn,

    /** "View only" */
    ViewOnly,

    /** "Off" */
    Off,
}

/** A name from the computer. The screen draws it as plain text on one line. */
sealed interface Title {
    /** Words for a person. */
    data class Words(val text: String) : Title

    /** The name that programs use, because there are no words. The screen draws it as code. */
    data class Code(val text: String) : Title
}

/** A service in the list. */
data class ServiceRow(
    /** Its id, for `Reach::service`. */
    val id: String,
    /** Its name. */
    val title: Title,
    /** `null` for a word that this version doesn't know. Then the row says nothing about it. */
    val stands: Stands?,
)

/** The page of one service. */
data class ServicePage(
    /** Its name. It stays when the service goes. `null` if the computer has never named it. */
    val title: Title?,
    /** The computer has answered, and doesn't have the service now. It can come back while the page is open. */
    val isGone: Boolean,
    /** Its groups. */
    val groups: List<GroupRow>,
    /** The things in no group. */
    val things: List<Thing>,
    /** As in [Page.reading]. */
    val reading: Reading,
)

/** A group in the page of its service. */
data class GroupRow(
    /** Its id, for `Reach::group`. */
    val id: String,
    /** Its name. */
    val title: Title,
    /** What it's about. */
    val detail: String?,
    /** As in [ServiceRow.stands]. */
    val stands: Stands?,
)

/** The page of one group. */
data class GroupPage(
    /** As in [ServicePage.title]. */
    val title: Title?,
    /** As in [ServicePage.isGone]. */
    val isGone: Boolean,
    /** The things in it. */
    val things: List<Thing>,
    /** As in [Page.reading]. */
    val reading: Reading,
)

/** Something that this phone may do there, or not. */
data class Thing(
    /** Its name among the programs, with the way on which it's reached. No two things of a service have the same. */
    val id: String,
    /** Its name. */
    val title: Title,
    /** What it's about. */
    val detail: String?,
    /** Whether the phone may use it. */
    val `is`: Is,
)

/** Whether this phone may use something. */
sealed interface Is {
    /** "On" */
    data object On : Is

    /** "Off" */
    data object Off : Is

    /** It isn't there, whatever is switched. The reason stands in place of [Thing.detail]. */
    data class NotThere(val because: Because) : Is

    /** A word that this version doesn't know. The row says nothing about it. */
    data object NotKnown : Is
}

/** Why something isn't there. */
sealed interface Because {
    /** "Not available: needs Voice and Media and 2 more" */
    data class Needs(
        /** The first thing or service that is missing. */
        val first: Title,
        /** How many others are. */
        val more: Long,
    ) : Because

    /** "Not available: Notes isn't running", with the name of the service that it belongs to. */
    data class NotRunning(val title: Title) : Because

    /** "Only in the release version of the app" */
    data object OnlyInRelease : Because

    /** "Not available" */
    data object NotSaid : Because
}

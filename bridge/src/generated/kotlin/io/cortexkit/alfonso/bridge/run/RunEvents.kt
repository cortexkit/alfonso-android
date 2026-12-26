// Made by rust/phone-mirror from rust/phone-run/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.run

import io.cortexkit.alfonso.bridge.OwnWords

/** How well a page is known. */
sealed interface Stands {
    /** The computer was asked, and nothing has gone wrong. Without a run, that is the first reading. */
    data object Good : Stands

    /** It couldn't be read, and is tried again. The run, if there is one, is as it was when it was last read. */
    data object NotRefreshed : Stands

    /** The computer doesn't show this run, and it isn't asked again. */
    data class Over(val over: io.cortexkit.alfonso.bridge.run.Over) : Stands
}

/** Why nothing is asked for any more. */
enum class Over {
    /** The computer has no record of this run any more. */
    NoRecord,

    /**
     * The computer is older than this page, and doesn't show how runs went. That's over when it offers other
     * operations.
     */
    NotOffered,

    /** The computer doesn't take this phone for one that it's paired with. */
    NotThisPhone,

    /** The computer can't make sense of the question. */
    NotUnderstood,
}

/** A run as a page shows it. */
data class Shown(
    /** What was asked for. */
    val kind: RunKind,
    /** Its title. */
    val title: OwnWords,
    /** The line about the whole of it. */
    val whole: Whole,
    /** Its picture. */
    val picture: Picture,
)

// Made by rust/phone-mirror from rust/phone-hiring/src/hire.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.hiring

import io.cortexkit.alfonso.bridge.FonsoId

/** The page of a hire. */
data class HirePage(
    /** The name of the new Fonso. */
    val name: String,
    /** Its runner, for "Start its first chat on Model Runner". */
    val runner: Named,
    /** Its model, for the sentences of some refusals. */
    val model: Named,
    /** The Fonso it reports to, for the sentences of some refusals. */
    val head: Named?,
    /** The four steps. `null` when nothing can be said about them. */
    val steps: List<Mark>?,
    /** The line below them. */
    val said: Said?,
    /** The Fonso is there although the hire isn't finished. Only when its computer has named it. */
    val exists: Exists?,
    /** There's no session with its computer: "Waiting for studio. Your phone keeps trying." */
    val waitsForComputer: Boolean,
    /** The buttons. */
    val offers: Offers,
    /**
     * Nothing more happens by itself: it has ended, or the person decides. Once the page has shown that, `Event::Seen`
     * is due.
     */
    val rests: Boolean,
)

/** How a step stands. */
enum class Mark {
    /** It hasn't begun, as far as anybody knows. */
    Waits,

    /** It's at work. */
    Runs,

    /** It's done. */
    Done,

    /** It didn't work. The reason is in [HirePage.said]. */
    Failed,
}

/** What the page says about how it stands. */
sealed interface Said {
    /** "Closing this doesn't stop the hire." */
    data object ClosingIsFine : Said

    /** The sentence for this reason. For a code that the screen doesn't know it's "The hire couldn't be made." */
    data class Reason(val reason: io.cortexkit.alfonso.bridge.hiring.Reason) : Said

    /** "The phone lost the answer. Try again; it won't hire twice." */
    data object Lost : Said

    /** "The hire couldn't be made." */
    data object Unreadable : Said

    /** The phone couldn't write it down. */
    data class NotStored(
        /** The phone's storage is full. */
        val full: Boolean,
    ) : Said
}

/** What there is of a Fonso whose hire isn't finished. */
enum class Exists {
    /** "Juniper-2 exists, with no chat yet." */
    WithoutAChat,

    /** "Juniper-2 exists, and its chat has started." */
    WithItsChat,

    /** "Juniper-2 exists." */
    Somehow,
}

/** What can be done on the page of a hire. */
data class Offers(
    /** "Try again": the same request once more. */
    val tryAgain: Boolean,
    /** "Back" to the form, with everything in it. */
    val back: Boolean,
    /** "Open Juniper-2". */
    val open: FonsoId?,
)

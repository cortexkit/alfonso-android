// Made by rust/phone-mirror from rust/phone-alerts/src/lib.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.alerts

/**
 * A notification that has to go.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Gone(
    /** Its tag. */
    val tag: String,
    /**
     * The ticket that it carries. When the notification with this tag carries another one or none, a new alert has
     * taken its place meanwhile, and that one stays.
     */
    val ticket: Ticket,
) {
    override fun toString() = "Gone(..)"
}

/**
 * Something that has come and concerns what the core has open.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Tells {
    /** An alert of the account itself. */
    data object Account : Tells

    /** An alert about answers in the review with this id. */
    data class Review(val review: String) : Tells {
        override fun toString() = "Review(..)"
    }
}

/**
 * A notification.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Show(
    /** The name of the notification. A later one with the same name takes its place. */
    val tag: String,
    /** Which of the groups it belongs to. */
    val group: Group,
    /** The title. */
    val title: String,
    /** The text. It can have several lines. */
    val text: String,
    /** The text for a locked screen on which the person hides content. The title is "Alfonso" there. */
    val publicText: String,
    /**
     * The file with the finished picture of that Fonso, by its name in the folder of the pictures. It can be gone or
     * broken by now.
     */
    val face: String?,
    /** What the notification carries for a tap. Without one, a tap opens the app where it was. */
    val ticket: Ticket?,
    /**
     * What it's about, and so what a tap with its ticket opens. It's for whoever has to know whether the person has
     * just that on the screen. **It never goes into the notification,** see [Ticket].
     */
    val target: Target?,
    /** How many milliseconds Android leaves it on the screen, independent of the phone's date. */
    val timeout: Long?,
    /** It stands there without a sound and without lighting up the screen. */
    val quiet: Boolean,
) {
    override fun toString() = "Show(..)"
}

/** The groups of notifications, which the person can switch off one by one. */
enum class Group {
    /** Questions and forms. */
    Asks,

    /** Approvals, confirmations and what concerns the account. */
    Approvals,

    /** Everything that only tells something. */
    Notices,
}

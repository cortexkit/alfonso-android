// Made by rust/phone-mirror from alfonso-rules/crates/chat-outbox/src/lists.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.outbox

/**
 * What a message waits for on the computer. All words are the computer's, and new ones can come at any time. Only the
 * party of a post is this crate's: `ROOMS_HUB`, with the word of the room as the reason.
 */
data class Awaits(
    /** Who ends the wait, for example `runner`. */
    val party: String,
    /** Why, for example `runner_restart`. */
    val reason: String,
    /** Since when, in Unix milliseconds. */
    val since: Long?,
    /** When the computer gives up, in Unix milliseconds. */
    val deadline: Long?,
    /** When the computer tries again, in Unix milliseconds. */
    val next: Long?,
    /** A wait that lasts until somebody does something, not until the `held` time. */
    val withoutEnd: WithoutEnd?,
)

/** A chat's reason to keep a message without a countdown. */
sealed interface WithoutEnd {
    /** The person has put the Fonso to sleep. */
    data object Asleep : WithoutEnd

    /** The same wait can happen before the computer has taken the message. */
    data class Refusal(val by: ForNow) : WithoutEnd
}

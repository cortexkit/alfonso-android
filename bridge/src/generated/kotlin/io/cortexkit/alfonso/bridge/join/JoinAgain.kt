// Made by rust/phone-mirror from rust/phone-join/src/again.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.join

/** What the page shows. The meaning of each fact stands at the page of the same name in [Page]. */
sealed interface AgainPage {
    /** The person chooses a way to sign in. */
    data class SignIn(
        /** The way that was chosen, while it's under way. */
        val underWay: Way?,
        /** The address that was typed last, for its field. */
        val address: Address?,
        /** Why the last try came to nothing. Never that the address has an account, because that is an end. */
        val trouble: Trouble?,
    ) : AgainPage

    /** The person types the code from the mail. */
    data class EmailCode(
        /** Where the mail went. */
        val address: Address,
        /** When another mail can be asked for, on the steady clock. It can be over already. */
        val sendAgainAt: Long,
        /** Another mail is being asked for. A code can't be checked meanwhile. */
        val sending: Boolean,
        /** A code is being checked. */
        val checking: Boolean,
        /** Why the last code or the last mail came to nothing. */
        val trouble: Trouble?,
    ) : AgainPage
}

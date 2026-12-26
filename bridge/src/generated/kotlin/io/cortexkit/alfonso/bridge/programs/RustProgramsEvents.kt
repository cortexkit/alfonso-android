// Made by rust/phone-mirror from rust/phone-programs/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.programs

import io.cortexkit.alfonso.bridge.ComputerKey

/** A message in a chat, by the id that the app has for it. */
@JvmInline
value class CardId(val text: String)

/** Something on the screen that shows how a program stands. */
sealed interface Shown {
    /** The card of a message, see `Event::Refused`. */
    data class Card(val card: CardId) : Shown

    /** The row of a sign-in, for one computer. */
    data class SignIn(
        /** The computer. */
        val computer: ComputerKey,
        /** The sign-in by the computer's name for it, for example `oauth:anthropic`. */
        val signIn: String,
    ) : Shown
}

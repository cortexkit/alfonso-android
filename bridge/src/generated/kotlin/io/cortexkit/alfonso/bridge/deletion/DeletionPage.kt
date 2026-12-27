// Made by rust/phone-mirror from rust/phone-deletion/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.deletion

import io.cortexkit.alfonso.bridge.join.AccountWays
import io.cortexkit.alfonso.bridge.join.AgainPage
import io.cortexkit.alfonso.bridge.join.Way

/** The page on which the person asks for the deletion. */
data class Page(
    /** How far it is. */
    val step: Step,
    /** What the last step came to, if there's something to say. */
    val line: Line?,
)

/** What the page is waiting for. */
sealed interface Step {
    /** "Delete your CortexKit account?" What is deleted, what stays, and that it can be cancelled. */
    data object Overview : Step

    /** "Confirm it's you." */
    data class SignIn(
        /**
         * The ways, or the field for the code. Every way is offered: the phone doesn't know which ones the account has.
         */
        val page: AgainPage,
        /** What it's for. For Apple's second step, only Apple is offered. */
        val what: For,
    ) : Step

    /** "Hold to delete account". Nothing was sent yet. */
    data class Hold(
        /** Names this button. `Event::Held` gives it back. */
        val hold: HoldId,
        /** How the person has signed in for it. */
        val way: Way,
        /** Until when the button can be held, on the steady clock. After that the person signs in once more. */
        val until: Long,
        /** What it's for. */
        val what: For,
    ) : Step

    /** The request is out. It can't be called back. */
    data class Sending(
        /** What it's for. */
        val what: For,
    ) : Step

    /** Nobody knows whether the account has taken the request. "Check again". */
    data class Unsure(
        /** The account is being asked. */
        val isChecking: Boolean,
    ) : Step

    /**
     * The person is the only admin of an organization that has other members. It has to be dissolved, or its members
     * removed, first.
     */
    data object OnlyAdmin : Step

    /** The account has taken it. What is known of it stands where every deletion stands. */
    data class Asked(
        /** How it stands with the sign-in with Apple. */
        val apple: Apple,
    ) : Step

    /** A deletion that Apple was signing in for is no longer pending. */
    data object Finished : Step
}

/** What a sign-in and a hold are for. */
enum class For {
    /** The deletion. */
    Deletion,

    /** That Apple hears of the end of the account, too. The deletion waits already. */
    Apple,
}

/** How it stands with the sign-in with Apple. */
enum class Apple {
    /** There's nothing to do about it, or it can't be done any more. */
    Nothing,

    /** The person can sign in with Apple once more, so that Apple ends its part, too. It isn't needed. */
    Offered,

    /** Apple will hear of it when the deletion begins. */
    Ready,
}

/** What a step came to. */
sealed interface Line {
    /** The person has signed in to another account than the one of this phone. Nothing was sent. */
    data object OtherAccount : Line

    /**
     * The person has signed in by a way that no account has, with an address that has one: "This address already has a
     * CortexKit account. Sign in with GitHub, as you did before." These ways lead to it. Nothing was opened, and
     * nothing was sent. **No second account is offered here.**
     */
    data class AddressHasAccount(val ways: AccountWays) : Line

    /** The five minutes after the sign-in are over. Nothing was sent. */
    data object TookTooLong : Line

    /** The account wants another sign-in. Nothing has happened. */
    data object SignInAgain : Line

    /** The request didn't reach the account, and the account has said so. It can be held once more. */
    data object NotArrived : Line

    /** Another device cancelled the deletion before this step could finish. */
    data object CancelledMeanwhile : Line

    /** "Deleting an account isn't available right now." The way isn't open to this account. */
    data object NotAvailable : Line

    /** The account was asked too often today. */
    data class TooManyRequests(
        /** When it can be asked again, as the time of day in Unix milliseconds by the phone's clock. */
        val againAt: Long,
    ) : Line

    /** The account can't decide it just now. Nothing has happened, and the button can be held once more. */
    data class NotNow(
        /** After so many seconds it's worth another try. */
        val waitS: Long,
    ) : Line

    /** This app is too old for the account. */
    data object AppTooOld : Line

    /** The account has refused it for another reason. Nothing has happened. */
    data object Refused : Line
}

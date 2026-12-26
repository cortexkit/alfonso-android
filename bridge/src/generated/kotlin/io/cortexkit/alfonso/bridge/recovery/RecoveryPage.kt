// Made by rust/phone-mirror from rust/phone-recovery/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.recovery

import io.cortexkit.alfonso.bridge.signed.Clock

/** One opening of a page. Each touch names it. A screen only gives it back, and never makes one up. */
@JvmInline
value class PageId internal constructor(val number: Long)

/** "Make a recovery passkey file", as it stands now. */
data class Page(
    /** Its number. */
    val id: PageId,
    /** The computer that asks, by its public key. The name beside it is this phone's own. */
    val computer: String,
    /** The card's id there. */
    val card: String,
    /** What the card asks. `null`: this phone can't read it, and it can only be declined. */
    val facts: Facts?,
    /** When the request runs out, on the steady clock. `null` if that's over, or doesn't matter any more. */
    val endsAt: Long?,
    /** How far it is. */
    val stage: Stage,
    /** "Make it with your fingerprint", and at [Stage.CannotLock] "Try another password manager". */
    val make: Make,
    /** Whether "Decline" is there and works. */
    val declines: Boolean,
    /** What has gone wrong last. */
    val line: Line?,
    /**
     * A passkey was made on the way, or may have been, and there's no file for it: "No file was made. The passkey
     * "CortexKit recovery 3f9ca1d2" may still be in your password manager. You can delete it there." It isn't said
     * while [Page.mayExist] is true.
     */
    val passkeyIsLeft: Boolean,
    /** The vault may have made a file that never came here. Nobody knows. */
    val mayExist: Boolean,
    /** "Leave without saving? studio has to ask again." Only [Touch.Leave] and [Touch.Stay] count now. */
    val asksToLeave: Boolean,
    /** No touch counts before this moment on the steady clock, going back included. */
    val worksFrom: Long,
)

/** What a card says, all of it from its statement. */
data class Facts(
    /** The id of the recovery key, 32 hex digits. */
    val key: String,
    /** When it was asked, in Unix milliseconds by the computer's clock. */
    val askedAtMs: Long,
)

/** How far a card is. */
sealed interface Stage {
    /** The person can answer. */
    data object Asked : Stage

    /** Android's page for the passkey is open. The first of the three steps. */
    data object Passkey : Stage

    /** "This passkey can't lock a recovery file." With "Try another password manager". */
    data object CannotLock : Stage

    /** Android's check for the approval is open. The second step. */
    data object Approval : Stage

    /** "Sealing the file on studio". The third step. */
    data object Sealing : Stage

    /**
     * Nothing goes on by itself any more, and "Try again" is there. It sends the same bytes, and needs no second
     * approval.
     */
    data object Again : Stage

    /**
     * The app was ended meanwhile, so what the passkey had given is gone. The file is there, and nobody knows whether
     * it opens: "Your file is here. Use its passkey once more to check it." [Touch.TryAgain] opens Android's page for
     * that.
     */
    data object NeedsPasskey : Stage

    /** The file is there, and this phone has opened it. "Save the file". */
    data class Unsaved(
        /** The name that it gets. */
        val name: String,
        /** Android's dialog was closed: "Not saved yet. The file is only on this screen until you save it." */
        val wasClosed: Boolean,
    ) : Stage

    /** Android's dialog is open, or the file is being written. */
    data class Saving(
        /** The name that it gets. */
        val name: String,
    ) : Stage

    /** "Saved. Keep it with your important files." */
    data class Saved(
        /** The name that the dialog began with. The person may have changed it. */
        val name: String,
    ) : Stage

    /** The no is on its way. */
    data object Declining : Stage

    /** Nothing more comes of it. */
    data class Over(val end: End) : Stage
}

/** Why nothing more comes of a card. */
sealed interface End {
    /** It has run out. */
    data object Expired : End

    /** The computer doesn't ask any more. */
    data object Withdrawn : End

    /** Another device has answered it. */
    data object AnsweredElsewhere : End

    /** This phone has declined it. */
    data object Declined : End

    /** It isn't open any more, and nobody says why. */
    data object NoLongerOpen : End

    /** The vault has refused to make the file. */
    data class Refused(val refusal: Refusal) : End

    /**
     * What came back isn't the file that was asked for: it can't be read, this phone couldn't open it, or it holds
     * another key.
     */
    data object WrongFile : End

    /** The vault hasn't answered in time. */
    data object NoAnswer : End

    /** The person has left without saving, or a day has passed. */
    data object Left : End

    /**
     * This phone has approved it once, and what became of that isn't known any more. It never approves the same card
     * twice.
     */
    data object WasApproved : End
}

/** The button that asks for a passkey. */
sealed interface Make {
    /** It works. */
    data object Works : Make

    /** It isn't there, for this reason. */
    data class Not(val why: NoMake) : Make

    /** The page is past it. */
    data object Past : Make
}

/** Why this phone can't make the file. */
sealed interface NoMake {
    /** The card can't be read whole, or it doesn't fit the computer that it came from. */
    data object CannotBeRead : NoMake

    /** The time is over, by this clock. If it's only the phone's own, that one may be wrong. */
    data class Over(val clock: Clock) : NoMake

    /** A no may have arrived. */
    data object MayBeDeclined : NoMake

    /** This phone has no passkeys. */
    data object NoPasskeys : NoMake

    /**
     * This phone can't sign for this vault, or not yet. The words are those of the approvals that are answered with a
     * signature.
     */
    data class NotHere(val why: io.cortexkit.alfonso.bridge.approval.NotHere) : NoMake
}

/** What has gone wrong last. Nothing was sent, unless it says so. */
sealed interface Line {
    /** Android couldn't ask for a passkey. */
    data object PasskeyFailed : Line

    /** What the passkey gave couldn't be locked for the vault. */
    data object CouldNotLock : Line

    /** The approval was cancelled, or it took too long. */
    data object NotApproved : Line

    /** Android can't check the person, for this reason. */
    data class NoCheck(val why: io.cortexkit.alfonso.bridge.approval.NoCheck) : Line

    /** The signature isn't one of these bytes, or the key has changed meanwhile. */
    data object WrongSignature : Line

    /** The approval is there and couldn't be written down, so it hasn't gone out. "Try again" writes it again. */
    data object NotStored : Line

    /** The vault hasn't given the file yet. With what it has said last, if it has said anything. */
    data class NoFileYet(val refusal: Refusal?) : Line

    /** The no hasn't counted, or nobody knows. */
    data object NotDeclined : Line
}

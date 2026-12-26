// Made by rust/phone-mirror from rust/phone-recovery/src/opening.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.recovery

import io.cortexkit.alfonso.bridge.RecoveryWords

/** What the screen shows. The sentences are the screen's. */
sealed interface OpeningPage {
    /** "Vault recovery", with the button for a file. */
    data class Start(
        /** Why the last file didn't open. After that the button says "Open another file". */
        val trouble: Trouble?,
        /** One of Android's pages is open, so the button doesn't work. */
        val isBusy: Boolean,
    ) : OpeningPage

    /** "Your recovery words". Android has to forbid every picture of this page. */
    data class Words(
        /**
         * The words. **The screen lets go of them as soon as another page comes.** They are wiped with their last
         * holder.
         */
        val words: RecoveryWords,
        /** The id of the recovery key: "3f9c a1d2". It's worked out from the key itself. */
        val shortKey: String,
    ) : OpeningPage
}

/** Why a file didn't open. */
sealed interface Trouble {
    /** "This isn't a recovery file." */
    data object NotAFile : Trouble

    /** "No passkey on this phone opens this file." */
    data class NotOpened(val notOpened: io.cortexkit.alfonso.bridge.recovery.NotOpened) : Trouble
}

/** What was in the way. The sentence is the same for all. */
enum class NotOpened {
    /** The passkey isn't there. */
    NoPasskey,

    /** It's another passkey than the one that was asked for, or it has given no value. */
    NoValue,

    /** What it has given doesn't open this file, or the file was changed. */
    WrongValue,

    /** This phone has no passkeys. */
    NotOnThisPhone,

    /** Android couldn't ask. */
    Failed,
}

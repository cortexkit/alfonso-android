// Made by rust/phone-mirror from rust/phone-feature/src/android.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.recovery.AskPasskey

/**
 * Which of Android's pages to open.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface AskAndroid {
    /**
     * Ask for a passkey, or have one made, with an input to which it answers with a value. The [number][AskPasskey.id]
     * in it is the feature's own; the one that counts here is that of the order.
     */
    data class Passkey(val ask: AskPasskey) : AskAndroid {
        override fun toString() = "Passkey(..)"
    }

    /** Let the person choose where a new file goes, and write it there. */
    data class SaveFile(
        /** The name that the dialog begins with. */
        val name: String,
        /** All of the file. */
        val bytes: WipedBytes,
    ) : AskAndroid {
        override fun toString() = "SaveFile(..)"
    }

    /** Let the person choose a file, and read it. */
    data class OpenFile(
        /**
         * The most bytes that it can have. **One more is read at most,** and by that one the feature knows that the
         * file is too long.
         */
        val most: Long,
    ) : AskAndroid {
        override fun toString() = "OpenFile(..)"
    }
}

/**
 * How one of Android's pages has ended.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface AndroidEnd {
    /** There's a passkey, found or made. */
    data class Passkey(
        /** Its id, as raw bytes. */
        val credential: Bytes,
        /** What it has given for the input. */
        val gave: PasskeyGave,
    ) : AndroidEnd {
        override fun toString() = "Passkey(..)"
    }

    /** There's no passkey that fits. */
    data object NoneThere : AndroidEnd

    /** This phone has no passkeys at all, for example without Google's services. */
    data object NotOnThisPhone : AndroidEnd

    /** Every byte is written, and the file was closed without an error. */
    data object Saved : AndroidEnd

    /** The bytes of the chosen file. */
    data class Opened(val bytes: WipedBytes) : AndroidEnd {
        override fun toString() = "Opened(..)"
    }

    /** The person has closed the page, or Android has, or it was never shown. */
    data object Cancelled : AndroidEnd

    /** Anything else. A file that was begun is deleted again. */
    data object Failed : AndroidEnd
}

/** What a passkey has given for an input. */
sealed interface PasskeyGave {
    /** The first result of WebAuthn's `prf`. */
    data class Value(val bytes: WipedBytes) : PasskeyGave

    /** No result, and it doesn't say that it can't. A passkey that was just made may only say that `prf` is enabled. */
    data object Nothing : PasskeyGave

    /** It says that it can't: `prf` isn't enabled. */
    data object CannotLock : PasskeyGave
}

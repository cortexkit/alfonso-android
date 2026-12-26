// Made by rust/phone-mirror from rust/phone-recovery/src/passkey.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.recovery

import io.cortexkit.alfonso.bridge.Bytes

/** One question to Android, from the action to its end. */
@JvmInline
value class PasskeyId(val number: Long)

/**
 * A question about a passkey.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class AskPasskey(
    /** Its number. */
    val id: PasskeyId,
    /** Which passkey. */
    val which: Which,
    /** The first input for WebAuthn's `prf`, to be passed on unchanged. It isn't a secret. */
    val input: Bytes,
) {
    override fun toString() = "AskPasskey(..)"
}

/**
 * Which passkey is asked for.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Which {
    /** Any one for `PASSKEY_NAME` that is on this phone. Android shows no page when there's none. */
    data object AnyHere : Which

    /**
     * A new one, beside all that are there. Its user id has to be 32 new random bytes: with an old one Android would
     * replace that passkey, and the files that it opens would be lost.
     */
    data class New(
        /** What the password manager shows: "CortexKit recovery 3f9ca1d2". */
        val shownAs: String,
    ) : Which {
        override fun toString() = "New(..)"
    }

    /** Exactly this one. */
    data class This(
        /** Its id. */
        val credential: Bytes,
        /** It has to be on this phone. Otherwise Android may offer another device that is near. */
        val onlyHere: Boolean,
    ) : Which {
        override fun toString() = "This(..)"
    }
}

package io.cortexkit.alfonso.host

import java.security.Signature

sealed interface Answer {
    data class OpeningState(
        val names: GivenNames,
        val inFront: Boolean,
        val network: NetworkState,
        /** See [Signal.LocalNetwork]. */
        val isLocalNetworkAllowed: Boolean,
    ) : Answer

    class KeyWrapped(val wrapped: ByteArray) : Answer

    class KeyUnwrapped(val key: ByteArray) : Answer

    /** The certificates of the new key, byte for byte as Android gives them, the one of the key first. */
    class ReleaseKeyMade(val chain: List<ByteArray>) : Answer

    /**
     * An ECDSA signature in DER, exactly as the secure hardware made it. So its `s`
     * can be the larger of the two valid values.
     */
    class ReleaseProofSigned(val signature: ByteArray) : Answer

    /**
     * The release keys that Android shows now. A name that is missing here isn't
     * proof that the key is lost, because Android also gives an empty list when its
     * key store doesn't answer. Only [KeyGone] is proof.
     */
    data class ReleaseKeys(val names: List<String>) : Answer

    data object KeyDeleted : Answer

    /**
     * The approval key is there and can be used, or the tap key was made. [publicKey] is its public half in the form X.509, and [chain]
     * has its certificates, byte for byte as Android gives them, the key's own first.
     */
    class ApprovalKey(val publicKey: ByteArray, val chain: List<ByteArray>) : Answer

    /** There is no approval key that can be used, but one can be made. */
    data object NoApprovalKey : Answer

    /** There's none, and none can be made, because the phone has nothing to check the person with. */
    data object NoScreenLock : Answer

    data object NoFinger : Answer

    data object NoSensor : Answer

    /** Android's prompt needs it to check the person for exactly this signature. */
    class SignatureBegun(val begun: Signature) : Answer

    /** An ECDSA signature in DER, exactly as the secure hardware made it. */
    class ApprovalSigned(val signature: ByteArray) : Answer

    /**
     * It's the person: Android's key store has given a signature that it gives only after a check of them.
     *
     * No other module can make one. So whoever holds one can say "verified" to a computer, and nobody can say it by mistake.
     */
    class PersonVerified internal constructor() : Answer

    /** The phone has something to check the person with, but it can't be used at this moment. */
    data object CantCheckNow : Answer

    /**
     * The key doesn't exist any more and never comes back. After this answer the
     * person has to sign in or pair again, so it is given only when that is certain.
     */
    data object KeyGone : Answer

    /**
     * It didn't work this time and may work the next time. [exception] is the name of
     * a class, for the record. The message of the exception is left out on purpose:
     * the ones of Android's key store can contain names.
     */
    data class Failed(val exception: String) : Answer
}

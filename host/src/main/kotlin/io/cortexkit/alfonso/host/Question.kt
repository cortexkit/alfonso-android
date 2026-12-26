package io.cortexkit.alfonso.host

import java.security.Signature

/** What the core can ask of the phone. Each question gets exactly one [Answer]. */
sealed interface Question {
    /** What a core must know the moment it is opened. Signals begin with the first of these. */
    data object OpeningState : Question

    /** Encrypts a key of [WRAPPED_KEY_BYTES] bytes, so that only this phone can open it again. */
    class WrapKey(val key: ByteArray) : Question

    /** Opens what [WrapKey] made. */
    class UnwrapKey(val wrapped: ByteArray) : Question

    /**
     * Makes the key with which the phone proves to one computer that it runs the
     * genuine app. A key that has this name already is replaced.
     */
    class MakeReleaseKey(val name: String, val challenge: ByteArray) : Question

    /** Signs [challenge] as a message: the signature covers its SHA-256. */
    class SignReleaseProof(val name: String, val challenge: ByteArray) : Question

    data object ListReleaseKeys : Question

    /** Deletes a release key, an approval key or a tap key. One that isn't there counts as deleted. */
    class DeleteKey(val name: String) : Question

    /** Whether there's an approval key with this name that can still be used. It asks the person for nothing. */
    class LookAtApprovalKey(val name: String) : Question

    /**
     * Makes the key with which the person approves something, if there's none with this name that can be used. Each signature of it
     * takes one check of the person. Android writes [challenge] into its certificate. No computer takes a key with another one, so a
     * key that was made with another one is replaced.
     */
    class MakeApprovalKey(val name: String, val challenge: ByteArray) : Question

    /** Begins a signature of the approval key. It can be finished only after Android has checked the person for it. */
    class BeginApproval(val name: String) : Question

    /** Signs [message] with what [BeginApproval] has given, after the check. The signature covers the message's SHA-256. */
    class FinishApproval(val begun: Signature, val message: ByteArray) : Question

    /**
     * Begins a check of the person that signs nothing for anybody else. It has a key of its own, which is made when there is none that can
     * be used. The answer is [Answer.SignatureBegun], or why the person can't be checked.
     */
    data object BeginCheck : Question

    /**
     * Whether Android has really checked the person for what [BeginCheck] has given: it signs only then. [Answer.PersonVerified], or a
     * failure.
     */
    class FinishCheck(val begun: Signature) : Question

    /**
     * Makes the key that signs everyday approvals after a tap. **It asks the person for nothing,** so nobody sees anything of it. It's always
     * a new one: a key that has this name already is replaced. Android writes [challenge] into its certificate. The answer is
     * [Answer.ApprovalKey].
     */
    class MakeTapKey(val name: String, val challenge: ByteArray) : Question

    /** Signs [message] with the tap key, without a prompt. The signature covers the message's SHA-256. */
    class SignByTap(val name: String, val message: ByteArray) : Question

    companion object {
        const val WRAPPED_KEY_BYTES = 32

        /** All challenges are SHA-256 values. */
        const val CHALLENGE_BYTES = 32

        /** The name of every release key starts like this. */
        const val RELEASE_KEY_PREFIX = "release-"

        /** The name of every approval key starts like this. */
        const val APPROVAL_KEY_PREFIX = "approval-"

        /** The name of every tap key starts like this. Only these three sorts of keys can be made, used or deleted by name. */
        const val TAP_KEY_PREFIX = "tap-"
    }
}

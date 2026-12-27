package io.cortexkit.alfonso.host

import android.content.Context
import android.security.keystore.KeyPermanentlyInvalidatedException
import java.security.GeneralSecurityException
import java.security.Key
import java.security.KeyFactory
import java.security.PrivateKey
import java.security.SecureRandom
import java.security.Signature
import java.security.SignatureException
import java.security.spec.X509EncodedKeySpec
import javax.crypto.AEADBadTagException
import javax.crypto.Cipher
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

private const val WRAPPING_KEY = "store"

/** The phone's own key for checks of the person. No computer knows it, and it belongs to no account. */
private const val CHECK_KEY = "check"
private const val AES_GCM = "AES/GCM/NoPadding"
private const val ECDSA = "SHA256withECDSA"
private const val NONCE_BYTES = 12
private const val TAG_BYTES = 16

/** Each check signs new random bytes, so that no earlier signature fits. */
private const val CHECK_BYTES = 32

/** The pauses before the second and the third look: half a second and two seconds after the first one. */
private val PAUSES_BETWEEN_LOOKS = longArrayOf(500, 1500)

/**
 * Answers the questions about keys.
 *
 * What matters most here is the difference between [Answer.KeyGone] and a failure.
 * After "gone", the person is signed out and unsent messages are lost. So a key
 * counts as gone only when the store has said three times that it isn't there, or
 * when it can certainly never be used again. Every exception but the two named
 * below leaves this class and becomes [Answer.Failed].
 *
 * @param pause waits for so many milliseconds. Tests don't really wait.
 */
internal class Keys(private val storage: KeyStorage, private val pause: (Long) -> Unit) {

    fun wrap(key: ByteArray): Answer {
        require(key.size == Question.WRAPPED_KEY_BYTES)
        val wrapped = try {
            // Making a wrapping key replaces the present one, and everything it has wrapped
            // is lost. So "there is none" is asked three times here, too, although the very
            // first start of the app waits two seconds for it.
            val wrapping = lookFor(WRAPPING_KEY) ?: storage.makeWrappingKey(WRAPPING_KEY)
            encrypt(wrapping as SecretKey, key)
        } catch (_: KeyPermanentlyInvalidatedException) {
            // Nothing that this key has wrapped can be opened any more, so nothing is lost with it.
            encrypt(storage.makeWrappingKey(WRAPPING_KEY), key)
        }
        return Answer.KeyWrapped(wrapped)
    }

    fun unwrap(wrapped: ByteArray): Answer {
        require(wrapped.size == NONCE_BYTES + Question.WRAPPED_KEY_BYTES + TAG_BYTES)
        return withKey(WRAPPING_KEY) { key ->
            try {
                Answer.KeyUnwrapped(decrypt(key as SecretKey, wrapped))
            } catch (_: AEADBadTagException) {
                // There is a wrapping key, but another one made these bytes, for example on
                // the person's last phone. That one never comes back.
                Answer.KeyGone
            }
        }
    }

    fun makeRelease(name: String, challenge: ByteArray): Answer {
        requireReleaseName(name)
        require(challenge.size == Question.CHALLENGE_BYTES)
        return Answer.ReleaseKeyMade(storage.makeSigningKey(name, challenge))
    }

    fun signRelease(name: String, challenge: ByteArray): Answer {
        requireReleaseName(name)
        require(challenge.size == Question.CHALLENGE_BYTES)
        return withKey(name) { key ->
            val signature = Signature.getInstance(ECDSA).run {
                initSign(key as PrivateKey)
                update(challenge)
                sign()
            }
            Answer.ReleaseProofSigned(signature)
        }
    }

    fun listRelease(): Answer = Answer.ReleaseKeys(storage.names().filter(::isReleaseName))

    fun delete(name: String): Answer {
        require(isReleaseName(name) || isApprovalName(name) || isTapName(name))
        storage.delete(name)
        return Answer.KeyDeleted
    }

    /**
     * Most phones have no approval key, and this is asked at each start. So it doesn't wait for a second look when the store shows
     * other keys of ours, because then it isn't in trouble. A wrong "none" destroys nothing: [makeApproval] looks three times.
     */
    fun lookAtApproval(name: String): Answer {
        require(isApprovalName(name))
        return approval(name) { storage.find(name) ?: if (storage.names().isEmpty()) lookFor(name) else null }
    }

    private inline fun approval(name: String, look: () -> Key?): Answer {
        val isUsable = try {
            // Android notices only at the beginning of a signature that a key can never be used again.
            look()?.let(::begin) != null
        } catch (_: KeyPermanentlyInvalidatedException) {
            false
        }
        return when {
            isUsable -> approvalKey(name)
            storage.canCheckPerson() -> Answer.NoApprovalKey
            else -> when (storage.whyNoCheck()) {
                WhyNoCheck.NoFinger -> Answer.NoFinger
                WhyNoCheck.NoSensor -> Answer.NoSensor
                else -> Answer.NoScreenLock
            }
        }
    }

    /**
     * The account and the computers know the public half of the present key, so one that can still be used isn't replaced. The one
     * exception is a key that was made with another challenge, because no computer takes that one.
     */
    fun makeApproval(name: String, challenge: ByteArray): Answer {
        require(isApprovalName(name))
        require(challenge.size == Question.CHALLENGE_BYTES)
        val now = approval(name) { lookFor(name) }
        val isRight = now is Answer.ApprovalKey && wasMadeWith(challenge, now.chain.first())
        // A key for a person cannot be made when Android has no way to check them.
        if (isRight || now == Answer.NoScreenLock || now == Answer.NoFinger || now == Answer.NoSensor) return now
        storage.makeApprovalKey(name, challenge)
        return approvalKey(name)
    }

    private fun approvalKey(name: String) = Answer.ApprovalKey(storage.publicKey(name), storage.chain(name))

    fun beginApproval(name: String): Answer {
        require(isApprovalName(name))
        return withKey(name) { key ->
            val begun = begin(key)
            // On Android 10 the key outlives the last finger. Android's page would only open to say that there's none.
            when (storage.whyNoCheck()) {
                null -> Answer.SignatureBegun(begun)
                WhyNoCheck.NoFinger -> Answer.NoFinger
                WhyNoCheck.NoSensor -> Answer.NoSensor
                WhyNoCheck.NoScreenLock, WhyNoCheck.NotNow -> Answer.CantCheckNow
            }
        }
    }

    fun finishApproval(begun: Signature, message: ByteArray): Answer = Answer.ApprovalSigned(
        begun.run {
            update(message)
            sign()
        },
    )

    /**
     * Nobody waits for the public half of this key, and it signs nothing that anybody keeps. So every one that can't be used is replaced at
     * once, and nothing is lost if that was only a store in trouble.
     */
    fun beginCheck(): Answer {
        when (storage.whyNoCheck()) {
            WhyNoCheck.NoScreenLock -> return Answer.NoScreenLock
            WhyNoCheck.NoFinger -> return Answer.NoFinger
            WhyNoCheck.NoSensor -> return Answer.NoSensor
            WhyNoCheck.NotNow -> return Answer.CantCheckNow
            null -> {}
        }
        val begun = try {
            storage.find(CHECK_KEY)?.let(::begin)
        } catch (_: GeneralSecurityException) {
            // Android says so when the key can never be used again, for example after the screen lock was taken off and set anew.
            null
        }
        return Answer.SignatureBegun(begun ?: makeCheckKey())
    }

    private fun makeCheckKey(): Signature {
        storage.makeCheckKey(CHECK_KEY)
        return begin(checkNotNull(storage.find(CHECK_KEY)) { "the new key isn't there" })
    }

    /**
     * The key signs only after Android has checked the person for [begun]. Whoever says that this has happened isn't believed: the
     * signature has to be there, and it has to be one of this key. Without a check, the key store throws here.
     */
    fun finishCheck(begun: Signature): Answer {
        val message = ByteArray(CHECK_BYTES).also(SecureRandom()::nextBytes)
        val signature = begun.run {
            update(message)
            sign()
        }
        val public = KeyFactory.getInstance("EC").generatePublic(X509EncodedKeySpec(storage.publicKey(CHECK_KEY)))
        val isOurs = Signature.getInstance(ECDSA).run {
            initVerify(public)
            update(message)
            verify(signature)
        }
        if (!isOurs) throw SignatureException()
        return Answer.PersonVerified()
    }

    /**
     * Always makes a new one. The core asks for it only when it has no signature of the approval key that introduces an old one, and without
     * that no computer takes the old one.
     */
    fun makeTap(name: String, challenge: ByteArray): Answer {
        require(isTapName(name))
        require(challenge.size == Question.CHALLENGE_BYTES)
        storage.makeTapKey(name, challenge)
        return approvalKey(name)
    }

    fun signByTap(name: String, message: ByteArray): Answer {
        require(isTapName(name))
        return withKey(name) { key -> finishApproval(begin(key), message) }
    }

    private fun begin(key: Key) = Signature.getInstance(ECDSA).apply { initSign(key as PrivateKey) }

    private inline fun withKey(name: String, use: (Key) -> Answer): Answer = try {
        lookFor(name)?.let(use) ?: Answer.KeyGone
    } catch (_: KeyPermanentlyInvalidatedException) {
        Answer.KeyGone
    }

    /** Null when the store has said three times that there is no such key. */
    private fun lookFor(name: String): Key? {
        storage.find(name)?.let { return it }
        for (milliseconds in PAUSES_BETWEEN_LOOKS) {
            pause(milliseconds)
            storage.find(name)?.let { return it }
        }
        return null
    }

    private fun isReleaseName(name: String) =
        name.startsWith(Question.RELEASE_KEY_PREFIX) && name.length > Question.RELEASE_KEY_PREFIX.length

    private fun isApprovalName(name: String) =
        name.startsWith(Question.APPROVAL_KEY_PREFIX) && name.length > Question.APPROVAL_KEY_PREFIX.length

    private fun isTapName(name: String) =
        name.startsWith(Question.TAP_KEY_PREFIX) && name.length > Question.TAP_KEY_PREFIX.length

    /** A wrong name must never reach the wrapping key, which lies in the same store. */
    private fun requireReleaseName(name: String) = require(isReleaseName(name))
}

/** Twelve random bytes that the key store chooses anew each time (the nonce), and behind them the encrypted key with its tag. */
private fun encrypt(wrapping: SecretKey, key: ByteArray): ByteArray {
    val cipher = Cipher.getInstance(AES_GCM).apply { init(Cipher.ENCRYPT_MODE, wrapping) }
    val encrypted = cipher.doFinal(key)
    val nonce = cipher.iv
    // Reading takes this size for granted.
    check(nonce.size == NONCE_BYTES)
    return nonce + encrypted
}

private fun decrypt(wrapping: SecretKey, wrapped: ByteArray): ByteArray {
    val cipher = Cipher.getInstance(AES_GCM)
    cipher.init(Cipher.DECRYPT_MODE, wrapping, GCMParameterSpec(8 * TAG_BYTES, wrapped, 0, NONCE_BYTES))
    return cipher.doFinal(wrapped, NONCE_BYTES, wrapped.size - NONCE_BYTES)
}

/**
 * Opens what [Question.WrapKey] has made, on the thread of the caller and without a [Host]. It's for an alert, which comes when nothing of the
 * app runs. It can take two seconds when Android's key store is in trouble. Null when the key can't be opened now, whatever the reason is.
 */
fun unwrapKey(context: Context, wrapped: ByteArray): ByteArray? = try {
    (Keys(AndroidKeyStorage(context), Thread::sleep).unwrap(wrapped) as? Answer.KeyUnwrapped)?.key
} catch (_: Throwable) {
    // Errors, too: see QuestionThread.
    null
}

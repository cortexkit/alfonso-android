package io.cortexkit.alfonso.host

import java.security.Key
import javax.crypto.SecretKey

/** Why the person can't be checked. */
internal enum class WhyNoCheck {
    /** There is no screen lock. */
    NoScreenLock,

    /** Android 10 has a screen lock but no fingerprint or face set up for a check. */
    NoFinger,

    /** Android 10 has a screen lock but no hardware that can check a fingerprint or face. */
    NoSensor,

    /** It's there and can't be used at this moment. */
    NotNow,
}

/**
 * The phone's key store, reduced to what [Keys] needs. Tests put a store here that
 * is busy, broken or empty. Every function may throw anything.
 */
internal interface KeyStorage {
    /** Null only says that the store shows no such key at this moment, which a store in trouble does, too. */
    fun find(name: String): Key?

    /** Makes an AES key. One that has this name already is lost. */
    fun makeWrappingKey(name: String): SecretKey

    /** Makes a key that can only sign, and returns its certificates. One that has this name already is lost. */
    fun makeSigningKey(name: String, challenge: ByteArray): List<ByteArray>

    /** Makes a key that signs only after a check of the person, one check for each signature. One that has this name already is lost. */
    fun makeApprovalKey(name: String, challenge: ByteArray)

    /**
     * Makes a key that signs approvals without asking anybody. One that has this name already is lost. The hardware's own list in its
     * certificate says that it asks nobody, and a computer looks at that.
     */
    fun makeTapKey(name: String, challenge: ByteArray)

    /** The certificates of a key that is there, each as DER, the key's own first. */
    fun chain(name: String): List<ByteArray>

    /** The public half of a key that is there, in the form X.509. */
    fun publicKey(name: String): ByteArray

    /** Makes a key like an approval key, but with a certificate that proves nothing to anybody. One that has this name already is lost. */
    fun makeCheckKey(name: String)

    /** Whether there is something on this phone to check the person with for an approval key. */
    fun canCheckPerson(): Boolean

    /** Why Android's page for a check wouldn't open now. Null when nothing is known that speaks against it. */
    fun whyNoCheck(): WhyNoCheck?

    fun names(): List<String>

    /** Does nothing when there is no such key. */
    fun delete(name: String)
}

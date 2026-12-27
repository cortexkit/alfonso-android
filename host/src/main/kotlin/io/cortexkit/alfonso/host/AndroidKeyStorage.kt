package io.cortexkit.alfonso.host

import android.app.KeyguardManager
import android.content.Context
import android.hardware.biometrics.BiometricManager
import android.hardware.biometrics.BiometricManager.Authenticators
import android.os.Build
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import java.security.Key
import java.security.KeyPairGenerator
import java.security.KeyStore
import java.security.spec.ECGenParameterSpec
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey

private const val ANDROID_KEY_STORE = "AndroidKeyStore"

/**
 * Whether Android itself lets the tap key sign only while the phone is unlocked. It's wanted, and still off: Android has had faults with it on
 * older versions, where such a key could suddenly not be used any more. It has to be tried on real phones first. Without it, the app
 * alone sees to it that the key signs only for a card that is on the screen.
 */
private const val TAP_KEY_NEEDS_AN_UNLOCKED_PHONE = false

/**
 * The keys that Android keeps for this app. They are made inside the phone's key
 * store and nobody can read them out, this app included.
 *
 * StrongBox, a separate chip for keys, isn't asked for: cheap phones have none, and
 * where there is one, a signature can take half a second.
 */
internal class AndroidKeyStorage(private val context: Context) : KeyStorage {
    // Loaded for each use. On Android 10, a loaded store keeps its connection to the
    // system's key service. After that service has started anew, the old connection
    // answers "no such key" for every key, without an exception.
    private fun store(): KeyStore = KeyStore.getInstance(ANDROID_KEY_STORE).apply { load(null) }

    // getKey and not containsAlias: from Android 12 on, getKey throws when the store has
    // trouble, while containsAlias still calmly says that there is no such key.
    override fun find(name: String): Key? = store().getKey(name, null)

    override fun makeWrappingKey(name: String): SecretKey {
        // Not limited to an unlocked phone, because an alert has to be opened while the phone is locked.
        val spec = KeyGenParameterSpec.Builder(name, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
            .setKeySize(256)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .build()
        return KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, ANDROID_KEY_STORE)
            .apply { init(spec) }
            .generateKey()
    }

    override fun makeSigningKey(name: String, challenge: ByteArray): List<ByteArray> {
        val spec = KeyGenParameterSpec.Builder(name, KeyProperties.PURPOSE_SIGN)
            .setAlgorithmParameterSpec(ECGenParameterSpec("secp256r1"))
            .setDigests(KeyProperties.DIGEST_SHA256)
            .setAttestationChallenge(challenge)
            .build()
        KeyPairGenerator.getInstance(KeyProperties.KEY_ALGORITHM_EC, ANDROID_KEY_STORE)
            .apply { initialize(spec) }
            .generateKeyPair()
        return chain(name)
    }

    override fun makeTapKey(name: String, challenge: ByteArray) {
        val spec = KeyGenParameterSpec.Builder(name, KeyProperties.PURPOSE_SIGN)
            .setAlgorithmParameterSpec(ECGenParameterSpec("secp256r1"))
            .setDigests(KeyProperties.DIGEST_SHA256)
            .setAttestationChallenge(challenge)
            .setUserAuthenticationRequired(false)
            .setUnlockedDeviceRequired(TAP_KEY_NEEDS_AN_UNLOCKED_PHONE)
            .build()
        KeyPairGenerator.getInstance(KeyProperties.KEY_ALGORITHM_EC, ANDROID_KEY_STORE)
            .apply { initialize(spec) }
            .generateKeyPair()
    }

    override fun chain(name: String): List<ByteArray> =
        checkNotNull(store().getCertificateChain(name)) { "a key without certificates" }.map { it.encoded }

    override fun makeApprovalKey(name: String, challenge: ByteArray) = makeKeyForPerson(name) { setAttestationChallenge(challenge) }

    override fun makeCheckKey(name: String) = makeKeyForPerson(name) {}

    private fun makeKeyForPerson(name: String, more: KeyGenParameterSpec.Builder.() -> Unit) {
        val spec = KeyGenParameterSpec.Builder(name, KeyProperties.PURPOSE_SIGN)
            .setAlgorithmParameterSpec(ECGenParameterSpec("secp256r1"))
            .setDigests(KeyProperties.DIGEST_SHA256)
            .setUserAuthenticationRequired(true)
            // Whoever can add a finger knows the screen lock, and with that they could approve anyhow.
            .setInvalidatedByBiometricEnrollment(false)
            .apply {
                // Without these, Android takes only a fingerprint or a face, one check for each signature. Android 10 knows nothing
                // else for a key like this.
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                    setUserAuthenticationParameters(
                        0, KeyProperties.AUTH_BIOMETRIC_STRONG or KeyProperties.AUTH_DEVICE_CREDENTIAL,
                    )
                }
            }
            .apply(more)
            .build()
        KeyPairGenerator.getInstance(KeyProperties.KEY_ALGORITHM_EC, ANDROID_KEY_STORE)
            .apply { initialize(spec) }
            .generateKeyPair()
    }

    override fun publicKey(name: String): ByteArray =
        checkNotNull(store().getCertificate(name)) { "a key without a certificate" }.publicKey.encoded

    override fun canCheckPerson(): Boolean =
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            context.getSystemService(KeyguardManager::class.java).isDeviceSecure
        } else {
            @Suppress("DEPRECATION") // What came after it isn't there on Android 10.
            context.getSystemService(BiometricManager::class.java).canAuthenticate() == BiometricManager.BIOMETRIC_SUCCESS
        }

    override fun whyNoCheck(): WhyNoCheck? {
        if (!context.getSystemService(KeyguardManager::class.java).isDeviceSecure) return WhyNoCheck.NoScreenLock
        val biometrics = context.getSystemService(BiometricManager::class.java)
        return whyNoCheck(
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                biometrics.canAuthenticate(Authenticators.BIOMETRIC_STRONG or Authenticators.DEVICE_CREDENTIAL)
            } else {
                @Suppress("DEPRECATION") // The newer way needs Android 11.
                biometrics.canAuthenticate()
            },
            Build.VERSION.SDK_INT,
        )
    }

    override fun names(): List<String> = store().aliases().toList()

    override fun delete(name: String) = store().deleteEntry(name)
}

/** What `BiometricManager.canAuthenticate` has said. Of any other number, also one that comes with a later Android, the prompt says more. */
internal fun whyNoCheck(said: Int, sdk: Int): WhyNoCheck? = when (said) {
    BiometricManager.BIOMETRIC_ERROR_NONE_ENROLLED -> if (sdk == Build.VERSION_CODES.Q) WhyNoCheck.NoFinger else WhyNoCheck.NoScreenLock
    BiometricManager.BIOMETRIC_ERROR_NO_HARDWARE -> if (sdk == Build.VERSION_CODES.Q) WhyNoCheck.NoSensor else WhyNoCheck.NoScreenLock
    BiometricManager.BIOMETRIC_ERROR_HW_UNAVAILABLE -> WhyNoCheck.NotNow
    else -> null
}

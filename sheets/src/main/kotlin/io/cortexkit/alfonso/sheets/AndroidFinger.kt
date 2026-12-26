package io.cortexkit.alfonso.sheets

import android.app.Activity
import android.hardware.biometrics.BiometricManager.Authenticators
import android.hardware.biometrics.BiometricPrompt
import android.os.Build
import android.os.CancellationSignal
import java.security.Signature

/** Android's own page, and not the one of AndroidX: from Android 10 on it can do everything that's needed here. */
internal class AndroidFinger : FingerPage<Activity> {
    override fun open(screen: Activity, words: FingerWords, signature: Signature, says: (FingerSays) -> Unit): () -> Unit {
        val main = screen.mainExecutor
        // Android asks for one more tap after a face, unless somebody tells it not to. That stays, because a face that is recognized by
        // accident must not allow anything.
        val page = BiometricPrompt.Builder(screen).setTitle(words.title)
        words.second?.let(page::setSubtitle)
        words.text?.let(page::setDescription)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            page.setAllowedAuthenticators(Authenticators.BIOMETRIC_STRONG or Authenticators.DEVICE_CREDENTIAL)
        } else {
            // Android 10 can't take the screen lock for a signature. And its page needs a button, because it has none by itself.
            page.setNegativeButton(words.cancel, main) { _, _ -> says(FingerSays.Ended(FingerNumber.NEGATIVE_BUTTON)) }
        }
        val close = CancellationSignal()
        page.build().authenticate(
            BiometricPrompt.CryptoObject(signature), close, main,
            object : BiometricPrompt.AuthenticationCallback() {
                override fun onAuthenticationSucceeded(result: BiometricPrompt.AuthenticationResult?) =
                    says(FingerSays.Passed(result?.cryptoObject?.signature))

                // The text beside the number is for a person, and Android has shown it.
                override fun onAuthenticationError(errorCode: Int, errString: CharSequence?) = says(FingerSays.Ended(errorCode))
            },
        )
        return close::cancel
    }
}

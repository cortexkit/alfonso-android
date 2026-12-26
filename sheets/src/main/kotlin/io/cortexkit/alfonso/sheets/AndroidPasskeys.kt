package io.cortexkit.alfonso.sheets

import android.app.Activity
import android.os.CancellationSignal
import androidx.credentials.CreateCredentialResponse
import androidx.credentials.CreatePublicKeyCredentialRequest
import androidx.credentials.CreatePublicKeyCredentialResponse
import androidx.credentials.CredentialManager
import androidx.credentials.CredentialManagerCallback
import androidx.credentials.GetCredentialRequest
import androidx.credentials.GetCredentialResponse
import androidx.credentials.GetPublicKeyCredentialOption
import androidx.credentials.PublicKeyCredential
import androidx.credentials.exceptions.CreateCredentialCancellationException
import androidx.credentials.exceptions.CreateCredentialException
import androidx.credentials.exceptions.CreateCredentialInterruptedException
import androidx.credentials.exceptions.CreateCredentialNoCreateOptionException
import androidx.credentials.exceptions.CreateCredentialProviderConfigurationException
import androidx.credentials.exceptions.CreateCredentialUnsupportedException
import androidx.credentials.exceptions.GetCredentialException
import androidx.credentials.exceptions.publickeycredential.CreatePublicKeyCredentialException
import java.util.concurrent.Executor
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Passkeys that give a value, through AndroidX like those of a sign-in.
 *
 * The answers come as texts in objects of Android's and Google's, and go through other processes. All of these keep the value in memory
 * until something else takes the place, and nothing here can change that.
 *
 * @param worker finding out what the phone has reads files, so it doesn't happen on the main thread.
 */
internal class AndroidPasskeys(private val worker: Executor) : PasskeyPage<Activity> {
    override fun open(screen: Activity, ask: PasskeyAsk, says: (PasskeySays) -> Unit): () -> Unit {
        val main = screen.mainExecutor
        /** Either Android is called or it's closed, whichever comes first. */
        val isDecided = AtomicBoolean(false)
        val close = CancellationSignal()
        worker.execute {
            try {
                val manager = CredentialManager.create(screen)
                val call = if (ask.isNew) manager.new(screen, ask, says) else manager.existing(screen, ask, close, says)
                if (isDecided.compareAndSet(false, true)) call() else main.execute { says(PasskeySays.Ended(AccountEnd.Closed)) }
            } catch (_: RuntimeException) {
                // The words of the exception could hold what was asked.
                main.execute { says(PasskeySays.Ended(AccountEnd.Unknown)) }
            }
        }
        // After a cancellation, Google's library drops whatever comes, and Google's page stays all the same. So a new passkey isn't
        // cancelled, or one could be made of which nobody hears.
        return { if (!isDecided.compareAndSet(false, true) && !ask.isNew) close.cancel() }
    }

    private fun CredentialManager.new(screen: Activity, ask: PasskeyAsk, says: (PasskeySays) -> Unit): () -> Unit {
        val request = CreatePublicKeyCredentialRequest(ask.json, preferImmediatelyAvailableCredentials = ask.onlyHere)
        val callback = object : CredentialManagerCallback<CreateCredentialResponse, CreateCredentialException> {
            override fun onResult(result: CreateCredentialResponse) = says(
                if (result is CreatePublicKeyCredentialResponse) PasskeySays.Here(result.registrationResponseJson) else PasskeySays.Ended(AccountEnd.AnotherKind),
            )
            override fun onError(e: CreateCredentialException) = says(PasskeySays.Ended(whyNotMade(e)))
        }
        return { createCredentialAsync(screen, request, null, screen.mainExecutor, callback) }
    }

    private fun CredentialManager.existing(
        screen: Activity, ask: PasskeyAsk, close: CancellationSignal, says: (PasskeySays) -> Unit,
    ): () -> Unit {
        val request = GetCredentialRequest.Builder()
            .addCredentialOption(GetPublicKeyCredentialOption(ask.json))
            .setPreferImmediatelyAvailableCredentials(ask.onlyHere)
            .build()
        val callback = object : CredentialManagerCallback<GetCredentialResponse, GetCredentialException> {
            override fun onResult(result: GetCredentialResponse) {
                val credential = result.credential
                says(if (credential is PublicKeyCredential) PasskeySays.Here(credential.authenticationResponseJson) else PasskeySays.Ended(AccountEnd.AnotherKind))
            }
            override fun onError(e: GetCredentialException) = says(PasskeySays.Ended(whyNoAccount(e)))
        }
        return { getCredentialAsync(screen, request, close, screen.mainExecutor, callback) }
    }
}

internal fun whyNotMade(e: CreateCredentialException): AccountEnd = when (e) {
    is CreateCredentialCancellationException -> AccountEnd.Closed
    // The second one: no password manager on this phone makes passkeys.
    is CreateCredentialProviderConfigurationException, is CreateCredentialNoCreateOptionException -> AccountEnd.NoProvider
    is CreateCredentialUnsupportedException -> AccountEnd.NotSupported
    is CreateCredentialInterruptedException -> AccountEnd.Interrupted
    is CreatePublicKeyCredentialException -> AccountEnd.Refused
    else -> AccountEnd.Unknown
}

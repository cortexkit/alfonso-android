package io.cortexkit.alfonso.sheets

import android.app.Activity
import android.os.CancellationSignal
import androidx.credentials.Credential
import androidx.credentials.CredentialManager
import androidx.credentials.CredentialManagerCallback
import androidx.credentials.CustomCredential
import androidx.credentials.GetCredentialRequest
import androidx.credentials.GetCredentialResponse
import androidx.credentials.GetPublicKeyCredentialOption
import androidx.credentials.PublicKeyCredential
import androidx.credentials.exceptions.GetCredentialCancellationException
import androidx.credentials.exceptions.GetCredentialException
import androidx.credentials.exceptions.GetCredentialInterruptedException
import androidx.credentials.exceptions.GetCredentialProviderConfigurationException
import androidx.credentials.exceptions.GetCredentialUnsupportedException
import androidx.credentials.exceptions.NoCredentialException
import androidx.credentials.exceptions.publickeycredential.GetPublicKeyCredentialException
import com.google.android.libraries.identity.googleid.GetSignInWithGoogleOption
import com.google.android.libraries.identity.googleid.GoogleIdTokenCredential
import com.google.android.libraries.identity.googleid.GoogleIdTokenParsingException
import io.cortexkit.alfonso.bridge.join.Secret
import java.util.concurrent.Executor

/**
 * Passkeys and Google accounts through AndroidX, which asks Android itself or Google's services, whichever the phone has. Nothing of them
 * is loaded before the first tap.
 *
 * @param worker finding out what the phone has reads files, so it doesn't happen on the main thread.
 * @param client the Google client ID of the account service's web page. The service takes only a token that was made for that client.
 */
internal class AndroidAccounts(private val worker: Executor, private val client: String) : AccountPage<Activity> {
    override fun open(screen: Activity, ask: AccountAsk, says: (AccountSays) -> Unit): () -> Unit {
        val main = screen.mainExecutor
        val close = CancellationSignal()
        val callback = object : CredentialManagerCallback<GetCredentialResponse, GetCredentialException> {
            override fun onResult(result: GetCredentialResponse) = says(heard(result.credential))
            override fun onError(e: GetCredentialException) = says(AccountSays.Ended(whyNoAccount(e)))
        }
        worker.execute {
            try {
                CredentialManager.create(screen).getCredentialAsync(screen, request(ask), close, main, callback)
            } catch (_: RuntimeException) {
                // For example options that aren't JSON. The words of the exception could hold them.
                main.execute { says(AccountSays.Ended(AccountEnd.Unknown)) }
            }
        }
        return close::cancel
    }

    private fun request(ask: AccountAsk): GetCredentialRequest {
        val option = when (ask) {
            is AccountAsk.Passkey -> GetPublicKeyCredentialOption(ask.options.text)
            is AccountAsk.Google -> GetSignInWithGoogleOption.Builder(client).setNonce(ask.nonce.text).build()
        }
        // `preferImmediatelyAvailableCredentials` stays off, so that Android also offers the passkey of another phone.
        return GetCredentialRequest.Builder().addCredentialOption(option).build()
    }
}

internal fun heard(credential: Credential): AccountSays = when {
    credential is PublicKeyCredential -> AccountSays.Passkey(Secret(credential.authenticationResponseJson))
    credential is CustomCredential && credential.type in GOOGLE -> try {
        AccountSays.Google(Secret(GoogleIdTokenCredential.createFrom(credential.data).idToken))
    } catch (_: GoogleIdTokenParsingException) {
        AccountSays.Ended(AccountEnd.AnotherKind)
    }
    else -> AccountSays.Ended(AccountEnd.AnotherKind)
}

/** Google's library has two names for the same thing. The second is for a button of the app's own, as here. */
private val GOOGLE =
    setOf(GoogleIdTokenCredential.TYPE_GOOGLE_ID_TOKEN_CREDENTIAL, GoogleIdTokenCredential.TYPE_GOOGLE_ID_TOKEN_SIWG_CREDENTIAL)

internal fun whyNoAccount(e: GetCredentialException): AccountEnd = when (e) {
    is GetCredentialCancellationException -> AccountEnd.Closed
    is NoCredentialException -> AccountEnd.NoneThere
    is GetCredentialProviderConfigurationException -> AccountEnd.NoProvider
    is GetCredentialUnsupportedException -> AccountEnd.NotSupported
    is GetCredentialInterruptedException -> AccountEnd.Interrupted
    is GetPublicKeyCredentialException -> AccountEnd.Refused
    else -> AccountEnd.Unknown
}

package io.cortexkit.alfonso.sheets

import android.os.Bundle
import androidx.credentials.CustomCredential
import androidx.credentials.PasswordCredential
import androidx.credentials.exceptions.GetCredentialCancellationException
import androidx.credentials.exceptions.GetCredentialCustomException
import androidx.credentials.exceptions.GetCredentialException
import androidx.credentials.exceptions.GetCredentialInterruptedException
import androidx.credentials.exceptions.GetCredentialProviderConfigurationException
import androidx.credentials.exceptions.GetCredentialUnknownException
import androidx.credentials.exceptions.GetCredentialUnsupportedException
import androidx.credentials.exceptions.NoCredentialException
import androidx.credentials.exceptions.domerrors.NotAllowedError
import androidx.credentials.exceptions.publickeycredential.GetPublicKeyCredentialDomException
import io.cortexkit.alfonso.bridge.join.Secret
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** What Android's libraries and packages say, and what it means here. */
class AndroidSaysTest {
    @Test
    fun `every exception of a sign-in has its meaning`() {
        val expected = listOf<Pair<GetCredentialException, AccountEnd>>(
            GetCredentialCancellationException("words") to AccountEnd.Closed,
            NoCredentialException("words") to AccountEnd.NoneThere,
            GetCredentialProviderConfigurationException("words") to AccountEnd.NoProvider,
            GetCredentialUnsupportedException("words") to AccountEnd.NotSupported,
            GetCredentialInterruptedException("words") to AccountEnd.Interrupted,
            GetPublicKeyCredentialDomException(NotAllowedError(), "words") to AccountEnd.Refused,
            GetCredentialUnknownException("words") to AccountEnd.Unknown,
            GetCredentialCustomException("a.type.of.its.own", "words") to AccountEnd.Unknown,
        )
        for ((exception, end) in expected) assertEquals(exception.javaClass.simpleName, end, whyNoAccount(exception))
    }

    @Test
    fun `a password or something unknown is no way to sign in`() {
        for (credential in listOf(PasswordCredential("name", "word"), CustomCredential("a.type.of.its.own", Bundle()))) {
            assertEquals(AccountEnd.AnotherKind, (heard(credential) as AccountSays.Ended).end)
        }
    }

    @Test
    fun `only the addresses of a sign-in are opened`() {
        val opened = listOf(
            "https://github.com/login/oauth/authorize?client_id=1&state=a%20b",
            "https://appleid.apple.com/auth/authorize?response_mode=form_post",
            "https://account.cortexkit.io/v1/login/apple/app",
            "HTTPS://GitHub.com/login",
            "https://github.com:443/login",
        )
        for (address in opened) assertTrue(address, mayOpen(Secret(address)))
        val refused = listOf(
            "http://github.com/login", "https://github.com.evil.example/login", "https://evil.example/github.com", "https://api.github.com/login",
            "https://github.com@evil.example/login", "https://github.com:pass@github.com/login", "https://github.com:8443/login",
            "https://evil.example\\@github.com/login", "https://github.com\\.evil.example/login", "https:github.com/login", "https:///login",
            "https://github.com./login", "intent://github.com/login#Intent;scheme=https;end", "javascript:alert(1)", "file:///github.com",
            "github.com/login", " https://github.com/login", "https://cortexkit.io/login", "",
        )
        for (address in refused) assertFalse(address, mayOpen(Secret(address)))
    }

    @Test
    fun `the browser is always named if there is one to name`() {
        val all = listOf("plain.browser", "tab.browser", "other.tab.browser")
        val tabs = setOf("other.tab.browser", "tab.browser", "not.a.browser")
        assertEquals(Browser("other.tab.browser", isTab = true), chooseBrowser("other.tab.browser", all, tabs))
        assertEquals("the person's choice counts, also without tabs", Browser("plain.browser", isTab = false), chooseBrowser("plain.browser", all, tabs))
        // Android's own page that asks the person which app to take.
        assertEquals(Browser("tab.browser", isTab = true), chooseBrowser("android", all, tabs))
        assertEquals(Browser("tab.browser", isTab = true), chooseBrowser(null, all, tabs))
        assertEquals(Browser(null, isTab = false), chooseBrowser(null, listOf("plain.browser"), emptySet()))
        assertEquals(Browser(null, isTab = false), chooseBrowser(null, emptyList(), emptySet()))
    }
}

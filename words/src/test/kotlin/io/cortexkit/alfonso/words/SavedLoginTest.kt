package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.approvals.legacy.SignedWords

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.signed.Asker
import io.cortexkit.alfonso.bridge.signed.Decision
import io.cortexkit.alfonso.bridge.signed.Destination
import io.cortexkit.alfonso.bridge.signed.Facts
import io.cortexkit.alfonso.bridge.signed.Holder
import io.cortexkit.alfonso.bridge.signed.Named
import io.cortexkit.alfonso.bridge.signed.Part
import io.cortexkit.alfonso.bridge.signed.Permission
import io.cortexkit.alfonso.bridge.signed.Request
import io.cortexkit.alfonso.bridge.signed.Row
import io.cortexkit.alfonso.bridge.signed.Rule
import io.cortexkit.alfonso.bridge.signed.SecretUse
import io.cortexkit.alfonso.bridge.signed.Subject
import io.cortexkit.alfonso.bridge.signed.SubjectKind
import io.cortexkit.alfonso.bridge.signed.Use
import io.cortexkit.alfonso.bridge.signed.Vault
import io.cortexkit.alfonso.bridge.signed.Wants
import org.junit.Assert.assertEquals
import org.junit.Test

/** The title of a card about a saved login says what a yes does, because the browser asks nothing more. All apps have the same words. */
class SavedLoginTest {
    private val tally = Named("agent_tally", "Tally", "this phone", needsId = false)

    private fun request(to: Destination, name: String, signsIn: Boolean = false) = Request(
        "r1", Use(Wants.Secret(name, "1", to), signsIn, Asker(tally, Part.Itself, "chats", "H", 1), workers = false, Vault("fed-computer:1", "studio"), null, emptyList(), 1), null,
    )

    private fun title(facts: Facts) = Finished.text(SignedWords.title(facts, ComputerName("studio", null)))
    private fun asked(vararg sites: String, name: String = "harbour") = title(Facts.SecretUse(SecretUse(listOf(request(Destination.Login(sites.asList()), name)))))

    private fun permission(to: Destination?, decision: Decision = Decision.Use, kind: SubjectKind = SubjectKind.Secret, count: Int = 1): String {
        val row = Row(Holder.Fonso(tally, null), Subject(kind, Named("s1", "harbour", "vault", needsId = false), to), null, emptyList(), signsIn = false, emptyList())
        val permission = Permission("claustrum", decision, List(count) { row }, emptyList(), emptyList(), emptyList(), null)
        return title(Facts.Permission(permission))
    }

    @Test
    fun `it names the site and the login`() {
        assertEquals("Sign in to example.com with the saved login “harbour”?", asked("https://example.com"))
        assertEquals("Sign in to example.com with the saved login “harbour”?", permission(Destination.Login(listOf("https://example.com"))))
        assertEquals("the port stays", "Sign in to example.com:8443 with the saved login “harbour”?", asked("https://example.com:8443"))
        assertEquals("but not the usual one", "Sign in to example.com with the saved login “harbour”?", asked("https://example.com:443"))
    }

    @Test
    fun `an address that nothing protects stays whole`() =
        assertEquals("Sign in to http://nas.local:5000 with the saved login “harbour”?", asked("http://nas.local:5000"))

    @Test
    fun `with any other beginning the port says something`() =
        assertEquals("Sign in to http://nas.local:443 with the saved login “harbour”?", asked("http://nas.local:443"))

    @Test
    fun `below the title it says how the password gets there`() {
        val login = request(Destination.Login(listOf("https://example.com")), "harbour")
        val key = request(Destination.Key(listOf(Rule("example.com", null, "/", "example.com/")), "authorization_bearer"), "tides")
        fun below(vararg requests: Request) = SignedWords.explanation(Facts.SecretUse(SecretUse(requests.asList())))?.let(Finished::text)
        val typed = "The Fonso never sees the password. The computer types it into the sign-in form."
        assertEquals(typed, below(login))
        assertEquals(typed, below(login, login))
        val pressing = request(Destination.Login(listOf("https://example.com")), "harbour", signsIn = true)
        val pressed = "The Fonso never sees the password. The computer types it into the sign-in form and presses the sign-in button."
        assertEquals(pressed, below(pressing))
        assertEquals(pressed, below(pressing, pressing))
        assertEquals("one of two, which says so itself", typed, below(pressing, login))
        val both = SecretUse(listOf(pressing, login))
        assertEquals(listOf("Also presses the sign-in button", null), both.requests.map { one -> SignedWords.presses(one.says!!, both)?.let(Finished::text) })
        assertEquals(null, SignedWords.presses(pressing.says!!, SecretUse(listOf(pressing))))
        assertEquals("The Fonso never sees the secret. The computer adds it to the Fonso’s requests.", below(key))
        assertEquals("The Fonso never sees them. The computer adds them to the Fonso’s requests.", below(key, key))
        assertEquals("The Fonso never sees these secrets.", below(login, key))
        assertEquals("one that can't be read", "The Fonso never sees these secrets.", below(login, login.copy(says = null)))
    }

    @Test
    fun `an address with other letters stands between quotation marks`() =
        assertEquals("Sign in to “exаmple.com” with the saved login “harbour”?", asked("https://ex\u0430mple.com"))

    @Test
    fun `with several sites none of them stands for all`() {
        assertEquals("Sign in with the saved login “harbour”?", asked("https://example.com", "https://example.org"))
        assertEquals("Sign in with the saved login “harbour”?", permission(Destination.Login(listOf("https://example.com", "https://example.org"))))
    }

    @Test
    fun `everything else keeps its title`() {
        val key = Destination.Key(listOf(Rule("example.com", null, "/", "example.com/")), "authorization_bearer")
        assertEquals("Tally wants to use a secret", title(Facts.SecretUse(SecretUse(listOf(request(key, "harbour"))))))
        val login = Destination.Login(listOf("https://example.com"))
        assertEquals("Tally wants to use 2 secrets", title(Facts.SecretUse(SecretUse(List(2) { request(login, "harbour") }))))
        assertEquals("Allow this access?", permission(key))
        assertEquals("Allow this access?", permission(login, count = 2))
        assertEquals("Keep these permissions?", permission(login, Decision.KeepExisting))
    }
}

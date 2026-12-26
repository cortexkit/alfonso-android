package io.cortexkit.alfonso.page

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test

private const val HOST = "0123456789abcdef0123456789abcdef.invalid"
private val NEW = WebViewKind(keptApart = true, version = 140)

class PageRulesTest {
    private val files = listOf(
        PageFile(40, "app.js", "text/javascript"),
        PageFile(3, "pages/index.html", "text/html; charset=\"iso-8859-1\""),
        PageFile(9, "a b.css", "text/css"),
        PageFile(12, "odd", "text/html\r\nSet-Cookie: x=1"),
    )

    private fun rules(network: Boolean = true, fully: Boolean = false, webView: WebViewKind = NEW) =
        PageRules(files, 3, network, fully, webView, HOST)

    private fun PageRules.policy() = headers.getValue("Content-Security-Policy").split("; ").associate { it.substringBefore(' ') to it.substringAfter(' ') }

    @Test
    fun thePageHasAnAddressThatNoNetworkKnowsAndEachOpeningANewOne() {
        assertEquals("http://$HOST/pages/index.html", rules().address)
        val hosts = List(100) { PageRules.newHost() }
        assertEquals(100, hosts.toSet().size)
        assertTrue(hosts.all { Regex("[0-9a-f]{32}\\.invalid").matches(it) })
    }

    @Test
    fun itsOwnFilesComeFromTheListAndNothingElse() {
        for (rules in listOf(rules(), rules(network = false))) {
            fun answer(path: String, method: String = "GET") = rules.answer(method, "http://$HOST$path")
            assertEquals(Answer.OfThePage(40, "text/javascript", null), answer("/app.js"))
            assertEquals(Answer.OfThePage(40, "text/javascript", null), answer("/app.js?v=../../x#/../y"))
            assertEquals(Answer.OfThePage(3, "text/html", "iso-8859-1"), answer("/pages/index.html"))
            assertEquals(Answer.OfThePage(9, "text/css", null), answer("/a%20b.css"))
            // Whatever a computer says about a file never becomes a header of its own.
            assertEquals(Answer.OfThePage(12, "application/octet-stream", null), answer("/odd"))
            for (path in listOf("/", "", "/App.js", "/missing", "/pages", "/pages/", "/pages/../app.js", "/%2e%2e/app.js", "//app.js", "/app.js/")) {
                assertEquals(path, Answer.NotThere, answer(path))
            }
            assertEquals(Answer.NotThere, answer("/app.js", "POST"))
        }
    }

    @Test
    fun theHostHasToBeExactlyItsOwn() {
        for (address in listOf(
            "https://$HOST/app.js", "http://$HOST:80/app.js", "http://x@$HOST/app.js", "http://$HOST.example.com/app.js",
            "http://ffffffffffffffffffffffffffffffff.invalid/app.js", "file:///app.js", "content://$HOST/app.js",
        )) {
            val answer = rules().answer("GET", address)
            assertFalse(address, answer is Answer.OfThePage)
            if ("example.com" !in address) assertEquals(address, Answer.NotThere, answer)
        }
    }

    @Test
    fun theWebOnlyWithNetworkAndOnlyEncrypted() {
        assertEquals(Answer.FromTheWeb, rules().answer("GET", "https://cdn.example.com/chart.js"))
        assertEquals(Answer.FromTheWeb, rules().answer("POST", "https://cdn.example.com/"))
        for (address in listOf("http://cdn.example.com/chart.js", "https://192.168.1.1/", "https://router/", "https://nas.local/", "ftp://example.com/", "https://", "file:///etc/hosts", "content://settings/system")) {
            assertEquals(address, Answer.NotThere, rules().answer("GET", address))
        }
        assertEquals(Answer.NotThere, rules(network = false).answer("GET", "https://cdn.example.com/chart.js"))
    }

    @Test
    fun nothingButThePageItselfIsShownAsAPage() {
        for (rules in listOf(rules(), rules(network = false))) {
            fun shown(address: String) = rules.answer("GET", address, wholePage = true)
            assertTrue(shown(rules.address) is Answer.OfThePage)
            assertTrue(shown(rules.address + "#week") is Answer.OfThePage)
            for (address in listOf("https://example.com/", "http://$HOST/app.js", rules.address + "?again", "http://$HOST/", "about:blank")) {
                assertEquals(address, Answer.NotThere, shown(address))
            }
        }
    }

    @Test
    fun scriptsNeedNetworkAndAWebViewThatKeepsThemApart() {
        assertTrue(rules().scripts)
        assertFalse(rules(network = false).scripts)
        assertFalse(rules(webView = NEW.copy(keptApart = false)).scripts)
        assertFalse(rules(webView = NEW.copy(version = 119)).scripts)
        assertTrue(rules(webView = NEW.copy(version = 120)).scripts)
        // The person's yes can't bring them back.
        for (rules in listOf(rules(network = false, fully = true), rules(fully = true, webView = NEW.copy(version = 91)), rules(fully = true, webView = NEW.copy(keptApart = false)))) {
            assertFalse(rules.runsFully)
            assertEquals("'none'", rules.policy()["script-src"])
            assertEquals("'none'", rules.policy()["worker-src"])
        }
    }

    @Test
    fun theHeadersOfAPageWithNetwork() {
        assertEquals(
            "default-src 'self' https: data: blob:; script-src 'self' https: 'unsafe-inline'; style-src 'self' https: 'unsafe-inline'; " +
                "connect-src 'self' https: wss:; worker-src 'none'; frame-src 'none'; object-src 'none'; form-action 'none'; base-uri 'none'; webrtc 'block'",
            rules().headers["Content-Security-Policy"],
        )
        assertEquals("off", rules().headers["X-DNS-Prefetch-Control"])
        assertEquals("no-referrer", rules().headers["Referrer-Policy"])
        assertEquals("no-store", rules().headers["Cache-Control"])
    }

    @Test
    fun withoutNetworkNoRuleNamesTheWeb() {
        val policy = rules(network = false).headers.getValue("Content-Security-Policy")
        assertFalse(policy, "https:" in policy || "wss:" in policy)
        assertTrue(policy, "script-src 'none'" in policy)
    }

    @Test
    fun runningFullyAddsExactlyThreeThings() {
        val usual = rules().policy()
        val full = rules(fully = true).policy()
        assertEquals("${usual["script-src"]} 'unsafe-eval' 'wasm-unsafe-eval'", full["script-src"])
        assertEquals("'self' blob:", full["worker-src"])
        assertEquals(usual - "script-src" - "worker-src", full - "script-src" - "worker-src")
    }

    @Test
    fun onlyATappedWebAddressIsAskedAbout() {
        val rules = rules()
        assertEquals(Leaving.Ask(PageTarget("https://example.com/x", "example.com")), rules.leave("https://example.com/x", tapped = true))
        assertEquals(Leaving.Refused, rules.leave("https://example.com/x", tapped = false))
        for (address in listOf(rules.address, "http://$HOST/app.js", "intent://x/#Intent;scheme=https;end", "about:blank", "data:text/html,x", "file:///etc/hosts", "tel:1")) {
            for (tapped in listOf(true, false)) assertEquals(address, Leaving.Refused, rules.leave(address, tapped))
        }
    }

    @Test
    fun whatStandsBelowThePage() {
        fun below(rules: PageRules, leftOut: String? = null, answers: Boolean = true) = PageNote.below(rules, leftOut, answers)
        assertEquals(listOf(PageNote.Lighter), below(rules()))
        assertEquals(emptyList<PageNote>(), below(rules(fully = true)))
        assertEquals(emptyList<PageNote>(), below(rules(network = false)))
        assertEquals(listOf(PageNote.NotKeptApart), below(rules(webView = NEW.copy(keptApart = false))))
        assertEquals(listOf(PageNote.OldWebView), below(rules(webView = WebViewKind(keptApart = false, version = 91))))
        assertEquals(listOf(PageNote.NoAnswer, PageNote.Lighter, PageNote.LeftOut("a.css was left out.")), below(rules(), "a.css was left out.", answers = false))
        // What has just happened to the file comes before what holds for the page all the time.
        assertEquals(listOf(PageNote.Said("It's gone."), PageNote.Lighter), PageNote.below(rules(), null, answers = true, said = "It's gone."))
        assertNotEquals(below(rules()), below(rules(), "a.css was left out."))
    }
}

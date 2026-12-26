package io.cortexkit.alfonso.page

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class WebAddressTest {
    // The first four tests have the iPhone's cases (PageNavigationPolicyTests.swift).

    @Test
    fun webAddressesWithAHostCanBeOpened() {
        for (address in listOf(
            "https://example.com", "http://example.com/a", "HTTPS://example.com/", "https://example.com:8443/x",
            "https://example.com/%2e%2e/x?a=b#c", "https://192.168.1.1/", "https://Example.com/path/../x?q=1&utm_source=page#frag",
        )) {
            assertEquals("nothing is taken away", address, PageTarget.of(address)?.address)
        }
        assertEquals("example.com", PageTarget.of("https://Example.com/path")?.host)
    }

    @Test
    fun everythingElseCannot() {
        for (address in listOf(
            "ftp://example.com/", "file:///etc/passwd", "javascript:alert(1)", "data:text/html,x", "about:blank", "about:srcdoc",
            "mailto:a@example.com", "tel:123", "alfonso://ask/1", "blob:https://example.com/1", "blob:http://0123.invalid/1234",
            "https:///path", "https:path", "http://", "https://user@example.com/", "https://user:pw@example.com/",
            "https://:pw@example.com/", "https://@example.com/",
            // Android's own ways to another app.
            "intent://example.com/#Intent;scheme=https;end", "market://details?id=x", "content://settings/system", "android-app://com.example/https/x",
            "https://exam ple.com/", "https://example.com:port/", "https://example.com%2eother.example/", "https://exa\nmple.com/", "",
        )) {
            assertNull(address, PageTarget.of(address))
        }
    }

    @Test
    fun aForeignLetterShowsInTheHost() {
        assertEquals("xn--bcher-kva.example", PageTarget.of("https://b\u00FCcher.example/")?.host)
        assertEquals("xn--pple-43d.com", PageTarget.of("https://\u0430pple.com/")?.host)
        assertEquals("xn--bcher-kva.example", PageTarget.of("https://xn--bcher-kva.example/")?.host)
    }

    @Test
    fun punycodeIsThatOfTheStandard() {
        val known = mapOf("bücher" to "bcher-kva", "münchen" to "mnchen-3ya", "日本語" to "wgv71a119e", "пример" to "e1afmkfd", "ü" to "tda")
        for ((word, code) in known) assertEquals(code, PlainHost.punycode(word))
        // A letter that takes two places in Java counts once.
        assertEquals("ls8h", PlainHost.punycode("\uD83D\uDCA9"))
    }

    @Test
    fun aPageOfOursIsNoPlaceToOpen() {
        assertNull(PageTarget.of("http://0123456789abcdef0123456789abcdef.invalid/other.html"))
        assertNull(PageTarget.of("http://0123456789abcdef0123456789abcdef.invalid./other.html"))
    }

    @Test
    fun aPageLoadsOnlyFromNamesOfTheWeb() {
        for (host in listOf("example.com", "cdn.example.com", "EXAMPLE.com", "example.com.", "xn--bcher-kva.example", "locale.example", "mylan.example", "1.example")) {
            assertTrue(host, isOnTheWeb(host))
        }
        for (host in listOf(
            // Without a dot, and the endings of home networks.
            "router", "localhost", "nas.local", "router.lan", "a.internal", "printer.home.arpa", "x.localhost", "NAS.LOCAL", "nas.local.", "router.",
            // Numbers in every form that a browser reads as one.
            "192.168.1.1", "10.0.2.2", "8.8.8.8", "127.1", "0x7f.1", "2130706433", "1.2.3.0x4", "192.168.1.1.", "[::1]", "[fe80::1]", "[::ffff:192.168.1.1]",
            // Another page of ours.
            "0123456789abcdef0123456789abcdef.invalid",
            "", ".", "..", "a b.example",
        )) {
            assertFalse(host, isOnTheWeb(host))
        }
    }
}

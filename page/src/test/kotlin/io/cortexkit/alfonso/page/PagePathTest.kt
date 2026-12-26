package io.cortexkit.alfonso.page

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** The cases are the iPhone's (PagePathTests.swift), so that both phones and the core read a path alike. */
class PagePathTest {
    private fun refused(vararg paths: String) = paths.forEach { assertNull(it, PagePath.name(it)) }

    @Test
    fun plainPathsAreTheirNames() {
        assertEquals("index.html", PagePath.name("/index.html"))
        assertEquals("css/site/style.css", PagePath.name("/css/site/style.css"))
        assertEquals("a b.html", PagePath.name("/a%20b.html"))
        assertEquals("café.html", PagePath.name("/caf%C3%A9.html"))
    }

    @Test
    fun decodesExactlyOnce() {
        assertEquals("%2e%2e/secret", PagePath.name("/%252e%252e/secret"))
        assertEquals("%61.html", PagePath.name("/%2561.html"))
        assertEquals("a%2Fb", PagePath.name("/a%252Fb"))
        // A tilde is a letter like others, and never a person's folder.
        assertEquals("~/notes.html", PagePath.name("/~/notes.html"))
        assertEquals("~user/x", PagePath.name("/%7Euser/x"))
    }

    @Test
    fun refusesDecodedSeparators() = refused("/a%2fb", "/a%2Fb", "/a%5cb", "/a%5Cb", "/a\\b", "/%5c%5cserver/share")

    @Test
    fun refusesControlCharacters() = refused("/a%00b", "/%00", "/a%0Ab", "/a%0d", "/a%09b", "/a%7F", "/a%1Bb", "/a%C2%85b")

    @Test
    fun refusesDotsAtTheStartEncodedOrNot() = refused(
        "/..", "/a/../b", "/.", "/a/./b", "/%2e%2e", "/%2E%2E/x", "/a/%2e%2e/b", "/%2e", "/.%2e", "/%2e.",
        "/.git/config", "/a/.env", "/%2egit/HEAD", "/.hidden.html", "/.%CC%81x",
    )

    @Test
    fun refusesEmptyPartsAndDrives() = refused("", "/", "index.html", "//a", "//server/share", "/a//b", "/a/", "/C:/x", "/c:", "/c%3A/x", "/a/C:x")

    @Test
    fun refusesBrokenEscapesAndBrokenLetters() = refused(
        "/%zz", "/%2", "/a%", "/%g0", "/%%41", "/%+1", "/%FF", "/%C3", "/%C3%28", "/%ED%A0%80", "/%F8%88%80%80%80", "/\uD800",
    )

    @Test
    fun nothingIsRespelled() {
        val composed = PagePath.name("/%C3%A9.html")
        val decomposed = PagePath.name("/e%CC%81.html")
        assertEquals("\u00E9.html", composed)
        assertEquals("e\u0301.html", decomposed)
        assertNotEquals(composed, decomposed)
        assertEquals("Index.HTML", PagePath.name("/Index.HTML"))
        assertEquals("A", PagePath.name("/%41"))
    }

    @Test
    fun aNameAsAPathIsReadAsTheSameName() {
        for (name in listOf("index.html", "a b/c d.html", "café/e\u0301.js", "100%.html", "~x/日本.css", "a+b=c&d;e.html")) {
            assertEquals(name, PagePath.name(PagePath.path(name)))
        }
        assertEquals("/a%20b/c%25.html", PagePath.path("a b/c%.html"))
    }
}

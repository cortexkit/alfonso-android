package io.cortexkit.alfonso.files

import org.junit.Assert.assertEquals
import org.junit.Test

class ShownNameTest {
    private fun shown(given: String?) = shownName(given, "application/pdf", "pdf")

    @Test
    fun anOrdinaryNameStays() {
        for (name in listOf("Plan for Lisbon.pdf", "ağaç 木.tar.gz", "Makefile", ".profile", "a.b c")) assertEquals(name, shown(name))
    }

    @Test
    fun withoutANameItIsPhotoOrFile() {
        for (nothing in listOf(null, "", " ", "..", ".", "a/b/", "\u202e\u0007", "../..")) {
            assertEquals("File.pdf", shown(nothing))
            assertEquals("Photo.jpg", shownName(nothing, "image/jpeg", "jpg"))
        }
        assertEquals("File", shownName(null, "application/x-unheard-of", null))
    }

    @Test
    fun foldersAreLeftOut() {
        assertEquals("passwd", shown("../../etc/passwd"))
        assertEquals("a.pdf", shown("C:\\Users\\mina\\a.pdf"))
    }

    @Test
    fun marksThatHideOrTurnTextAreLeftOut() {
        val marks = "\u202a\u202b\u202c\u202d\u202e\u2066\u2067\u2068\u2069"
        assertEquals("photogpj.exe", shown("photo${marks}gpj\n\u0000\u0085.exe"))
        assertEquals("half.pdf", shown("ha\uD83Dlf.pdf"))
    }

    @Test
    fun aLongNameKeepsItsEnding() {
        val phone = "\uD83D\uDCF1"
        val short = shown(phone.repeat(300) + ".pdf")
        assertEquals(phone.repeat(116) + ".pdf", short)
        assertEquals("a".repeat(120), shown("a".repeat(300)))
        // This is a sentence with a dot in it, not an ending.
        assertEquals(120, shown("a. " + "b".repeat(300)).length)
        assertEquals("a".repeat(120), shown("a".repeat(120)))
    }

    @Test
    fun aPhotoOfAnotherTypeGetsItsEnding() {
        assertEquals("IMG_1.jpg", withEnding("IMG_1.HEIC", "jpg"))
        assertEquals("IMG_1.jpg", withEnding("IMG_1", "jpg"))
        assertEquals("a".repeat(116) + ".jpg", withEnding("a".repeat(120), "jpg"))
    }
}

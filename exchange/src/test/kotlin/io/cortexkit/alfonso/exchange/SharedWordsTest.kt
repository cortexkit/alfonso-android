package io.cortexkit.alfonso.exchange

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class SharedWordsTest {
    /** `rust/phone-core/fixtures/shared-words.txt`. The core has to pass the same ones. */
    @Test
    fun `the sheet shows the words that the core will send`() {
        val cases = javaClass.getResource("/shared-words.txt")!!.readText().lines().filter { it.isNotEmpty() && !it.startsWith("#") }
        assertEquals("every case is read", 26, cases.size)
        for (case in cases) {
            val parts = case.split('\t').map(::unwritten)
            val words = SharedWords(parts[0].takeIf { it != "-" }, parts.drop(3))
            assertEquals(case, parts[2], words.message(parts[1]))
            assertEquals(case, parts[2].isEmpty(), words.isEmpty && parts[1].isBlank())
        }
    }

    private fun unwritten(part: String) = Regex("""\\(?:u([0-9a-f]{4})|(.))""").replace(part) { found ->
        val (number, sign) = found.destructured
        if (number.isNotEmpty()) number.toInt(16).toChar().toString() else if (sign == "n") "\n" else sign
    }

    @Test
    fun `a link has its title, and the texts stand below it`() {
        val words = SharedWords("A page", listOf("A quote", "https://example.org/a", "A page"))
        assertEquals(SharedWords.Link("https://example.org/a", "A page"), words.link)
        assertEquals(listOf("A quote"), words.texts)
    }

    @Test
    fun `the length is that of the whole message, in signs`() {
        // Each of these has two places in a text of Kotlin.
        val long = SharedWords(null, listOf("\uD83E\uDD8A".repeat(99_995)))
        assertTrue(long.fits(""))
        assertTrue(long.fits(" abc "))
        assertFalse(long.fits("abcd"))
        val none = SharedWords(null, emptyList())
        assertTrue(none.fits("a".repeat(100_000)))
        assertFalse(none.fits("a".repeat(100_001)))
    }

    @Test
    fun `a link is shown with the computer that it really leads to`() {
        for ((address, host) in mapOf(
            "https://harbour.example/tides?at=mila@evil.example" to "harbour.example",
            "https://harbour.example@evil.example/tides" to "evil.example",
            "https://evil.example\\@harbour.example/" to "evil.example",
            "http://harbour.example:8080#top" to "harbour.example:8080",
        )) assertEquals(host, SharedWords(null, listOf(address)).link?.host)
    }
}

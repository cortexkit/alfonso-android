package io.cortexkit.alfonso.words

import org.junit.Assert.assertEquals
import org.junit.Test

class LinkWordsTest {
    @Test
    fun `the sentences match the shared crate's wording with its fields verbatim`() {
        assertEquals(
            "This link says ferry.harbour.example, but it leads to tickets.elsewhere.example.",
            Finished.text(LinkWords.saysButLeads("ferry.harbour.example", "tickets.elsewhere.example")),
        )
        assertEquals("Open tickets.elsewhere.example", Finished.text(LinkWords.open("tickets.elsewhere.example")))
        assertEquals(
            "This link says пример.рф (xn--e1afmkfd.xn--p1ai), but it leads to evil.example.",
            Finished.text(LinkWords.saysButLeads("пример.рф (xn--e1afmkfd.xn--p1ai)", "evil.example")),
        )
        assertEquals("Open this link?", Finished.all.getValue("link_open_title" to null))
    }
}

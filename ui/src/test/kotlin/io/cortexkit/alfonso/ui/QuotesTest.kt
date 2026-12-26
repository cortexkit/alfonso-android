package io.cortexkit.alfonso.ui

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** Where the quotes in a text are, and where the cursor can stand beside them. */
class QuotesTest {
    private fun passages(text: String) = quotesIn(text).map { passageOf(text, it) }
    private fun put(text: String, passage: String) = quoting(text, passage)?.let { text.take(it.from) + it.rest }

    @Test
    fun `a quote ends with the first line that has no sign`() {
        assertEquals(listOf("one\n\ntwo"), passages("> one\n>\n> two\nthree"))
        assertEquals(listOf("one", "two"), passages("> one\n\n>two"))
        assertEquals(listOf("one"), passages("a > b\n> one"))
        assertEquals(emptyList<String>(), passages("a > b"))
        assertEquals("only the sign", emptyList<String>(), passages(">\n> "))
        assertEquals(emptyList<String>(), passages(""))
        assertEquals(listOf(QuoteIn(2, 7)), quotesIn("a\n> one"))
    }

    @Test
    fun `a passage goes behind what is there, with a line for the answer`() {
        assertEquals("> one\n\n", put("", "one"))
        assertEquals("Hello\n\n> one\n\n", put("Hello", "one"))
        assertEquals("the empty lines at the end are enough", "Hello\n\n> one\n\n", put("Hello\n\n", "one"))
        assertEquals("the quote before keeps a line of its own", "> one\n\n\n\n> two\n\n", put("> one\n\n", "two"))
        assertNull("twice", put("> one\n\nYes", " one\n"))
        assertNull(put("Hello", " \n"))
        val long = put("", "🦊".repeat(2_001))!!
        assertEquals("> " + "🦊".repeat(2_000) + "…\n\n", long)
    }

    @Test
    fun `a card takes one of the empty lines on each side`() {
        val text = "Ah\n\n> one\n\nYes"
        assertEquals(listOf(QuoteCard(4, 9, 3, 10)), cardsIn(text, null))
        assertEquals("while it's typed it's no card", emptyList<QuoteCard>(), cardsIn(text, 9))
        assertEquals(listOf(QuoteCard(0, 5, 0, 6), QuoteCard(7, 12, 7, 12)), cardsIn("> one\n\n> two", null))
        assertEquals("room for an answer between them", listOf(QuoteCard(0, 5, 0, 6), QuoteCard(9, 14, 8, 15)), cardsIn("> one\n\n\n\n> two\n\n", null))
    }

    @Test
    fun `the field shows three signs in the place of a card`() {
        val cards = cardsIn("Ah\n\n> one\n\nYes", null)
        assertEquals(listOf(0, 3, 3, 6, 7, 10), listOf(0, 3, 4, 10, 11, 14).map(cards::shown))
    }

    @Test
    fun `the cursor jumps over a card`() {
        val text = "Ah\n\n> one\n\nYes"
        val cards = cardsIn(text, null)
        assertEquals(11, cards.beside(3, isForward = true, text.length))
        assertEquals(2, cards.beside(10, isForward = false, text.length))
        assertEquals(1, cards.beside(1, isForward = true, text.length))
        val first = "> one\n\nYes"
        assertEquals("before the first card there's room to write", 0, cardsIn(first, null).beside(6, isForward = false, first.length))
        assertEquals("nothing is below it yet", 5, cardsIn("> one", null).beside(3, isForward = true, 5))
        val two = "> one\n\n> two\n\nYes"
        assertEquals(14, cardsIn(two, null).beside(1, isForward = true, two.length))
    }
}

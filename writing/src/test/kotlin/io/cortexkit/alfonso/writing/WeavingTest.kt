package io.cortexkit.alfonso.writing

import kotlin.random.Random
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class WeavingTest {
    private fun assertWoven(base: String, mine: String, theirs: String, expected: String) {
        fun plain(text: String) = text.replace("|", "")
        val own = Woven(plain(mine), mine.indexOf('|').let { if (it < 0) mine.length else it })
        val wanted = Woven(plain(expected), expected.indexOf('|'))
        assertEquals("$base: $mine and $theirs", wanted, woven(base, own, theirs, null))
    }

    @Test
    fun `the changes of both stand in the text, and the cursor stays at its letter`() {
        assertWoven("See you", "See you|", "See you at the harbour", "See you at the harbour|")
        assertWoven("See you", "See you, Ada|", "Hello. See you", "Hello. See you, Ada|")
        assertWoven("See you", "Oh! |See you", "See you at the harbour", "Oh! |See you at the harbour")
        assertWoven("See you", "Oh! See you|", "See you at the harbour", "Oh! See you| at the harbour")
        assertWoven("one two three", "one two| three!", "one 2 two three", "one 2 two| three!")
    }

    @Test
    fun `where both were at the same place the typed words stand below`() {
        assertWoven("", "Also the ramp|", "The sign is fine.", "The sign is fine.\n\nAlso the ramp|")
        assertWoven("Yes", "Yes please|", "Yes, and the map", "Yes, and the map\n\n please|")
    }

    @Test
    fun `when nobody has typed, the core says where the cursor goes`() {
        assertEquals(Woven("Say hello now", 9), woven("Say now", Woven("Say now", 3), "Say hello now", 9))
        assertEquals(Woven("Say hello now", 13), woven("Say now", Woven("Say now", 3), "Say hello now", null))
    }

    /** What the person types is made of digits here, and what the core puts in of capital letters. So both can be found again. */
    @Test
    fun `whatever both do, nothing that either has written is missing`() {
        val chance = Random(7)
        val signs = listOf("a", "b", " ", "é", "🦊", "👩‍🔧", "\n", "م")
        fun text(from: List<String>, most: Int) = (0 until chance.nextInt(most)).joinToString("") { from.random(chance) }
        fun changed(base: String, with: List<String>): String {
            // Between whole signs, as a field and the core do it.
            val places = (0..base.length).filter { it == base.length || !base[it].isLowSurrogate() }
            val from = places.random(chance)
            val to = places.filter { it in from..from + 3 }.random(chance)
            return base.substring(0, from) + with.random(chance) + text(with, 4) + base.substring(to)
        }
        repeat(20_000) {
            val base = text(signs, 8)
            val mine = changed(base, listOf("1", "2", "3", "🐟"))
            val theirs = changed(base, listOf("X", "Y", "Z", "🐦"))
            val both = woven(base, Woven(mine, chance.nextInt(mine.length + 1)), theirs, null)
            val said = "“$base”, “$mine”, “$theirs” became “${both.text}”"
            fun only(text: String, signs: String) = text.codePoints().toArray().filter { signs.codePoints().anyMatch { one -> one == it } }
            assertEquals(said, only(mine, "123🐟"), only(both.text, "123🐟"))
            assertEquals(said, only(theirs, "XYZ🐦"), only(both.text, "XYZ🐦"))
            assertTrue(said, both.cursor in 0..both.text.length)
            for ((at, one) in both.text.withIndex()) {
                if (one.isHighSurrogate()) assertTrue(said, both.text.getOrNull(at + 1)?.isLowSurrogate() == true)
                if (one.isLowSurrogate()) assertTrue(said, both.text.getOrNull(at - 1)?.isHighSurrogate() == true)
            }
        }
    }
}

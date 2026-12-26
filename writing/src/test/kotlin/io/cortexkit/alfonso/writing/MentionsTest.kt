package io.cortexkit.alfonso.writing

import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.NameIn
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class MentionsTest {
    private val people = listOf("Juniper", "June", "Moss", "Tally", "Jo", "Jorge", "Jule", "juna").map { Mentioned(it, FaceOf(null), null) }

    private fun letters(text: String) = text.indexOf('|').let { typingAt(text.replace("|", ""), it)?.letters }

    @Test
    fun `a name begins with an at that stands alone`() {
        assertEquals("", letters("@|"))
        assertEquals("Ju", letters("Ask @Ju|"))
        assertEquals("Ju", letters("(@Ju|"))
        assertEquals("up to the cursor", "J", letters("Ask @J|uniper"))
        assertNull("an address", letters("ada@har|"))
        assertNull("behind the name", letters("@Juniper |"))
        assertNull(letters("Juniper|"))
        assertNull(letters("|"))
    }

    @Test
    fun `at most four, by the alphabet, whatever the letters are`() {
        assertEquals(listOf("Jule", "juna", "June", "Juniper"), fitting(people, "ju").map { it.name })
        assertEquals(4, fitting(people, "").size)
        assertEquals(emptyList<String>(), fitting(people, "x").map { it.name })
    }

    @Test
    fun `everybody in a room comes behind its members, and only for letters that fit`() {
        assertEquals(listOf("June", "Juniper", "Moss", "all"), fitting(inRoom, "").map { it.name })
        assertEquals(listOf("all"), fitting(inRoom, "A").map { it.name })
        assertEquals(emptyList<Any>(), fitting(inRoom, "x"))
        assertEquals("a pill without a face", listOf(NameIn(0, 4, null)), NamesOf { inRoom }.of("@all the exhibit is open"))
    }

    @Test
    fun `whole names are found, wherever they stand`() {
        fun found(text: String) = NamesOf { people }.of(text).map { text.substring(it.from, it.to) }
        assertEquals(listOf("@Juniper", "@Moss"), found("@Juniper, ask @Moss."))
        assertEquals("the longer one", listOf("@Jorge"), found("@Jorge"))
        assertEquals("typed further, so it's no name any more", emptyList<String>(), found("@Junipers"))
        assertEquals("written as the Fonso is called", emptyList<String>(), found("@juniper"))
        assertEquals(emptyList<String>(), found("ada@Moss @ @@"))
        assertEquals(listOf("@Moss"), found("👩‍🔧@Moss"))
    }
}

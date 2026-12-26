package io.cortexkit.alfonso.words

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

/** `strings.xml` and `from-the-iphone.json` say the same, in both directions. */
class ListTest {
    private class Entry(val key: String, val quantity: String?, val file: String?, val iphone: String?, val same: Boolean, val why: String?)

    private val list: List<Entry> = File(System.getProperty("alfonso.list")!!).readLines().filter { it.trimStart().startsWith("{") }.map { line ->
        val values = VALUE.findAll(line).associate { it.groupValues[1] to it.groupValues[2] }
        fun text(name: String) = values[name]?.takeIf { it != "null" }?.removeSurrounding("\"")?.replace("\\\"", "\"")?.replace("\\\\", "\\")
        Entry(text("key")!!, text("quantity"), text("file"), text("iphone"), values.getValue("same").toBooleanStrict(), text("why"))
    }

    @Test
    fun `every sentence is in the list, and everything in the list is a sentence`() {
        assertTrue("the list is empty", list.size > 500)
        assertEquals(Finished.all.keys, list.map { it.key to it.quantity }.toSet())
        assertEquals("one is there twice", list.size, list.distinctBy { it.key to it.quantity }.size)
    }

    @Test
    fun `same is said where both are the same, and everywhere else there is a reason`() {
        for (entry in list) {
            val ours = Finished.all.getValue(entry.key to entry.quantity)
            assertEquals("${entry.key}: a sentence of the iPhone is in one of its files", entry.file == null, entry.iphone == null)
            assertEquals(entry.key, entry.iphone != null && places(ours, OUR_PLACE) == places(entry.iphone, ITS_PLACE), entry.same)
            assertEquals("${entry.key}: a reason is there where they differ", entry.same, entry.why == null)
        }
    }

    @Test
    fun `no sentence has a word that we don't use`() {
        for ((key, text) in Finished.all) {
            assertFalse("$key: $text", Finished.FORBIDDEN.containsMatchIn(OUR_PLACE.replace(text, "…")))
            assertEquals("$key begins or ends with a space", text.trim(), text)
        }
    }

    /**
     * The sentence with its places numbered in the order in which they come, because each side has names of its own for them. The iPhone
     * has both forms of the apostrophe, and we have only the typographic one, so that isn't a difference.
     */
    private fun places(text: String, place: Regex): String {
        val seen = ArrayList<String>()
        return place.replace(text.replace('\'', '’')) {
            val name = it.groupValues[1]
            if (name !in seen) seen += name
            "<${seen.indexOf(name)}>"
        }
    }

    private companion object {
        val VALUE = Regex(""""(\w+)": ("(?:[^"\\]|\\.)*"|null|true|false)""")
        val OUR_PLACE = Regex("""%(\d+)\$[sd]""")
        val ITS_PLACE = Regex("""\{(\w+)\}""")
    }
}

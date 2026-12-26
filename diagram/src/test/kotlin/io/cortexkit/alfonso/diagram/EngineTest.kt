package io.cortexkit.alfonso.diagram

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** The real library in an ordinary Java program: that both sides have the same names, types and bytes. */
class EngineTest {
    private val source = "flowchart TD\n A[\"Boat 🚢 & Tür\"] --> B[see `main.rs` first]"

    private fun draw(source: String, longest: Long = 60_000, words: Words = MadeUpWords) =
        NativeDiagrams.draw(source.toByteArray(), 346f, false, longest, words)?.let(::diagramOf)

    @Test
    fun `a diagram comes over with all that's in it`() {
        val diagram = draw(source)!!
        assertEquals(listOf("Boat 🚢 & Tür", "see main.rs first"), diagram.words)
        val pieces = diagram.items.filterIsInstance<Item.Line>().last().pieces
        assertEquals(listOf("see ", "main.rs", " first"), pieces.map { it.text })
        assertEquals(listOf(false, true, false), pieces.map { it.face.isCode })
        assertEquals(listOf(0f, 26f, 26f + 42f), pieces.map { it.x })
        val shapes = diagram.items.filterIsInstance<Item.Shape>()
        assertTrue(shapes.any { it.fill != 0 } && shapes.any { it.color != 0 && it.ends == Ends.ROUND && it.corners == Ends.ROUND })
        assertTrue(shapes.any { shape -> shape.contours.any { it.isClosed } } && shapes.any { shape -> shape.contours.any { !it.isClosed } })
        assertTrue(diagram.width in 100f..346f && diagram.height > 80f)
    }

    @Test
    fun `the words are measured on the thread that draws, with all that Rust knows of them`() {
        val asked = mutableListOf<String>()
        val threads = mutableSetOf<Thread>()
        draw("classDiagram\nclass Boat {\n<<interface>>\n+sail()\n}") { text, size, weight, isSlanted, isCode ->
            asked += "$text $size $weight $isSlanted $isCode"
            threads += Thread.currentThread()
            MadeUpWords.measure(text, size, weight, isSlanted, isCode)
        }
        assertEquals(setOf(Thread.currentThread()), threads)
        assertTrue("$asked", "Boat 13.0 600 false false" in asked)
        assertTrue("$asked", "«interface» 11.0 400 true false" in asked)
    }

    @Test
    fun `whatever goes wrong in Kotlin is no diagram, and the next one is drawn`() {
        val wrong = listOf(
            Words { _, _, _, _, _ -> null },
            Words { _, _, _, _, _ -> throw IllegalStateException("on purpose") },
            Words { _, _, _, _, _ -> throw StackOverflowError() },
            Words { _, _, _, _, _ -> FloatArray(0) },
            Words { _, _, _, _, _ -> floatArrayOf(9f, 3f, 1f) },
            Words { text, _, _, _, _ -> floatArrayOf(9f, 3f, text.length + 1f, 5f, 5f) },
            Words { text, _, _, _, _ -> floatArrayOf(9f, 3f, text.length.toFloat(), Float.NaN, 5f) },
        )
        for (words in wrong) {
            assertNull(draw(source, words = words))
            assertNotNull(draw(source))
        }
    }

    @Test
    fun `what can't be drawn is null`() {
        for (source in listOf("", "a poem", "flowchart", "flowchart TD\nA" + "-".repeat(20_000))) assertNull(source.take(20), draw(source))
        assertNull(NativeDiagrams.draw(byteArrayOf(-1, -2), 346f, false, 60_000, MadeUpWords))
        assertNull(NativeDiagrams.draw(source.toByteArray(), Float.NaN, false, 60_000, MadeUpWords))
    }

    @Test
    fun `a layout without any time left asks nobody and draws nothing`() {
        var asked = 0
        val words = Words { text, size, weight, isSlanted, isCode ->
            asked++
            MadeUpWords.measure(text, size, weight, isSlanted, isCode)
        }
        for (longest in listOf(0L, -1L, Long.MIN_VALUE)) assertNull(draw(source, longest, words))
        assertEquals(0, asked)
        assertNotNull(draw(source, Long.MAX_VALUE, words))
    }

    /** Android allows a function of Rust only so many objects at once, and Java warns about them. */
    @Test
    fun `a large diagram with hundreds of words comes over`() {
        val source = "flowchart LR\n" + (0 until 12).joinToString("\n") { row -> (0 until 14).joinToString(" --> ") { "n${row}_$it[Boat $row $it]" } }
        val diagram = draw(source)
        assertNotNull(diagram)
        assertEquals(12 * 14, diagram!!.words.size)
        assertFalse(diagram.words.any { it.isEmpty() })
    }

    @Test
    fun `the whole way from a source to a kept drawing`() {
        val diagrams = Diagrams({ NativeDiagrams }, { MadeUpWords }, 60_000)
        val drawn = diagrams.drawReply(listOf(source, "a poem", "pie\n\"Boats\" : 3"), 346f, true)
        assertEquals(listOf(true, false, true), drawn.map { it != null })
        assertEquals(drawn[0], diagrams.kept(source, 346f, true))
    }
}

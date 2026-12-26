package io.cortexkit.alfonso.diagram

import java.nio.ByteBuffer
import java.nio.ByteOrder
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

/** That Rust writes exactly this is shown in [EngineTest]. */
class BytesTest {
    private fun bytes(write: ByteBuffer.() -> Unit): ByteArray {
        val buffer = ByteBuffer.allocate(1024).order(ByteOrder.LITTLE_ENDIAN).apply(write)
        return buffer.array().copyOf(buffer.position())
    }

    private val whole = bytes {
        putFloat(100f).putFloat(50f).putInt(2)
        put(0).putInt(0x80FF0000.toInt()).putInt(-1).putFloat(1.5f).put(1).put(2).putInt(2)
        put(1).putInt(2).putFloat(1f).putFloat(2f).putFloat(3f).putFloat(4f)
        put(0).putInt(1).putFloat(5f).putFloat(6f)
        val words = "Tür 🚢".toByteArray()
        put(1).putFloat(7f).putFloat(8f).putFloat(0.5f).putInt(-2).put(1).putInt(1)
        putFloat(9f).putFloat(13f).putInt(600).put(1).put(0).putInt(words.size).put(words)
    }

    @Test
    fun `everything is read`() {
        val diagram = diagramOf(whole)
        assertEquals(100f to 50f, diagram.width to diagram.height)
        val shape = diagram.items[0] as Item.Shape
        assertEquals(listOf(0x80FF0000.toInt(), -1, 1.5f), listOf(shape.fill, shape.color, shape.width))
        assertEquals(Ends.ROUND to Ends.SQUARE, shape.ends to shape.corners)
        assertEquals(listOf(true, false), shape.contours.map { it.isClosed })
        assertArrayEquals(floatArrayOf(1f, 2f, 3f, 4f), shape.contours[0].points, 0f)
        assertArrayEquals(floatArrayOf(5f, 6f), shape.contours[1].points, 0f)
        val line = diagram.items[1] as Item.Line
        assertEquals(listOf(7f, 8f, 0.5f, -2, true), listOf(line.x, line.y, line.scale, line.color, line.goesOn))
        assertEquals(9f, line.pieces.single().x)
        assertEquals("Tür 🚢", line.pieces.single().text)
        assertEquals(Face(13f, 600, isSlanted = true, isCode = false), line.pieces.single().face)
    }

    @Test
    fun `wrong bytes are never half a diagram`() {
        for (end in whole.indices) assertThrows(RuntimeException::class.java) { diagramOf(whole.copyOf(end)) }
        assertThrows(RuntimeException::class.java) { diagramOf(whole + 0) }
        val many = bytes { putFloat(1f).putFloat(1f).putInt(Int.MAX_VALUE) }
        assertThrows(IllegalStateException::class.java) { diagramOf(many) }
        val negative = bytes { putFloat(1f).putFloat(1f).putInt(-1) }
        assertThrows(IllegalStateException::class.java) { diagramOf(negative) }
    }

    @Test
    fun `a label of several lines is read aloud as one`() {
        fun line(text: String, goesOn: Boolean) = Item.Line(0f, 0f, 1f, -1, goesOn, listOf(Piece(0f, Face(13f, 400, false, false), text)))
        val items = listOf(line("Boat", false), line("A place in", false), line("the harbour", true), line("Done", false))
        assertEquals(listOf("Boat", "A place in the harbour", "Done"), Diagram(1f, 1f, items).words)
        assertTrue(Diagram(1f, 1f, emptyList()).words.isEmpty())
    }
}

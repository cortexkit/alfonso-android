package io.cortexkit.alfonso.diagram

import org.junit.Assert.assertArrayEquals
import org.junit.Test

class AnswerTest {
    private fun answer(text: String, widths: FloatArray, vararg places: Int): FloatArray {
        val next = places.iterator()
        return answer(text, widths, 9f, 3f) { if (next.hasNext()) next.next() else null }
    }

    @Test
    fun `each place has its width with and without the spaces before it`() {
        val widths = floatArrayOf(5f, 5f, 2f, 2f, 7f)
        assertArrayEquals(floatArrayOf(9f, 3f, 4f, 14f, 10f, 5f, 21f, 21f), answer("ab  c", widths, 4, 5), 0f)
    }

    @Test
    fun `a letter of several units is counted once`() {
        // A ship and a letter with an accent of its own.
        val widths = floatArrayOf(12f, 0f, 6f, 0f)
        assertArrayEquals(floatArrayOf(9f, 3f, 2f, 12f, 12f, 4f, 18f, 18f), answer("🚢e\u0301", widths, 2, 4), 0f)
    }

    @Test
    fun `a text may have many places`() {
        val text = "a ".repeat(500)
        val answer = answer(text, FloatArray(text.length) { 1f }, *IntArray(500) { 2 * it + 2 })
        assertArrayEquals(floatArrayOf(1000f, 1000f, 999f), answer.copyOfRange(answer.size - 3, answer.size), 0f)
        assert(answer.size == 2 + 3 * 500)
    }
}

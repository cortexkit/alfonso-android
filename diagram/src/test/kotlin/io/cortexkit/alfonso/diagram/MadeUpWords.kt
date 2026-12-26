package io.cortexkit.alfonso.diagram

/** Every letter is half as wide as it's high, and a line may break behind a space. */
internal object MadeUpWords : Words {
    override fun measure(text: String, size: Float, weight: Int, isSlanted: Boolean, isCode: Boolean): FloatArray {
        val places = text.indices.filter { text[it] == ' ' && it + 1 < text.length }.map { it + 1 } + text.length
        val next = places.iterator()
        return answer(text, FloatArray(text.length) { size / 2 }, size, size / 4) { if (next.hasNext()) next.next() else null }
    }
}

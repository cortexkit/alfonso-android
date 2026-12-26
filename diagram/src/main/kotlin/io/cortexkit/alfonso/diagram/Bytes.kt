package io.cortexkit.alfonso.diagram

import java.nio.ByteBuffer
import java.nio.ByteOrder

/**
 * Reads what Rust writes. The order of the bytes stands in `diagram/rust/alfonso-diagram/src/bytes.rs`, and both sides are
 * built together. Wrong bytes would be a mistake of ours. They end as an exception, and the diagram stays code.
 */
internal fun diagramOf(bytes: ByteArray): Diagram {
    val from = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN)
    val diagram = Diagram(from.float, from.float, from.list { item() })
    check(!from.hasRemaining()) { "more bytes than a diagram has" }
    return diagram
}

private fun ByteBuffer.item(): Item = when (val kind = get().toInt()) {
    0 -> Item.Shape(int, int, float, ends(), ends(), list { contour() })
    1 -> Item.Line(float, float, float, int, flag(), list { piece() })
    else -> error("no thing of a diagram has the number $kind")
}

private fun ByteBuffer.contour(): Contour {
    val isClosed = flag()
    val points = FloatArray(count(8) * 2)
    asFloatBuffer().get(points)
    position(position() + points.size * 4)
    return Contour(points, isClosed)
}

private fun ByteBuffer.piece(): Piece {
    val x = float
    val face = Face(float, int, flag(), flag())
    val text = ByteArray(count(1)).also(::get)
    return Piece(x, face, String(text, Charsets.UTF_8))
}

private fun ByteBuffer.flag() = get().toInt() != 0

private fun ByteBuffer.ends() = Ends.entries[get().toInt()]

/** Every thing takes at least [size] bytes. So a wrong number can't ask for more memory than there are bytes. */
private fun ByteBuffer.count(size: Int): Int {
    val count = int
    check(count in 0..remaining() / size) { "a wrong number of things in a diagram" }
    return count
}

private inline fun <T> ByteBuffer.list(thing: ByteBuffer.() -> T): List<T> = List(count(1)) { thing() }

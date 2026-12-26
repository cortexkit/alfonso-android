package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.Arrived
import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.Command
import io.cortexkit.alfonso.bridge.Opening
import io.cortexkit.alfonso.bridge.Signal
import io.cortexkit.alfonso.bridge.View
import java.nio.ByteBuffer
import io.cortexkit.alfonso.bridge.flat.Blob as FlatBlob

internal fun Opening.write(): ByteArray = written { opening(this@write) }
internal fun Command.write(): ByteArray = written { command(this@write) }
internal fun Signal.write(): ByteArray = written { signal(this@write) }
internal fun View.write(): ByteArray = written { view(this@write) }
internal fun Arrived.write(): ByteArray = written { arrived(this@write) }

/**
 * Writes one thing, and wipes the memory it was written in: some of it is a key, or what the person has written. Nothing of it stays
 * but the array that is returned, and whoever has sent that wipes it.
 */
private inline fun written(root: UpWriter.() -> Int): ByteArray {
    val to = FlatBufferBuilder(SMALL, Wiping)
    to.finish(UpWriter(to).root())
    val bytes = to.sizedByteArray()
    Wiping.releaseByteBuffer(to.dataBuffer())
    return bytes
}

/** Enough for nearly everything. A longer text makes the buffer grow, and then the old one is wiped. */
private const val SMALL = 512

private object Wiping : FlatBufferBuilder.ByteBufferFactory() {
    override fun newByteBuffer(capacity: Int): ByteBuffer = FlatBufferBuilder.HeapByteBufferFactory.INSTANCE.newByteBuffer(capacity)
    override fun releaseByteBuffer(buffer: ByteBuffer) = buffer.array().fill(0)
}

/** What the generated [UpWriter] needs. Every function returns the place of what it has written, and 0 is no place. */
internal abstract class Writing(protected val to: FlatBufferBuilder) {
    /** Half of a surrogate pair, as it's left when somebody cuts a name in the middle, becomes a question mark. */
    protected fun text(text: String): Int = to.createString(ByteBuffer.wrap(text.toByteArray()))

    protected fun bytes(bytes: Bytes): Int = to.createByteVector(bytes.array)

    /** Bytes as an item of a list. */
    protected fun blob(bytes: Bytes): Int = FlatBlob.createBlob(to, bytes(bytes))

    /** A list of things that lie apart. An empty one is left out, unless that would mean something else. */
    protected inline fun <T> places(items: Collection<T>, evenIfEmpty: Boolean = false, write: (T) -> Int): Int {
        if (items.isEmpty() && !evenIfEmpty) return 0
        val places = IntArray(items.size)
        items.forEachIndexed { at, item -> places[at] = write(item) }
        to.startVector(Int.SIZE_BYTES, places.size, Int.SIZE_BYTES)
        for (at in places.indices.reversed()) to.addOffset(places[at])
        return to.endVector()
    }

    /** For lists of `u32`, which has four bytes. Kotlin holds them as `Long`, because the larger ones wouldn't fit into its `Int`. */
    protected fun smallNumbers(items: Collection<Long>, evenIfEmpty: Boolean = false): Int {
        if (items.isEmpty() && !evenIfEmpty) return 0
        to.startVector(Int.SIZE_BYTES, items.size, Int.SIZE_BYTES)
        for (item in items.reversed()) to.addInt(item.toInt())
        return to.endVector()
    }

    protected fun numbers(items: Collection<Long>, evenIfEmpty: Boolean = false): Int {
        if (items.isEmpty() && !evenIfEmpty) return 0
        to.startVector(Long.SIZE_BYTES, items.size, Long.SIZE_BYTES)
        for (item in items.reversed()) to.addLong(item)
        return to.endVector()
    }

    protected fun smallFractions(items: Collection<Float>, evenIfEmpty: Boolean = false): Int {
        if (items.isEmpty() && !evenIfEmpty) return 0
        to.startVector(Float.SIZE_BYTES, items.size, Float.SIZE_BYTES)
        for (item in items.reversed()) to.addFloat(item)
        return to.endVector()
    }

    protected fun fractions(items: Collection<Double>, evenIfEmpty: Boolean = false): Int {
        if (items.isEmpty() && !evenIfEmpty) return 0
        to.startVector(Double.SIZE_BYTES, items.size, Double.SIZE_BYTES)
        for (item in items.reversed()) to.addDouble(item)
        return to.endVector()
    }

    protected fun yesOrNo(items: Collection<Boolean>, evenIfEmpty: Boolean = false): Int {
        if (items.isEmpty() && !evenIfEmpty) return 0
        to.startVector(1, items.size, 1)
        for (item in items.reversed()) to.addBoolean(item)
        return to.endVector()
    }

    /** A list of words, each by its place in its type. */
    protected inline fun <T> ordinals(items: Collection<T>, evenIfEmpty: Boolean = false, number: (T) -> Int): Int {
        if (items.isEmpty() && !evenIfEmpty) return 0
        val numbers = ByteArray(items.size)
        items.forEachIndexed { at, item -> numbers[at] = number(item).toByte() }
        return to.createByteVector(numbers)
    }

    /** The library leaves out a zero, and then nobody could tell it from a number that isn't there. */
    protected inline fun present(add: () -> Unit) {
        to.forceDefaults(true)
        add()
        to.forceDefaults(false)
    }
}

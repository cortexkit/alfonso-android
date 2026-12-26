package io.cortexkit.alfonso.bridge

// What Rust has built in and Kotlin doesn't. Everything else that crosses is generated, see `scripts/mirror.sh`.

/**
 * Bytes, compared by what they are. The text says only how many there are, because they can be a key.
 *
 * The array isn't copied. Whoever changes it changes this.
 */
class Bytes(val array: ByteArray) {
    /** Leaves nothing of a key in memory. */
    fun wipe() = array.fill(0)

    override fun equals(other: Any?) = other is Bytes && array.contentEquals(other.array)
    override fun hashCode() = array.contentHashCode()
    override fun toString() = "${array.size} bytes"
}

/** Leaves nothing of them in memory. To be said as soon as they were used. */
fun WipedBytes.wipe() = bytes.wipe()

/** The page of the words goes. Nothing of them stays in memory but the texts that [list] has made. */
fun RecoveryWords.wipe() = bytes.wipe()

/**
 * The 24 words in their order, to be drawn. Android draws only texts, and a text can't be wiped. So make them once, for the page that shows
 * them, and keep them nowhere else.
 */
fun RecoveryWords.list(): List<String> = String(bytes.array, Charsets.UTF_8).split(' ')

/** A color without transparency, as `0xRRGGBB`. */
@JvmInline
value class Rgb(val number: Int)

/** Whether something can be done, and if not, why. */
sealed interface Allowed<out E> {
    data object Yes : Allowed<Nothing>
    data class No<E>(val why: E) : Allowed<E>
}

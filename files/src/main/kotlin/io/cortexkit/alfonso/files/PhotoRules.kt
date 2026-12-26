package io.cortexkit.alfonso.files

import kotlin.math.roundToInt

/** The longest side of a photo that any phone makes. */
private const val LONGEST_SIDE = 4096

/** The same for a phone with little memory. No AI model looks at a picture more finely today. */
private const val LONGEST_SIDE_WITH_LITTLE_MEMORY = 2560

/**
 * A phone sold with 4 GB tells apps of 3.5 or more, because Android keeps a part for itself. One sold with 3 GB
 * tells of less than 3. This lies in between.
 */
private const val LITTLE_MEMORY = 3_250L * 1024 * 1024

/** How often a photo that has too many bytes is made smaller by a fifth. */
private const val SMALLER = 5

internal data class Sides(val width: Int, val height: Int) {
    val longest get() = maxOf(width, height)

    /** The same shape with a longest side of at most [most]. Never larger than it was. */
    fun within(most: Int): Sides {
        if (longest <= most) return this
        val share = most / longest.toDouble()
        return Sides((width * share).roundToInt().coerceAtLeast(1), (height * share).roundToInt().coerceAtLeast(1))
    }
}

/** The longest side for a photo on a phone with so many bytes of memory, when the chat takes up to [asked]. `drawing/` asks, too. */
fun longestSide(asked: Int, memory: Long): Int =
    minOf(asked, if (memory < LITTLE_MEMORY) LONGEST_SIDE_WITH_LITTLE_MEMORY else LONGEST_SIDE)

/** A photo in the memory, in the size it was asked for. */
internal interface Painted : AutoCloseable {
    val sides: Sides

    /** Whether some of its points may be transparent. */
    val seesThrough: Boolean

    /**
     * Writes it as a file of this type, if that takes at most [mostBytes], and returns the number of bytes.
     * Otherwise null, and what was begun is gone. A second one replaces the first one of the same type.
     */
    fun write(type: String, mostBytes: Long): Long?

    /** Puts white below what is transparent. A JPEG knows no transparency and would show black there. */
    fun layOnWhite()
}

/** Which of the written files is the photo. */
internal data class Made(val type: String, val sides: Sides)

/** The photo is still too large after it was made smaller five times. */
internal class StillTooLargeException : Exception()

/**
 * Makes a photo anew in the best size that fits.
 *
 * It becomes a JPEG, or a PNG when that isn't larger than one and a half times the JPEG. That is so for pictures of
 * a screen, whose letters a JPEG makes dirty. Only the types in [types] count.
 *
 * @param longest the longest side it may have.
 * @param paint makes the photo in the memory, at most with this longest side, and never larger than it is.
 * @throws OutOfMemoryError when it doesn't fit into the memory at half the size either.
 */
internal fun makePhoto(longest: Int, mostBytes: Long, types: Set<String>, paint: (longestSide: Int) -> Painted): Made {
    var side = longest
    var triedHalf = false
    var smaller = 0
    while (true) {
        val painted = try {
            paint(side)
        } catch (e: OutOfMemoryError) {
            if (triedHalf) throw e
            triedHalf = true
            side = (side / 2).coerceAtLeast(1)
            continue
        }
        val sides = painted.use {
            it.writeBest(mostBytes, types)?.let { type -> return Made(type, it.sides) }
            it.sides
        }
        if (smaller++ == SMALLER) throw StillTooLargeException()
        side = (sides.longest * 4 / 5).coerceAtLeast(1)
    }
}

/** Returns the type of the better file, or null when neither is small enough. */
private fun Painted.writeBest(mostBytes: Long, types: Set<String>): String? {
    if (seesThrough) {
        // The PNG first: for the JPEG, the transparent parts become white, and there is only one copy in the memory.
        val png = if (PNG in types) write(PNG, mostBytes) else null
        if (JPEG !in types) return PNG.takeIf { png != null }
        layOnWhite()
        val jpeg = write(JPEG, mostBytes)
        return if (png != null && (jpeg == null || png <= jpeg * 3 / 2)) PNG else JPEG.takeIf { jpeg != null }
    }
    val jpeg = if (JPEG in types) write(JPEG, mostBytes) else null
    // For a photo, a PNG would become five times as large. The limit ends it early, which saves most of the time.
    val mostForPng = if (jpeg == null) mostBytes else minOf(mostBytes, jpeg * 3 / 2)
    return if (PNG in types && write(PNG, mostForPng) != null) PNG else JPEG.takeIf { jpeg != null }
}

package io.cortexkit.alfonso.written

import android.icu.text.BreakIterator

/**
 * A place between two letters of a text.
 *
 * It names the block by its number, so it stays where it is when the text grows behind it or a block above gets its colors.
 *
 * @property text which of the block's texts, in reading order.
 * @property letter so many units of UTF-16 of it stand before the place.
 */
data class Spot(val block: Long, val text: Int, val letter: Int) : Comparable<Spot> {
    override fun compareTo(other: Spot) = compareValuesBy(this, other, Spot::block, Spot::text, Spot::letter)
}

/**
 * A text in which words can be marked: usually a [Laid]. A file with very many lines, of which only a few are measured, can be one, too. The places in it are
 * those of a [Spot], whatever its blocks are.
 */
interface Markable {
    /** The words of this text of a block. Null when there's no such text, or not any more. */
    fun text(block: Long, text: Int): String?

    /** The block as it's drawn. Null when it's far from the screen. */
    fun drawn(block: Long): Drawn?

    /** Before the first letter, and behind the last one. Null when there are none. */
    fun first(): Spot?
    fun last(): Spot?

    /** What is copied when this part is marked. */
    fun words(from: Spot, to: Spot): String

    /** Whether the bar has "Share". */
    val canBeShared: Boolean get() = true
}

/**
 * The words that a person has marked, over all blocks of one text. For the main thread.
 *
 * It only knows letters. Where they stand on the screen is asked of the [Markable].
 *
 * @property color behind the marked words. Android's own, from the theme.
 */
class Marking(var color: Int = 0x553F6F9F) {
    /** The text in which something can be marked. When it has changed, [follows] says so. */
    var text: Markable? = null
        private set

    var from: Spot? = null
        private set
    var to: Spot? = null
        private set
    val isThere: Boolean get() = from != null

    /** Hears that something else is marked now. */
    val hear = ArrayList<() -> Unit>()

    /** The words that the long press has marked. They stay marked while the finger goes on. */
    private var first: Pair<Spot, Spot>? = null

    fun follows(text: Markable) {
        if (this.text === text) return
        this.text = text
        val from = from ?: return
        // When a block with an end is gone, or that end of the text, nobody knows what the person meant.
        if (!isIn(text, from) || !isIn(text, to!!)) clear()
    }

    private fun isIn(text: Markable, spot: Spot): Boolean = spot.letter <= (text.text(spot.block, spot.text) ?: return false).length

    fun clear() {
        if (!isThere) return
        from = null
        to = null
        first = null
        changed()
    }

    private fun changed() = hear.toList().forEach { it() }

    private fun mark(from: Spot, to: Spot) {
        if (from >= to || this.from == from && this.to == to) return
        this.from = from
        this.to = to
        changed()
    }

    /** A long press: marks the word at this place. False when there's none. */
    fun begin(at: Spot): Boolean {
        val (from, to) = wordAt(at) ?: return false
        first = from to to
        this.from = null
        mark(from, to)
        return true
    }

    /** The finger that has pressed goes on: from the first word up to the one below it now. */
    fun reaches(at: Spot) {
        val (from, to) = first ?: return
        val word = wordAt(at) ?: return
        mark(minOf(from, word.first), maxOf(to, word.second))
    }

    /** One end follows a handle, letter by letter. It can't pass the other one. */
    fun moves(isEnd: Boolean, at: Spot) {
        val from = from ?: return
        val to = to ?: return
        first = null
        val text = textOf(at) ?: return
        val spot = at.copy(letter = whole(at, text, isEnd))
        if (isEnd) {
            if (spot > from) mark(from, spot)
        } else if (spot < to) mark(spot, to)
    }

    fun all() {
        val from = text?.first() ?: return
        val to = text?.last() ?: return
        first = null
        mark(from, to)
    }

    /** What "Copy" and "Share" take: the words as they are seen. */
    fun words(): String {
        val from = from ?: return ""
        val to = to ?: return ""
        return text?.words(from, to).orEmpty()
    }

    private fun textOf(spot: Spot): String? = text?.text(spot.block, spot.text)

    /** The word at this place. Between two words it's the one before. */
    private fun wordAt(at: Spot): Pair<Spot, Spot>? {
        val text = textOf(at) ?: return null
        if (text.isBlank()) return null
        val letter = at.letter.coerceIn(0, text.length - 1)
        // Only as much of the text as a word can have around it: the longest ones here have 65,536 letters.
        val begin = maxOf(0, letter - AROUND)
        val part = text.substring(begin, minOf(text.length, letter + AROUND))
        val breaks = BreakIterator.getWordInstance().apply { setText(part) }
        var end = breaks.following(letter - begin).let { if (it == BreakIterator.DONE) part.length else it }
        var start = breaks.preceding(end).coerceAtLeast(0)
        while (start > 0 && part.substring(start, end).isBlank()) {
            end = start
            start = breaks.preceding(end).coerceAtLeast(0)
        }
        while (end < part.length && part.substring(start, end).isBlank()) {
            start = end
            end = breaks.following(start).let { if (it == BreakIterator.DONE) part.length else it }
        }
        if (part.substring(start, end).isBlank()) return null
        return at.copy(letter = whole(at, text, false, begin + start)) to at.copy(letter = whole(at, text, true, begin + end))
    }

    /** Never half of an emoji, no letter without its accent, and a name or a badge only as a whole. */
    private fun whole(at: Spot, text: String, isEnd: Boolean, letter: Int = at.letter): Int {
        val drawn = this.text?.drawn(at.block)
        val lines = drawn?.texts?.firstOrNull { it.nth == at.text && letter > it.from && letter < it.until }
        val atom = lines?.lines?.cast?.widened?.firstOrNull { it.by !is Wide.Written && letter > lines.from + it.from && letter < lines.from + it.until }
        if (atom != null) return lines.from + if (isEnd) atom.until else atom.from
        if (letter <= 0 || letter >= text.length) return letter.coerceIn(0, text.length)
        val begin = maxOf(0, letter - AROUND)
        val signs = BreakIterator.getCharacterInstance().apply { setText(text.substring(begin, minOf(text.length, letter + AROUND))) }
        return when {
            signs.isBoundary(letter - begin) -> letter
            isEnd -> begin + signs.following(letter - begin)
            else -> begin + signs.preceding(letter - begin)
        }
    }

    private companion object {
        const val AROUND = 200
    }
}

package io.cortexkit.alfonso.written

import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.Written
import io.cortexkit.alfonso.diagram.Diagrams
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executor
import java.util.concurrent.atomic.AtomicInteger

/**
 * One block of a [Laid] at its place.
 *
 * @property top from the top of the text, in pixels.
 * @property starts so many letters of the text stand before it.
 */
class LaidBlock private constructor(
    val number: Long, val block: Block, val top: Int, val starts: Int, val height: Int, val cuts: IntArray, internal val length: Int, drawn: Drawn?,
) {
    internal constructor(number: Long, block: Block, top: Int, starts: Int, drawn: Drawn) : this(number, block, top, starts, drawn.height, drawn.cuts, drawn.length, drawn)

    /** The same block at another place, also when it was given back. */
    internal fun at(top: Int, starts: Int) = LaidBlock(number, block, top, starts, height, cuts, length, drawn)

    /** Null while it was given back. Everything else stays, so the text keeps its height. */
    @Volatile
    var drawn: Drawn? = drawn
        internal set

    val bottom get() = top + height
}

/**
 * A part of a text that is low enough for one row of a list.
 *
 * @property key the same for the same part, as long as the text is shown, also when words are added behind it.
 * @property at the place of its block in [Laid.blocks].
 * @property from where it begins in its block, and [to] where it ends.
 * @property above the room above it.
 */
class Piece internal constructor(val key: String, val at: Int, val from: Int, val to: Int, val above: Int) {
    val height get() = to - from
}

/**
 * The blocks of one text, one below the other, measured for one width. Whoever has it knows how high everything is before anything is shown.
 *
 * It's made away from the main thread. It never changes, except that it can give back what is far from the screen.
 */
class Laid private constructor(val words: Written, val room: Room, val blocks: List<LaidBlock>, private val measurer: Measurer, private val isStored: Boolean) : Markable {
    val height = blocks.lastOrNull()?.bottom ?: 0
    val letters: Letters get() = measurer.letters

    /**
     * How wide a bubble around it is on the inside: up to the end of its longest line, and the whole room as soon as a line had to be broken. So the bubble of
     * a growing text gets wider only during its first line, and what stands there already isn't drawn again for each longer line. To be asked before
     * anything was given back.
     */
    val snug: Int by lazy(LazyThreadSafetyMode.PUBLICATION) { if (blocks.any { it.drawn?.isBroken != false }) room.width else widest }

    /** How wide the text is where it doesn't fill its room: up to the end of its longest line. */
    internal val widest: Int by lazy(LazyThreadSafetyMode.PUBLICATION) { blocks.maxOfOrNull { minOf(it.drawn?.widest ?: Int.MAX_VALUE, room.width) } ?: 0 }

    /** For a list. Each of them is a small part of a frame to draw. */
    val pieces: List<Piece> by lazy(LazyThreadSafetyMode.PUBLICATION) {
        val out = ArrayList<Piece>(blocks.size)
        blocks.forEachIndexed { at, block ->
            val above = if (at == 0) 0 else block.top - blocks[at - 1].bottom
            for (nth in 0 until block.cuts.size - 1) out += Piece("${block.number}.$nth", at, block.cuts[nth], block.cuts[nth + 1], if (nth == 0) above else 0)
        }
        out
    }

    internal val lettersInIt = blocks.sumOf { it.length }

    /** It has the source of a diagram that isn't drawn yet, or can't be. */
    internal val waitsForDiagram get() = blocks.any { mayDraw(it.block) && it.drawn?.hasDiagram != true }

    // What a marking asks

    override fun text(block: Long, text: Int): String? = blocks.getOrNull(placeOf(block))?.block?.texts()?.getOrNull(text)?.text
    override fun drawn(block: Long): Drawn? = blocks.getOrNull(placeOf(block))?.drawn
    override fun first(): Spot? = blocks.firstOrNull { it.length > 0 }?.let { Spot(it.number, 0, 0) }
    override fun last(): Spot? = blocks.lastOrNull { it.length > 0 }?.let { block -> block.block.texts().let { Spot(block.number, it.lastIndex, it.last().text.length) } }

    /** Marked from the first to the last letter, the first item keeps its sign, too. */
    override fun words(from: Spot, to: Spot): String =
        if (from == first() && to == last()) plain(words.blocks.map { it.block }) else marked(words.blocks, from, to)

    /** The words of a stopped answer can only be copied. */
    override val canBeShared: Boolean get() = room.look != WordsLook.Stopped

    /** The place in [pieces] of the one in which this place of the text lies, for a list that has to go there. */
    fun pieceOf(spot: Spot): Int {
        val at = placeOf(spot.block).coerceAtLeast(0)
        val height = blocks.getOrNull(at)?.drawn?.caret(spot.text, spot.letter, false, spot.block, Around.Nothing)?.top ?: 0
        return pieces.indexOfLast { it.at == at && it.from <= height }.coerceAtLeast(0)
    }

    fun placeOf(number: Long): Int = blocks.binarySearchBy(number) { it.number }

    /**
     * The same text after something new has come. Only the blocks that are other objects than before are measured, and of those only what is new in them. The
     * others keep their [Drawn].
     *
     * @param isStored nothing more comes. From then on a diagram is drawn instead of its source.
     */
    fun after(words: Written, isStored: Boolean = this.isStored): Laid =
        if (words === this.words && isStored == this.isStored) this else lay(words, room, measurer, isStored, this, null)

    /**
     * Gives back what was measured for the blocks outside of these places. It's most of the memory of a long text. The heights stay, and [make] brings the same
     * again. For the main thread.
     */
    fun keeps(first: Int, last: Int) {
        for ((at, block) in blocks.withIndex()) if (at !in first..last && block.drawn?.hasDiagram == false) block.drawn = null
    }

    /** Measures a block again that was given back. Not on the main thread. */
    fun make(at: Int): Drawn {
        val block = blocks[at]
        block.drawn?.let { return it }
        return measurer.measure(block.block, room).also {
            check(it.height == block.height) { "the same block has got another height" }
            block.drawn = it
        }
    }

    companion object {
        /**
         * Measures a whole text. Not on the main thread, unless it's short.
         *
         * @param isStored false while the Fonso is still writing.
         * @param diagrams the ones of the app. This thread waits until those in the text are drawn, two seconds at most for each. Null shows their sources.
         * @param helpers threads that measure along, for a long text that somebody waits for.
         */
        fun of(words: Written, room: Room, letters: Letters, isStored: Boolean = true, diagrams: Diagrams? = null, helpers: Executor? = null): Laid =
            of(words, room, Measurer(letters, diagrams?.let { all -> Draws(all::draw) }), isStored, helpers)

        internal fun of(words: Written, room: Room, measurer: Measurer, isStored: Boolean, helpers: Executor?): Laid = lay(words, room, measurer, isStored, null, helpers)

        private fun lay(words: Written, room: Room, all: Measurer, isStored: Boolean, before: Laid?, helpers: Executor?): Laid {
            // The source of a diagram that is still being written can't be drawn yet.
            val measurer = if (isStored) all else Measurer(all.letters)
            // What was measured now, and what is taken over. A block that was given back is taken over without its Drawn.
            val drawn = arrayOfNulls<Drawn>(words.blocks.size)
            val olds = words.blocks.map { one -> before?.let { it.blocks.getOrNull(it.placeOf(one.number)) } }
            val work = ArrayList<Int>()
            for ((at, one) in words.blocks.withIndex()) {
                val isSame = olds[at]?.block === one.block && (before?.isStored == isStored || !mayDraw(one.block))
                if (!isSame) work += at
            }
            fun measure(at: Int) {
                drawn[at] = measurer.measure(words.blocks[at].block, room, olds[at]?.drawn)
            }
            if (helpers == null || work.size < 2) work.forEach(::measure) else together(work, helpers, ::measure)
            var top = 0
            var starts = 0
            val blocks = words.blocks.mapIndexed { at, one ->
                if (at > 0) top += all.letters.gap(words.blocks[at - 1].block)
                (drawn[at]?.let { LaidBlock(one.number, one.block, top, starts, it) } ?: olds[at]!!.at(top, starts)).also {
                    top += it.height
                    starts += it.length
                }
            }
            return Laid(words, room, blocks, all, isStored)
        }

        private fun mayDraw(block: Block): Boolean = when (block) {
            is Block.Code -> block.isDiagram
            is Block.List -> block.items.any { item -> item.blocks.any(::mayDraw) }
            is Block.Quote -> block.blocks.any(::mayDraw)
            is Block.Callout -> block.blocks.any(::mayDraw)
            else -> false
        }

        /** This thread works, too, so it's done also when no other one has time. */
        private fun together(work: List<Int>, helpers: Executor, does: (Int) -> Unit) {
            val next = AtomicInteger()
            val left = CountDownLatch(work.size)
            fun takes() {
                while (true) {
                    val one = work.getOrNull(next.getAndIncrement()) ?: break
                    try {
                        does(one)
                    } finally {
                        left.countDown()
                    }
                }
            }
            repeat(minOf(HELPERS, work.size - 1)) { helpers.execute(::takes) }
            takes()
            // Those that others have begun. A helper that comes too late finds nothing to do.
            left.await()
        }

        private const val HELPERS = 3
    }
}

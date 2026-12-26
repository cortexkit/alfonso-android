package io.cortexkit.alfonso.drawing

import java.io.ByteArrayOutputStream

/** A text that is being written, as it's saved. [slot] is null for a new one. */
internal data class Unfinished(val slot: Int?, val at: Spot, val room: Int, val text: String)

/** Everything of a board that comes back after Android has ended the app behind the person. */
internal class Saved(val paper: Paper?, val drawing: Drawing, val unfinished: Unfinished?) {
    /**
     * As bytes. A line needs about four for each of its points, because it only says how far each one is from the one before.
     * [read] gives back exactly the same drawing.
     */
    fun written(): ByteArray {
        val out = Out()
        out.number(VERSION)
        out.number(paper?.width ?: 0)
        out.number(paper?.height ?: 0)
        out.number(drawing.done)
        out.number(drawing.steps.size)
        for (step in drawing.steps) out.step(step)
        out.number(if (unfinished == null) 0 else 1)
        if (unfinished != null) {
            out.number((unfinished.slot ?: -1) + 1)
            out.spot(unfinished.at)
            out.number(unfinished.room)
            out.text(unfinished.text)
        }
        return out.bytes()
    }

    companion object {
        private const val VERSION = 1

        /** Null when it isn't whole, or comes from another version of the app. */
        fun read(bytes: ByteArray): Saved? = try {
            val from = From(bytes)
            if (from.number() != VERSION) null else {
                val width = from.number()
                val height = from.number()
                val done = from.number()
                var all = Drawing()
                repeat(from.number()) { all = from.step(all) }
                // It was made by going all the way forth, so the ones that were taken back are taken back again.
                while (all.done > done) all = all.undo()
                val unfinished = if (from.number() == 0) null else Unfinished((from.number() - 1).takeIf { it >= 0 }, from.spot(), from.number(), from.text())
                Saved(if (width > 0 && height > 0) Paper(width, height) else null, all, unfinished)
            }
        } catch (_: RuntimeException) {
            null
        }

        /** About so many bytes, without writing them: whoever asks is on the main thread, after every line. */
        fun size(drawing: Drawing): Int = drawing.steps.sumOf { step ->
            when (val mark = (step as? Step.Add)?.mark ?: (step as? Step.Change)?.after) {
                is Mark.Line -> 16 + 5 * mark.points.size
                is Mark.Writing -> 32 + 3 * mark.text.length
                else -> 32
            }
        }
    }
}

private enum class Sort { Pen, Marker, Arrow, Box, Cover, Writing, Changed, Emptied }

private class Out {
    private val out = ByteArrayOutputStream()

    fun bytes(): ByteArray = out.toByteArray()

    /** Seven bits in each byte, and the eighth says that another one follows. */
    fun number(number: Int) {
        var rest = number
        while (rest and 0x7f.inv() != 0) {
            out.write(rest and 0x7f or 0x80)
            rest = rest ushr 7
        }
        out.write(rest)
    }

    /** One that can be below zero. Small ones stay short on both sides. */
    fun signed(number: Int) = number(number shl 1 xor (number shr 31))

    fun spot(spot: Spot) {
        signed(spot.x)
        signed(spot.y)
    }

    fun text(text: String) {
        val bytes = text.toByteArray()
        number(bytes.size)
        out.write(bytes, 0, bytes.size)
    }

    fun step(step: Step) = when (step) {
        is Step.Add -> mark(step.mark)
        is Step.Change -> {
            number((if (step.after == null) Sort.Emptied else Sort.Changed).ordinal)
            number(step.slot)
            step.after?.let(::mark) ?: Unit
        }
    }

    private fun mark(mark: Mark) {
        val sort = when (mark) {
            is Mark.Line -> if (mark.isMarker) Sort.Marker else Sort.Pen
            is Mark.Arrow -> Sort.Arrow
            is Mark.Box -> if (mark.isCover) Sort.Cover else Sort.Box
            is Mark.Writing -> Sort.Writing
        }
        number(sort.ordinal)
        number(mark.ink.ordinal)
        number(mark.width.ordinal)
        when (mark) {
            is Mark.Line -> {
                number(mark.points.size)
                var x = 0
                var y = 0
                for (at in 0 until mark.points.size) {
                    signed(mark.points.x(at) - x)
                    signed(mark.points.y(at) - y)
                    x = mark.points.x(at)
                    y = mark.points.y(at)
                }
            }
            is Mark.Arrow -> {
                spot(mark.from)
                spot(mark.to)
            }
            is Mark.Box -> {
                spot(mark.from)
                spot(mark.to)
            }
            is Mark.Writing -> {
                spot(mark.at)
                number(mark.room)
                text(mark.text)
            }
        }
    }
}

private class From(private val bytes: ByteArray) {
    private var at = 0

    fun number(): Int {
        var number = 0
        var shift = 0
        while (true) {
            val byte = bytes[at++].toInt()
            number = number or (byte and 0x7f shl shift)
            if (byte and 0x80 == 0) return number
            shift += 7
        }
    }

    fun signed(): Int = number().let { it ushr 1 xor -(it and 1) }

    fun spot() = Spot(signed(), signed())

    fun text(): String {
        val length = number()
        return bytes.decodeToString(at, at + length).also { at += length }
    }

    fun step(before: Drawing): Drawing = when (val sort = Sort.entries[number()]) {
        Sort.Changed -> number().let { slot -> before.change(slot, mark(Sort.entries[number()]) as Mark.Writing) }
        Sort.Emptied -> before.change(number(), null)
        else -> before.add(mark(sort))
    }

    private fun mark(sort: Sort): Mark {
        val ink = Ink.entries[number()]
        val width = Width.entries[number()]
        return when (sort) {
            Sort.Pen, Sort.Marker -> {
                val numbers = IntArray(2 * number())
                for (place in numbers.indices) numbers[place] = signed() + if (place < 2) 0 else numbers[place - 2]
                Mark.Line(ink, width, sort == Sort.Marker, Points(numbers))
            }
            Sort.Arrow -> Mark.Arrow(ink, width, spot(), spot())
            Sort.Box, Sort.Cover -> Mark.Box(ink, width, spot(), spot(), sort == Sort.Cover)
            Sort.Writing -> Mark.Writing(ink, width, spot(), number(), text())
            Sort.Changed, Sort.Emptied -> throw IllegalArgumentException()
        }
    }
}

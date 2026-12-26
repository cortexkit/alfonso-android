package io.cortexkit.alfonso.step

import androidx.compose.runtime.Immutable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.chat.Printing
import io.cortexkit.alfonso.bridge.shells.StepLine
import io.cortexkit.alfonso.bridge.shells.Text
import io.cortexkit.alfonso.bridge.shells.What
import io.cortexkit.alfonso.ui.PageState
import io.cortexkit.alfonso.written.Letters
import io.cortexkit.alfonso.written.SourceLine
import io.cortexkit.alfonso.written.SourceLines
import io.cortexkit.alfonso.written.areReady

/** The lines of one text of the page as far as they have come. */
@Stable
internal class LinesOfText {
    val source = SourceLines()
    private val known = HashMap<Long, StepLine>()
    private val whats = HashMap<Long, MutableState<What?>>()
    private var taken: List<StepLine> = emptyList()

    /** The highest number that a line of a changed file has here. All numbers end at one place, so it decides how wide they are. */
    var highest by mutableLongStateOf(0L)
        private set

    /** What a line is. Null while it hasn't come. */
    fun what(number: Long): What? = whats.getOrPut(number) { mutableStateOf(known[number]?.what) }.value

    /** A line in which nothing is new is the same object as before, so only the others are looked at. */
    fun takes(text: Text, all: List<StepLine>) {
        val whole = text.whole
        if (whole != null && !source.has(text.first)) source.put(listOf(text.first to SourceLine(whole)))
        if (all === taken) return
        taken = all
        val new = ArrayList<Pair<Long, SourceLine>>()
        for (line in all) {
            if (known[line.number] === line) continue
            known[line.number] = line
            whats[line.number]?.value = line.what
            highest = maxOf(highest, line.what.highest)
            new += line.number to SourceLine(line.text, missing = line.missing)
        }
        source.put(new)
    }

    fun keeps(isKept: (Long) -> Boolean) {
        source.keeps(isKept)
        known.keys.retainAll(isKept)
        whats.keys.retainAll { isKept(it) || it in known }
    }
}

private val What.highest: Long get() = when (this) {
    is What.Same -> maxOf(old ?: 0, new ?: 0)
    is What.Gone -> line ?: 0
    is What.New -> line ?: 0
    What.Plain, is What.Head, is What.GoneUnseen, What.Withheld, is What.Lost -> 0
}

internal val Text.all: LongRange get() = first..<first + lines

/**
 * Which lines of a text stand on the page, one below the other.
 *
 * @property all the lines that the core still has.
 * @property kept earlier ones that the core has let go of while somebody reads them. They stay until the person goes on, and a note parts them from
 *   [all].
 */
@Immutable
internal data class Rows(val all: LongRange, val kept: LongRange? = null) {
    private val keptCount = kept?.let { (it.last - it.first + 1).toInt() } ?: 0
    val count: Int = keptCount + (if (kept == null) 0 else 1) + if (all.isEmpty()) 0 else (all.last - all.first + 1).toInt()

    /** The number of the line at this place. Null for the note. */
    fun lineAt(place: Int): Long? = when {
        kept == null -> all.first + place
        place < keptCount -> kept.first + place
        place == keptCount -> null
        else -> all.first + place - keptCount - 1
    }

    fun placeOf(line: Long): Int = when {
        kept == null -> (line - all.first).toInt()
        line <= kept.last -> (line - kept.first).toInt()
        else -> (line - all.first).toInt() + keptCount + 1
    }

    fun movedBy(lines: Long) = Rows(all.first + lines..all.last + lines, kept?.let { it.first + lines..it.last + lines })
}

/** Where a line that somebody reads belongs when the page is made anew: the line, and how far below the upper edge of the list. */
internal class Held(val line: Long, val at: Int)

/**
 * What the call has given back, or what its command prints just now.
 *
 * **Nobody's place moves.** New lines come below. The oldest ones go only when nobody reads them, and when the stored output takes the place of the printed
 * one, in which each line has another number, the page holds the line that is in sight. As long as a finger or a fling moves the page, only its end grows.
 */
@Stable
internal class OutputOnPage {
    /** The text of which [rows] are, by its number. It can be the one before the core's for as long as a finger moves the page. */
    var number = -1L
        private set
    var lines by mutableStateOf(LinesOfText())
        private set
    var rows by mutableStateOf(Rows(LongRange.EMPTY))
        private set

    /** Something was printed before the first line that is here. */
    var hasEarlier by mutableStateOf(false)
        private set

    /** To be told to the page once, together with the new [rows]. */
    var held: Held? = null

    /** The place of the first line in the page, as it was composed last. */
    var first = 0

    private var last: Any? = null

    /** Whether the page has other pieces than the last time. Only then its end is somewhere else. */
    fun isNew(rows: Rows, hasEarlier: Boolean, count: Int): Boolean {
        val now = Triple(rows, hasEarlier, count)
        return (last != now).also { last = now }
    }

    fun begins(output: Printing, its: List<StepLine>) {
        if (number >= 0) return
        number = output.text.number
        hasEarlier = output.earlier > 0
        lines.takes(output.text, its)
        rows = Rows(output.text.all)
    }

    /** Takes over what is new. */
    suspend fun goesOn(output: Printing, its: List<StepLine>, page: PageState, follows: () -> Boolean, letters: Letters) {
        val text = output.text
        if (text.number != number) {
            // Every line has another number now, so the places can't be mixed with a movement of the finger. The page is told again when it has ended.
            if (!page.isAtRest && !follows()) return
            val before = lines
            number = text.number
            lines = LinesOfText().also { it.source.goesOnFrom(before.source, output.shift, text.all) }
            rows = rows.movedBy(output.shift)
        }
        val now = lines
        now.takes(text, its)
        // The end is only shown when it's measured, or it would come in empty each time.
        if (follows()) now.source.areReady(maxOf(text.first, text.all.last - A_SCREEN)..text.all.last, letters)
        settles(output, page, follows())
    }

    private fun settles(output: Printing, page: PageState, follows: Boolean) {
        val all = output.text.all
        val before = rows
        if (!follows && !page.isAtRest) {
            rows = Rows(before.all.first..maxOf(before.all.last, all.last), before.kept)
            return
        }
        val hadEarlier = hasEarlier
        hasEarlier = output.earlier > 0
        val seen = if (follows || before.count == 0) null else page.inSight(first..<first + before.count)
        val line = seen?.let { (place, _) -> before.lineAt(place - first) ?: all.first }
        rows = Rows(all, if (line == null || line >= all.first) null else keptAround(line, all.first))
        if (rows.all.first != before.all.first || rows.kept != before.kept) lines.keeps { it >= all.first || rows.kept?.contains(it) == true }
        if (seen == null || line == null || all.isEmpty()) return
        val goesOn = if (rows.kept == null) line.coerceIn(all.first, all.last) else line
        if (first + rows.placeOf(goesOn) != seen.first || hasEarlier != hadEarlier) held = Held(goesOn, seen.second)
    }

    /** The lines around this one that are here, before the first one that the core still has. */
    private fun keptAround(line: Long, until: Long): LongRange? {
        val source = lines.source
        if (source.line(line) == null) return null
        var from = line
        var to = line
        while (line - from < A_SCREEN / 2 && source.line(from - 1) != null) from--
        while (to + 1 < until && to - line < A_SCREEN && source.line(to + 1) != null) to++
        return from..to
    }

    private companion object {
        /** More lines than any screen shows. */
        const val A_SCREEN = 80
    }
}

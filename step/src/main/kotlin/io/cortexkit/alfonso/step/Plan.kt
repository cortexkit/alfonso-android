package io.cortexkit.alfonso.step

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.display.PageCard
import io.cortexkit.alfonso.bridge.display.Shows
import io.cortexkit.alfonso.bridge.display.Source
import io.cortexkit.alfonso.bridge.display.SourceKind
import io.cortexkit.alfonso.bridge.words.Written
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

// What stands on the page of a tool, worked out before any of it is drawn. Such a page can have hundreds of parts and thousands of lines. So whatever can be
// long is taken apart here, and the list of the page makes only the pieces that are in sight.

/** A part that stands on the page itself. */
internal sealed interface Root {
    /** Its place in the tree. */
    val at: Int

    /** Lines of code. @property folded so many of them are seen until somebody wants all. Null when all are there from the beginning. */
    data class OfLines(override val at: Int, val code: Code, val folded: Int?) : Root

    /**
     * Words that go on in the next line where the page ends.
     *
     * @property beginning what is seen of them until somebody wants all. Null when all are there from the beginning.
     * @property pieces all of them, one below the other.
     * @property isCode they stand on a card, in the letters of code.
     */
    data class OfWords(override val at: Int, val beginning: String?, val pieces: List<String>, val isCode: Boolean, val leftOut: Long) : Root

    /**
     * Words that the core has finished: paragraphs, lists and tables.
     *
     * @property folds only their beginning is seen until somebody wants all.
     * @property isLong they're measured on another thread before they're shown, and stand there in pieces.
     */
    data class OfWritten(override val at: Int, val written: Written, val folds: Boolean, val isLong: Boolean, val leftOut: Long) : Root

    /** Rows of a card. @property leftOut so many more aren't here. There can be such a number without any row. */
    data class OfRows(override val at: Int, val count: Int, val leftOut: Long) : Root

    /** What the command of this call prints. @property inner what stands there when nobody can follow it. */
    data class OfPrinting(override val at: Int, val inner: List<Root>) : Root

    /** Anything else, which is one piece as it is. */
    data class Whole(override val at: Int) : Root
}

@Immutable
internal class Plan(val tree: Tree, val roots: List<Root>) {
    val codes: List<Root.OfLines> = roots.flatMap(::codesIn)
    val longWords: List<Root.OfWritten> = roots.flatMap(::wordsIn)

    private fun wordsIn(root: Root): List<Root.OfWritten> = when (root) {
        is Root.OfWritten -> if (root.isLong) listOf(root) else emptyList()
        is Root.OfPrinting -> root.inner.flatMap(::wordsIn)
        is Root.OfLines, is Root.OfWords, is Root.OfRows, is Root.Whole -> emptyList()
    }

    private fun codesIn(root: Root): List<Root.OfLines> = when (root) {
        is Root.OfLines -> listOf(root)
        is Root.OfPrinting -> root.inner.flatMap(::codesIn)
        is Root.OfWords, is Root.OfWritten, is Root.OfRows, is Root.Whole -> emptyList()
    }

    companion object {
        fun of(card: PageCard): Plan {
            val tree = Tree(card.parts)
            return Plan(tree, tree.roots.map { root(tree, it) })
        }

        private fun root(tree: Tree, at: Int): Root = when (val shows = tree.parts[at].shows) {
            is Shows.Printing -> Root.OfPrinting(at, tree.of(at).map { root(tree, it) })
            is Shows.Source -> source(at, shows.source)
            is Shows.Rows -> Root.OfRows(at, shows.rows.size, shows.leftOut)
            is Shows.Facts -> Root.OfRows(at, shows.facts.size, 0)
            // Without any it has a sentence of its own.
            is Shows.Items -> if (shows.items.isEmpty()) Root.Whole(at) else Root.OfRows(at, shows.items.size, shows.leftOut)
            else -> codeOf(shows)?.let { Root.OfLines(at, it, null) } ?: Root.Whole(at)
        }

        private fun source(at: Int, source: Source): Root {
            val begins = if (source.folds) beginning(source.text) else null
            source.written?.let { return Root.OfWritten(at, it, folds = begins != null, isLong = begins != null || source.text.length > IN_PIECE, source.leftOut) }
            val code = codeOf(Shows.Source(source)) ?: return Root.OfWords(at, begins, inPieces(source.text), isCode = false, source.leftOut)
            if (begins == null || source.kind is SourceKind.File) return Root.OfLines(at, code, null)
            // It can be long because of its many lines, or because somebody has written a long sentence into one of them, such as why a call has failed. Nobody
            // reads a sentence by moving it sideways.
            if (code.lines.size > FOLDED) return Root.OfLines(at, code, FOLDED)
            return Root.OfWords(at, begins, inPieces(source.text), isCode = true, source.leftOut)
        }
    }
}

/** So many letters are in one piece, more or less. */
private const val IN_PIECE = 1_000

/** A paragraph with more letters than this is cut, because measuring it in one go would hold up the page of a slow phone while it's scrolled. */
private const val LONGEST = 1_500

/** A long text in pieces that look like one when they stand below each other. Each ends where a line of the text ends, or else behind a word. */
internal fun inPieces(text: String): List<String> {
    if (text.length <= IN_PIECE) return listOf(text)
    val all = ArrayList<String>()
    val some = StringBuilder()
    var isEmpty = true
    fun ends() {
        if (!isEmpty) all += some.toString()
        some.setLength(0)
        isEmpty = true
    }
    for (line in text.lineSequence()) {
        if (!isEmpty && some.length + line.length > IN_PIECE) ends()
        var from = 0
        while (line.length - from > LONGEST) {
            val space = line.lastIndexOf(' ', from + LONGEST)
            val end = if (space > from) space + 1 else if (line[from + LONGEST - 1].isHighSurrogate()) from + LONGEST - 1 else from + LONGEST
            all += line.substring(from, end).trimEnd()
            from = end
        }
        if (!isEmpty) some.append('\n')
        some.append(line, from, line.length)
        isEmpty = false
    }
    ends()
    return all
}

/** A page with more letters than this is taken apart on another thread. */
private const val AT_ONCE = 20_000

private fun PageCard.isLong(): Boolean {
    var letters = 0
    for (part in parts) {
        letters += 40 + when (val shows = part.shows) {
            is Shows.Source -> shows.source.text.length
            is Shows.Lines -> shows.lines.lines.sumOf { 40 + it.text.length }
            is Shows.Matches -> shows.matches.groups.sumOf { group -> group.lines.sumOf { 40 + it.text.length } }
            is Shows.Changes -> shows.changes.files.sumOf { file -> file.places.sumOf { place -> place.lines.sumOf { 40 + it.text.length } } }
            is Shows.Output -> shows.output.streams.sumOf { it.start.length + (it.end?.length ?: 0) }
            else -> 0
        }
        if (letters > AT_ONCE) return true
    }
    return false
}

/** Null until a long page is taken apart for the first time. From then on the last one stays until the next one is ready, so nothing goes from the screen. */
@Composable
internal fun rememberPlan(card: PageCard): Plan? {
    val last = remember { arrayOfNulls<Plan>(1) }
    val short = remember(card) { if (card.isLong()) null else Plan.of(card) }
    var long by remember { mutableStateOf<Pair<PageCard, Plan>?>(null) }
    if (short == null) LaunchedEffect(card) { long = card to withContext(Dispatchers.Default) { Plan.of(card) } }
    return (short ?: long?.takeIf { it.first == card }?.second ?: last[0]).also { last[0] = it }
}

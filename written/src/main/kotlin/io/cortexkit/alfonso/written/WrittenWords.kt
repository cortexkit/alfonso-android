package io.cortexkit.alfonso.written

import androidx.compose.runtime.Immutable
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.chat.Fresh
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.bridge.words.Written
import io.cortexkit.alfonso.ui.PageScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.asExecutor
import kotlinx.coroutines.withContext

/** What a person wants from something that lies among written words. */
sealed interface OnWords {
    /** A link, or a card for a page of the web. */
    data class Opens(val target: Target) : OnWords

    /** A Fonso that is named there. */
    data class Fonso(val id: String) : OnWords

    /**
     * All of a block of which only the beginning is there: long code, a long table.
     *
     * @property block the number that the block has in [Written].
     * @property within the way to a block inside of it, as `AllOf.Block` wants it.
     */
    data class ShowsAll(val block: Long, val within: List<Long> = emptyList()) : OnWords

    /** A diagram, to see it alone, where it can be moved and enlarged. */
    data class Diagram(val block: Long, val within: List<Long> = emptyList()) : OnWords
}

/**
 * What a Fonso, or another person, has written: paragraphs, lists, tables, code and links, ready to be read. For words on a card or between other things of
 * a page. It's as wide as its room, and has none around it.
 *
 * Only links to the web lead somewhere here. The other function takes more of them, and the pictures of those who are named.
 */
@Composable
fun WrittenWords(words: Written, look: WordsLook = WordsLook.Body, does: (OnWords) -> Unit) = WrittenWords(words, look, OpensWhat.WebOnly, does = does)

/**
 * The same with what the page knows about the links and names in the words.
 *
 * @param opens which links lead somewhere. Another object draws the links anew and measures nothing.
 * @param people the pictures and colors of the Fonsos that are named.
 * @param isNarrow only as wide as the longest line, for a card that isn't wider than its words.
 * @param bar what stands on the bar over marked words besides the usual.
 * @param fresh which words of a growing text are new. They fade in.
 */
@Composable
fun WrittenWords(
    words: Written, look: WordsLook = WordsLook.Body, opens: OpensWhat, people: PeopleOf = PeopleOf.Nobody, isNarrow: Boolean = false, bar: MarkBar? = null, fresh: Fresh? = null,
    does: (OnWords) -> Unit,
) {
    val page = rememberWordsOnPage(opens, people, bar ?: UsualBar, fresh)
    val letters = rememberLetters()
    val measures = remember { Measures() }
    val diagrams = LocalDiagrams.current
    val hears by rememberUpdatedState(does)
    Layout(
        { for (one in words.blocks) key(one.number) { OneBlock(page, one.number, one.block, letters) { hears(it) } } },
        Modifier.touched(page, null, { at -> page.laid?.blocks?.lastOrNull { it.top <= at.y }?.let { Hit(it, at.x, at.y - it.top) } }) { hears(it) },
    ) { measurables, constraints ->
        val width = if (constraints.hasBoundedWidth) constraints.maxWidth else 600.dp.roundToPx()
        val room = Room(width, look)
        val laid = measures.lay(words, room, letters, diagrams)
        if (laid == null) return@Layout layout(width, Measures.guess(words, room, letters)) {}
        page.shows(laid)
        val seen = if (isNarrow) laid.widest.coerceIn(constraints.minWidth, width) else width
        val placed = measurables.mapIndexed { at, one -> one.measure(Constraints.fixed(seen, laid.blocks[at].height)) }
        layout(seen, laid.height) {
            // Each on a layer of its own: then a block that changes is the only one that is drawn again.
            placed.forEachIndexed { at, one -> one.placeWithLayer(0, laid.blocks[at].top) }
        }
    }
    LinkMenu(page, null) { hears(it) }
}

private val UsualBar = MarkBar()

/** The letters for how the phone is set now. */
@Composable
fun rememberLetters(): Letters {
    val context = LocalContext.current
    val configuration = LocalConfiguration.current
    return remember(context, configuration) { Letters.of(context) }
}

/**
 * Measures a text for [writtenWords] away from the main thread. It's null until then, and a page says so with `hasCome`. When the words are other ones, the
 * text that was there stays until the new one is measured.
 *
 * @param width how wide the words are: the width of the page without the room beside them.
 * @param edge how far it is from there to the edge of the screen. A wide table goes on up to it.
 * @param isStored false while the Fonso is still writing. A diagram is drawn when its text is complete.
 */
@Composable
fun rememberLaid(words: Written?, width: Dp, look: WordsLook = WordsLook.Body, edge: Dp = 16.dp, isStored: Boolean = true): Laid? {
    val letters = rememberLetters()
    val room = with(LocalDensity.current) { Room(width.roundToPx(), look, edge.roundToPx()) }
    val diagrams = LocalDiagrams.current
    var laid by remember { mutableStateOf<Laid?>(null) }
    LaunchedEffect(words, room, letters, isStored) {
        val before = laid?.takeIf { it.room == room && it.letters === letters }
        laid = if (words == null) null else withContext(Dispatchers.Default) {
            before?.after(words, isStored) ?: Laid.of(words, room, letters, isStored, diagrams(), Dispatchers.Default.asExecutor())
        }
    }
    return laid
}

/**
 * A text that can be long, as rows of a page's list: a document, a whole reply. Only the pieces that are seen are made, and each is a small part of a frame.
 *
 * The page has it measured before it opens, for example with [rememberLaid]. So its words stand at their places from the first frame on.
 *
 * @param key what the text is. Unique among the pieces of the page.
 * @param on what the page remembers about it, from [rememberWordsOnPage]. One for each text.
 * @param beside what stands at the edge of the page beside the first line of a [Tint], such as the number of a note. It belongs to the row, so it scrolls with it.
 */
fun PageScope.writtenWords(key: String, words: Laid, on: WordsOnPage, beside: (@Composable (key: Any) -> Unit)? = null, does: (OnWords) -> Unit) {
    for (piece in words.pieces) item("$key ${piece.key}") { OnePiece(words, piece, on, beside, does = does) }
}

/**
 * The room beside the words of a long text.
 *
 * @property isBesideAtStart what stands beside a tint is at the start of the page, in the room there, and not at its end.
 */
@Immutable
data class Sides(val start: Dp = 16.dp, val end: Dp = 16.dp, val isBesideAtStart: Boolean = false)

/** The same for a list that isn't a `Page`, with any number of pieces. */
fun LazyListScope.writtenWords(key: String, words: Laid, on: WordsOnPage, sides: Sides, beside: (@Composable (key: Any) -> Unit)? = null, does: (OnWords) -> Unit) {
    val pieces = words.pieces
    items(pieces.size, { "$key ${pieces[it].key}" }, { "words" }) { OnePiece(words, pieces[it], on, beside, sides, does) }
}

/**
 * One piece of a text by itself, for a list that keeps its own count of its rows, or for a text of which only the beginning is seen.
 *
 * @param words from [rememberLaid], and [piece] is one of its pieces.
 * @param on from [rememberWordsOnPage], the same for all pieces of the text.
 */
@Composable
fun OnePiece(words: Laid, piece: Piece, on: WordsOnPage, beside: (@Composable (key: Any) -> Unit)? = null, sides: Sides = Sides(), does: (OnWords) -> Unit) {
    // Before anything of it is drawn, and once for each text.
    val laid = remember(words, on) { words.also(on::shows) }
    val block = laid.blocks[piece.at]
    val hears by rememberUpdatedState(does)
    LaunchedEffect(block, on) {
        on.sees(piece.at)
        if (block.drawn == null) {
            withContext(Dispatchers.Default) { words.make(piece.at) }
            on.isBack(block)
        }
    }
    // The heights at which the first lines of the tints begin, for those that begin here.
    val numbers = if (beside == null) emptyList() else on.tints.filter { it.from.block == block.number }.distinctBy { it.key }.mapNotNull { tint ->
        val top = on.shown(block.number)?.drawn?.caret(tint.from.text, tint.from.letter, false, block.number, on) ?: return@mapNotNull null
        if (top.top in piece.from until piece.to) tint.key to (top.top + top.bottom) / 2 - piece.from else null
    }
    val touched = Modifier.touched(on, piece.key, { at -> Hit(on.laid?.let { its -> its.blocks.getOrNull(its.placeOf(block.number)) } ?: block, at.x, at.y + piece.from) }) { hears(it) }
    Layout({
        Box(touched, propagateMinConstraints = true) { OneBlock(on, block.number, block.block, words.letters, piece.from, piece.to) { hears(it) } }
        if (beside != null) for ((key, _) in numbers) key(key) { Box { beside(key) } }
    }) { measurables, constraints ->
        val side = sides.start.roundToPx()
        val its = measurables.first().measure(Constraints.fixed(maxOf(0, constraints.maxWidth - side - sides.end.roundToPx()), piece.height))
        val others = measurables.drop(1).map { it.measure(Constraints()) }
        layout(constraints.maxWidth, piece.height + piece.above) {
            its.placeRelative(side, piece.above)
            others.forEachIndexed { at, one -> one.placeRelative(if (sides.isBesideAtStart) maxOf(0, (side - one.width) / 2) else constraints.maxWidth - one.width, piece.above + numbers[at].second - one.height / 2) }
        }
    }
    LinkMenu(on, piece.key) { hears(it) }
}

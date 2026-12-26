package io.cortexkit.alfonso.written

import android.graphics.PointF
import android.graphics.RectF
import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.gestures.ScrollableState
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.scrollable
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.input.pointer.AwaitPointerEventScope
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.PointerEventTimeoutCancellationException
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInRoot
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.semantics.text
import androidx.compose.ui.text.AnnotatedString
import androidx.core.graphics.withTranslation
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.ui.LocalHold
import io.cortexkit.alfonso.ui.Menu
import io.cortexkit.alfonso.ui.MenuItem
import io.cortexkit.alfonso.ui.MenuPlace
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.ReadingWords
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch

/**
 * One block, or a piece of it: it's drawn by itself, moves sideways by itself, and is one stop for TalkBack.
 *
 * @param from which heights of the block it shows, up to [to].
 */
@Composable
internal fun OneBlock(page: WordsOnPage, number: Long, block: Block, letters: Letters, from: Int = 0, to: Int = Int.MAX_VALUE, does: (OnWords) -> Unit) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val hold = LocalHold.current
    val brings = remember { BringIntoViewRequester() }
    val part = remember(page, number, from, to) { Part(page, number, from, to, brings, scope) }
    DisposableEffect(part) {
        page.hands?.shows(part, part)
        onDispose { page.hands?.hides(part) }
    }
    val place = Modifier.bringIntoViewRequester(brings).onGloballyPositioned {
        part.coordinates = it
        page.hands?.moved()
    }
    val drawing = Modifier.drawBehind {
        val drawn = part.drawn ?: return@drawBehind
        page.seesMarks()
        val fresh = page.freshIn(number)
        val strength = if (fresh == Int.MAX_VALUE) 1f else page.strength()
        drawIntoCanvas {
            it.nativeCanvas.withTranslation(0f, -from.toFloat()) { drawn.draw(this, number, from, part.to, page, fresh, strength) }
        }
    }
    val said = Modifier.semantics {
        val drawn = part.drawn ?: return@semantics
        val words = drawn.reads(from, part.to)
        if (words.isBlank()) return@semantics
        text = AnnotatedString(words)
        if (drawn.isHeading) heading()
        if (page.isCopied(number)) {
            stateDescription = letters.copied.text
            liveRegion = LiveRegionMode.Polite
        }
        val actions = drawn.touches(from, part.to).mapNotNullTo(ArrayList()) { found ->
            if (found is Found.Link && !page.opens.opens(found.target)) return@mapNotNullTo null
            CustomAccessibilityAction(nameOf(found, letters) ?: return@mapNotNullTo null) {
                if (found is Found.Copies) page.copies(number, found, context, scope) else meant(found, number)?.let(does)
                true
            }
        }
        for (tint in page.tints) if (tint.says != null && tint.from.block == number) {
            actions += CustomAccessibilityAction(letters.texts.write(tint.says)) {
                page.onTint(tint.key)
                true
            }
        }
        // Where a long press opens the menu of a card, words aren't marked: the menu copies them.
        if (hold == null) drawn.texts.firstOrNull { it.top < part.to && it.bottom > from }?.let { first ->
            actions += CustomAccessibilityAction(letters.string(R.string.written_mark)) {
                val hands = page.hands
                val isMarked = hands?.begin(Spot(number, first.nth, first.from + first.lines.start(first.lines.lineAt(from - first.top)))) == true
                if (isMarked) hands.lifts()
                isMarked
            }
        }
        actions += hold?.actions.orEmpty()
        if (actions.isNotEmpty()) customActions = actions
    }
    val wide = if (block.mayBeWide()) Modifier.sideways(page, number, from) else Modifier
    Spacer(place.then(drawing).then(said).then(wide))
}

/** What the handles have to know about it. */
private class Part(
    private val page: WordsOnPage, override val number: Long, override val from: Int, private val until: Int, private val brings: BringIntoViewRequester, private val scope: CoroutineScope,
) : PartOnScreen {
    var coordinates: LayoutCoordinates? = null

    override val drawn get() = page.shown(number)?.drawn
    override val to get() = minOf(until, drawn?.height ?: from)

    private val its get() = coordinates?.takeIf { it.isAttached }

    override fun corner() = its?.positionInRoot()?.let { PointF(it.x, it.y) }
    override fun seen() = its?.boundsInRoot()?.let { RectF(it.left, it.top, it.right, it.bottom) }

    override fun bring(height: Float) {
        scope.launch { brings.bringIntoView(Rect(0f, height, 1f, height + 1f)) }
    }
}

private fun nameOf(found: Found, letters: Letters): String? = when (found) {
    is Found.Link -> ReadingWords.open(found.words)?.let(letters.texts::write)
    is Found.Fonso -> ReadingWords.open(found.name)?.let(letters.texts::write)
    is Found.Copies -> letters.copy.text
    is Found.ShowsAll -> found.words
    is Found.ADiagram -> letters.string(R.string.written_open)
    is Found.Words -> null
}

private fun meant(found: Found, block: Long): OnWords? = when (found) {
    is Found.Link -> OnWords.Opens(found.target)
    is Found.Fonso -> OnWords.Fonso(found.id)
    is Found.ShowsAll -> OnWords.ShowsAll(block, found.within)
    is Found.ADiagram -> OnWords.Diagram(block, found.within)
    is Found.Copies, is Found.Words -> null
}

private fun Block.mayBeWide(): Boolean = when (this) {
    is Block.Code, is Block.Table -> true
    is Block.List -> items.any { item -> item.blocks.any { it.mayBeWide() } }
    is Block.Quote -> blocks.any { it.mayBeWide() }
    is Block.Callout -> blocks.any { it.mayBeWide() }
    else -> false
}

/** Lets a finger move what is wider than its room. Where nothing is, the page around it hears of the finger as if nobody was here. */
@Composable
private fun Modifier.sideways(page: WordsOnPage, number: Long, from: Int): Modifier {
    val below = remember { IntArray(1) { NO_BOX } }
    val state = remember(page, number) {
        ScrollableState { by -> page.shown(number)?.drawn?.let { page.moves(number, below[0], it, by) } ?: 0f }
    }
    return pointerInput(page, number, from) {
        awaitEachGesture {
            val finger = awaitFirstDown(requireUnconsumed = false, pass = PointerEventPass.Initial).position
            below[0] = page.shown(number)?.drawn?.boxes?.indexOfFirst { finger.y + from >= it.top && finger.y + from < it.bottom && finger.x >= it.left && finger.x < it.right } ?: NO_BOX
        }
    }.scrollable(state, Orientation.Horizontal)
}

/** A place in a block, counted from its upper left corner. */
internal class Hit(val block: LaidBlock, val x: Float, val y: Float)

/**
 * Taps and long presses on what lies among the words. A tap on the words alone is left to whatever is around them: a card that leads somewhere hears it.
 *
 * @param piece which piece of a long text this is.
 * @param hit what lies at a place of this part.
 */
@Composable
internal fun Modifier.touched(page: WordsOnPage, piece: String?, hit: (Offset) -> Hit?, does: (OnWords) -> Unit): Modifier {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val place = remember { arrayOfNulls<LayoutCoordinates>(1) }
    val hold = LocalHold.current
    return onGloballyPositioned { place[0] = it }.pointerInput(page, piece, hold) {
        awaitEachGesture {
            val down = awaitFirstDown(requireUnconsumed = false)
            val marked = MarkingOnScreen.now
            val lies = hit(down.position)
            val up = try {
                withTimeout(viewConfiguration.longPressTimeoutMillis) { waitForUpOrCancellation() }
            } catch (_: PointerEventTimeoutCancellationException) {
                if (lies == null) return@awaitEachGesture
                val link = lies.block.drawn?.at(lies.x, lies.y, lies.block.number, page, isExact = true) as? Found.Link
                fun inRoot(at: Offset) = place[0]?.takeIf { it.isAttached }?.localToRoot(at) ?: at
                val finger = inRoot(down.position)
                if (link != null) {
                    hold?.takes()
                    page.menu = WordsOnPage.LinkAt(link, Rect(finger, 1f), piece)
                    // The finger that has opened the menu is still down, and lifting it does nothing more.
                    return@awaitEachGesture untilLifted {}
                }
                // The menu of the card around the words opens now.
                if (hold != null) return@awaitEachGesture
                val hands = page.hands
                if (hands?.begin(finger.x, finger.y) == true) {
                    untilLifted { at ->
                        // A finger that only trembles stays at its word.
                        if ((at - down.position).getDistance() > viewConfiguration.touchSlop) inRoot(at).let { hands.reaches(it.x, it.y) }
                    }
                    hands.lifts()
                }
                return@awaitEachGesture
            } ?: return@awaitEachGesture
            if (marked != null) {
                // A tap beside marked words ends the marking and does nothing else.
                up.consume()
                marked.marking.clear()
                return@awaitEachGesture
            }
            val found = lies?.block?.drawn?.at(lies.x, lies.y, lies.block.number, page)
            if (found == null) return@awaitEachGesture
            if (found is Found.Words) {
                val tint = page.tintAt(lies.block.number, found) ?: return@awaitEachGesture
                up.consume()
                page.onTint(tint.key)
                return@awaitEachGesture
            }
            up.consume()
            if (found is Found.Copies) page.copies(lies.block.number, found, context, scope) else meant(found, lies.block.number)?.let(does)
        }
    }
}

/** Nobody else hears of the finger any more, also not the list that would scroll with it. */
internal suspend fun AwaitPointerEventScope.untilLifted(moves: (Offset) -> Unit) {
    do {
        val event = awaitPointerEvent(PointerEventPass.Initial)
        event.changes.firstOrNull()?.let { moves(it.position) }
        event.changes.forEach { it.consume() }
    } while (event.changes.any { it.pressed })
}

/** The whole address of a link, and what can be done with it. The words of a link can name another address than the one to which it leads. */
@Composable
internal fun LinkMenu(page: WordsOnPage, piece: String?, does: (OnWords) -> Unit) {
    val asked = page.menu?.takeIf { it.piece == piece } ?: return
    val context = LocalContext.current
    val place = remember(asked) { MenuPlace().apply { lies(asked.at) } }
    val address = when (val target = asked.link.target) {
        is Target.Web -> target.address
        is Target.File -> target.path
        is Target.Artifact, is Target.Question, Target.Nothing -> null
    }
    Menu(
        listOfNotNull(
            MenuItem(say(R.string.written_open), Sign.Out) { does(OnWords.Opens(asked.link.target)) },
            address?.let { MenuItem(say(R.string.written_copy_link), Sign.Copy) { copy(context, it) } },
        ),
        place, { page.menu = null }, address?.let { exact(it) },
    )
}

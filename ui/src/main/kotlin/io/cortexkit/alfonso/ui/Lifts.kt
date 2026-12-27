package io.cortexkit.alfonso.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.layer.GraphicsLayer
import androidx.compose.ui.graphics.layer.drawLayer
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.layout.onPlaced
import androidx.compose.ui.layout.positionInRoot
import androidx.compose.ui.platform.LocalGraphicsContext

/**
 * Brings a held message to the front of the page while its menu is open, so that everybody sees what "Delete" means. A message in a chat is made of
 * several pieces below each other, and they come together.
 */
@Stable
class Lifts internal constructor() {
    internal val pieces = ArrayList<Lift>()
    internal var held by mutableStateOf<String?>(null)

    /** What can be seen of this message, with the pictures of its pieces. Null if nothing of it is on the page. */
    internal fun of(whose: String): Lifted? {
        val seen = pieces.mapNotNull { lift ->
            val at = lift.at?.takeIf { lift.whose == whose && it.isAttached } ?: return@mapNotNull null
            LiftedPiece(lift, at.positionInRoot()) to at.boundsInRoot()
        }.filter { !it.second.isEmpty }
        if (seen.isEmpty()) return null
        val bounds = seen.map { it.second }
        return Lifted(seen.map { it.first }, Rect(bounds.minOf { it.left }, bounds.minOf { it.top }, bounds.maxOf { it.right }, bounds.maxOf { it.bottom }))
    }
}

/** One for a whole chat. Without it a long press opens a menu at the finger, and nothing comes to the front. */
val LocalLifts = staticCompositionLocalOf<Lifts?> { null }

@Composable
fun rememberLifts(): Lifts = remember { Lifts() }

/** One piece. Its picture is only made when it's held, because a chat draws many of them while it's scrolled. */
internal class Lift(val whose: String) {
    var at: LayoutCoordinates? = null
    var picture: GraphicsLayer? = null
}

internal class LiftedPiece(private val lift: Lift, private val at: Offset) {
    fun draw(scope: DrawScope) = with(scope) { lift.picture?.let { picture -> translate(at.x, at.y) { drawLayer(picture) } } }
}

/** @property bounds where it can be seen, in pixels from the corner of the window's content. */
internal class Lifted(val pieces: List<LiftedPiece>, val bounds: Rect)

/** Has to stand before everything that draws the piece. */
@Composable
internal fun Modifier.canLift(lifts: Lifts, whose: String): Modifier {
    val context = LocalGraphicsContext.current
    val lift = remember(lifts, whose) { Lift(whose) }
    DisposableEffect(lift) {
        lifts.pieces += lift
        onDispose {
            lifts.pieces -= lift
            lift.picture?.let(context::releaseGraphicsLayer)
            lift.picture = null
        }
    }
    return onPlaced { lift.at = it }.drawWithContent {
        if (lifts.held != lift.whose) return@drawWithContent drawContent()
        val picture = lift.picture ?: context.createGraphicsLayer().also { lift.picture = it }
        picture.record { this@drawWithContent.drawContent() }
        drawLayer(picture)
    }
}

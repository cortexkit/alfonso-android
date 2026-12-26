package io.cortexkit.alfonso.ui

import android.graphics.BlurMaskFilter
import android.graphics.Canvas
import android.graphics.NinePatch
import android.graphics.Paint
import android.graphics.Rect
import androidx.compose.foundation.IndicationNodeFactory
import androidx.compose.foundation.interaction.FocusInteraction
import androidx.compose.foundation.interaction.InteractionSource
import androidx.compose.foundation.interaction.PressInteraction
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.ContentDrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.node.DelegatableNode
import androidx.compose.ui.node.DrawModifierNode
import androidx.compose.ui.node.invalidateDraw
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.core.graphics.createBitmap
import androidx.core.graphics.withClip
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.util.concurrent.ConcurrentHashMap
import kotlin.math.ceil
import kotlin.math.roundToInt
import kotlinx.coroutines.launch

/** Which piece of a card something is. A long card is one item of the list for each of its rows, and together they look like one. */
internal enum class Piece(val isFirst: Boolean, val isLast: Boolean) { Whole(true, true), First(true, false), Middle(false, false), Last(false, true) }

internal enum class Shadow(val down: Dp, val sigma: Dp, val strength: Float, val room: Dp) {
    /** Below cards and round buttons. */
    Card(3.dp, 5.dp, 0.047f, 18.dp),

    /** Below what floats over the page. */
    Floating(10.dp, 15.dp, 0.2f, 54.dp),
}

/**
 * The back of a card: its shadow, its color and the thin line around it, as one prepared picture that stretches in the middle. Android's own
 * shadow would be computed again whenever something below it moves, and that's what a cheap phone can't do in a fling.
 */
internal fun Modifier.cardBack(
    look: Look, radius: Dp = 18.dp, shadow: Shadow = Shadow.Card, piece: Piece = Piece.Whole, fill: Color = look.colors.card, line: Color = look.colors.hairline,
): Modifier = drawWithCache {
    val kind = CardPicture.Kind(
        fill.toArgb(), line.toArgb(), 0.75.dp.toPx(), radius.roundToPx(),
        // In the dark look a shadow can't be seen.
        if (look.isDark) null else shadow, density,
    )
    val picture = CardPicture.of(kind)
    val room = picture.room
    // A piece draws the whole card higher than it is and cuts it off where the next piece goes on.
    val beyond = room + radius.roundToPx() * 2
    val area = Rect(
        -room, if (piece.isFirst) -room else -beyond, size.width.roundToInt() + room,
        size.height.roundToInt() + if (piece.isLast) room else beyond,
    )
    val visible = Rect(-room, if (piece.isFirst) -room else 0, size.width.roundToInt() + room, size.height.roundToInt() + if (piece.isLast) room else 0)
    onDrawBehind {
        drawIntoCanvas { canvas ->
            val android = canvas.nativeCanvas
            if (piece == Piece.Whole) return@drawIntoCanvas picture.draw(android, area)
            android.withClip(visible) { picture.draw(android, area) }
        }
    }
}

internal class CardPicture(private val patch: NinePatch, val room: Int) {
    fun draw(canvas: Canvas, area: Rect) = patch.draw(canvas, area)

    data class Kind(val fill: Int, val line: Int, val lineWidth: Float, val radius: Int, val shadow: Shadow?, val density: Float)

    companion object {
        private val made = ConcurrentHashMap<Kind, CardPicture>()

        fun of(kind: Kind): CardPicture = made.getOrPut(kind) { make(kind) }

        /** That of an ordinary card. */
        fun of(look: Look, radius: Dp, density: Density): CardPicture = with(density) {
            of(Kind(look.colors.card.toArgb(), look.colors.hairline.toArgb(), 0.75.dp.toPx(), radius.roundToPx(), if (look.isDark) null else Shadow.Card, this.density))
        }

        private fun make(kind: Kind): CardPicture {
            val room = kind.shadow?.let { ceil(it.room.value * kind.density).toInt() } ?: 1
            // The corners, the room for the shadow, and one pixel in the middle that stretches.
            val edge = room + kind.radius
            val size = 2 * edge + 1
            val bitmap = createBitmap(size, size)
            val canvas = Canvas(bitmap)
            val from = room.toFloat()
            val to = (size - room).toFloat()
            val radius = kind.radius.toFloat()
            val paint = Paint(Paint.ANTI_ALIAS_FLAG)
            kind.shadow?.let {
                val down = it.down.value * kind.density
                paint.color = Color.Black.copy(alpha = it.strength).toArgb()
                // Android turns the radius into the width of the blur by this formula, and the pictures were made with the width.
                paint.maskFilter = BlurMaskFilter((it.sigma.value * kind.density - 0.5f) / 0.57735f, BlurMaskFilter.Blur.NORMAL)
                canvas.drawRoundRect(from, from + down, to, to + down, radius, radius, paint)
                paint.maskFilter = null
            }
            paint.color = kind.fill
            canvas.drawRoundRect(from, from, to, to, radius, radius, paint)
            paint.color = kind.line
            paint.style = Paint.Style.STROKE
            paint.strokeWidth = kind.lineWidth
            val half = kind.lineWidth / 2
            canvas.drawRoundRect(from + half, from + half, to - half, to - half, radius - half, radius - half, paint)
            return CardPicture(NinePatch(bitmap, stretchingAt(edge)), room)
        }

        /** Android's own description of such a picture, as its tools write it: one column and one row that stretch, and no known colors. */
        private fun stretchingAt(edge: Int): ByteArray {
            val bytes = ByteBuffer.allocate(32 + 4 * 4 + 9 * 4).order(ByteOrder.nativeOrder())
            bytes.put(1).put(2).put(2).put(9)
            repeat(7) { bytes.putInt(0) }
            repeat(2) { bytes.putInt(edge).putInt(edge + 1) }
            repeat(9) { bytes.putInt(1) }
            return bytes.array()
        }
    }
}

/** One of the pieces of a flat area with round corners. It's drawn beyond the piece, where the next one goes on, and cut off there. */
internal fun Modifier.box(fill: Color, radius: Dp, piece: Piece): Modifier = drawBehind {
    val corner = radius.toPx()
    val above = if (piece.isFirst) 0f else corner
    val below = if (piece.isLast) 0f else corner
    clipRect { drawRoundRect(fill, Offset(0f, -above), Size(size.width, size.height + above + below), CornerRadius(corner)) }
}

/**
 * A flat area with round corners and perhaps a line around it, drawn inside of its edge.
 *
 * @param inside so much stays free above and below, for something that is touched a little higher than it's seen.
 */
internal fun Modifier.box(fill: Color, radius: Dp, line: Color = Color.Unspecified, width: Dp = 0.75.dp, inside: Dp = 0.dp): Modifier = drawWithCache {
    val free = inside.toPx()
    val area = Size(size.width, size.height - 2 * free)
    val corner = CornerRadius(minOf(radius.toPx(), area.minDimension / 2))
    val stroke = width.toPx()
    onDrawBehind {
        drawRoundRect(fill, Offset(0f, free), area, corner)
        if (line != Color.Unspecified) {
            drawRoundRect(
                line, Offset(stroke / 2, free + stroke / 2), Size(area.width - stroke, area.height - stroke),
                CornerRadius((corner.x - stroke / 2).coerceAtLeast(0f)), Stroke(stroke),
            )
        }
    }
}

/** The line between two rows of a card, 16 from its sides. */
internal fun Modifier.lineAbove(color: Color, inside: Dp = 16.dp): Modifier = drawWithCache {
    val from = inside.toPx()
    val width = 0.75.dp.toPx()
    onDrawBehind { drawLine(color, Offset(from, width / 2), Offset(size.width - from, width / 2), width) }
}

/**
 * How something looks while a finger is on it, or while the keys of a keyboard are at it: a little of the ink over it.
 *
 * @param inside how far from the edge it ends. In the row of a card it stays away from the card's round corners, so nothing has to be cut off.
 */
internal data class PressedIndication(private val ink: Color, private val corner: Dp = 0.dp, private val inside: Dp = 0.dp) : IndicationNodeFactory {
    override fun create(interactionSource: InteractionSource): DelegatableNode = PressedNode(interactionSource, ink, corner, inside)

    fun with(corner: Dp, inside: Dp) = copy(corner = corner, inside = inside)
}

private class PressedNode(private val source: InteractionSource, private val ink: Color, private val corner: Dp, private val inside: Dp) :
    Modifier.Node(), DrawModifierNode {
    private var isPressed = false
    private var isFocused = false

    override fun onAttach() {
        coroutineScope.launch {
            var presses = 0
            var focuses = 0
            source.interactions.collect {
                when (it) {
                    is PressInteraction.Press -> presses++
                    is PressInteraction.Release, is PressInteraction.Cancel -> presses--
                    is FocusInteraction.Focus -> focuses++
                    is FocusInteraction.Unfocus -> focuses--
                }
                if (isPressed != presses > 0 || isFocused != focuses > 0) {
                    isPressed = presses > 0
                    isFocused = focuses > 0
                    invalidateDraw()
                }
            }
        }
    }

    override fun ContentDrawScope.draw() {
        drawContent()
        if (!isPressed && !isFocused) return
        val edge = inside.toPx()
        val area = Size(size.width - 2 * edge, size.height - 2 * edge)
        drawRoundRect(ink.copy(alpha = if (isPressed) 0.08f else 0.05f), Offset(edge, edge), area, CornerRadius(minOf(corner.toPx(), area.minDimension / 2)))
    }
}

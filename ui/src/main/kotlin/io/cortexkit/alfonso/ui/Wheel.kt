package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/**
 * Something is under way. All wheels turn by the system's clock, so two of them on one page turn together. With "Remove animations" they
 * stand still. TalkBack hears of it from the words beside it.
 *
 * @param size 14 beside words, 24 alone.
 */
@Composable
fun Wheel(size: Dp = 14.dp) = Wheel(size, colors.hairline, colors.soft)

@Composable
internal fun Wheel(size: Dp, ring: Color, front: Color) {
    val moving = rememberMoving()
    // The time is only read while drawing, so a turn neither composes nor measures anything.
    Spacer(
        moving.seen.size(size).drawBehind {
            val width = 2.dp.toPx()
            val box = Size(this.size.width - width, this.size.height - width)
            val at = Offset(width / 2, width / 2)
            drawArc(ring, 0f, 360f, useCenter = false, at, box, style = Stroke(width))
            drawArc(front, (moving.time % TURN) * 360f / TURN - 135f, 90f, useCenter = false, at, box, style = Stroke(width, cap = StrokeCap.Butt))
        },
    )
}

/** So many milliseconds for one turn. */
private const val TURN = 900L

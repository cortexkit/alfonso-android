package io.cortexkit.alfonso.ui

import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animate
import androidx.compose.animation.core.spring
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.awaitHorizontalTouchSlopOrCancellation
import androidx.compose.foundation.gestures.horizontalDrag
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.positionChange
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch

/**
 * A finger pulls all rows of a [TalkPage] to the side, and when each was said comes in from the edge beside it. Letting go lets them slide back.
 * Nothing is measured for it, and no row changes its height.
 *
 * Only a pull away from the page before this one counts, one that begins inside the page and goes more to the side than up or down. What lies in a row
 * and moves sideways by itself, such as a long line of code, has the finger first.
 */
@Stable
class TalkSlide internal constructor(private val scope: CoroutineScope, private val isFromRight: Boolean) {
    /** How far the rows are out of their place, in pixels. Read only where they are placed. */
    internal var by by mutableFloatStateOf(0f)
        private set

    /** Something of the times can be seen, so the rows have to have them. */
    internal val isOut by derivedStateOf { by > 0f }
    private var back: Job? = null

    internal val touches = Modifier.pointerInput(this) {
        val room = TIMES.toPx()
        val side = if (isFromRight) 1 else -1
        awaitEachGesture {
            val down = awaitFirstDown(requireUnconsumed = false)
            val pull = awaitHorizontalTouchSlopOrCancellation(down.id) { change, over -> if (over * side > 0) change.consume() } ?: return@awaitEachGesture
            back?.cancel()
            // From where the rows are by now, when they were still on their way back.
            var pulled = by
            try {
                horizontalDrag(pull.id) { change ->
                    pulled = (pulled + change.positionChange().x * side).coerceAtLeast(0f)
                    // As far as the finger up to the room of the times, and beyond that a third of it, so that somebody feels the end.
                    by = if (pulled <= room) pulled else room + (pulled - room) / 3
                    change.consume()
                }
            } finally {
                back = scope.launch { animate(by, 0f, animationSpec = spring(Spring.DampingRatioLowBouncy + 0.6f, Spring.StiffnessMediumLow)) { now, _ -> by = now.coerceAtLeast(0f) } }
            }
        }
    }

    internal companion object {
        /** Room for the widest time: a date above the time of day. */
        val TIMES = 76.dp
        val GAP = 8.dp
    }
}

@Composable
fun rememberTalkSlide(): TalkSlide {
    val scope = rememberCoroutineScope()
    val isFromRight = LocalLayoutDirection.current == LayoutDirection.Rtl
    return remember(scope, isFromRight) { TalkSlide(scope, isFromRight) }
}

/**
 * A row that goes along with the [slide].
 *
 * @param time when it was said. Null for one that has no time. TalkBack doesn't hear of it here: whoever has the row says it with the words.
 */
@Composable
fun SlidingRow(slide: TalkSlide, time: Words?, content: @Composable () -> Unit) {
    val isOut = slide.isOut && time != null
    val isFromRight = LocalLayoutDirection.current == LayoutDirection.Rtl
    Layout({
        Box { content() }
        if (isOut) Box(Modifier.width(TalkSlide.TIMES - TalkSlide.GAP * 2).clearAndSetSemantics {}, Alignment.CenterEnd) { Text(time, TextLook.meta, colors.soft, align = TextAlign.End) }
    }) { measurables, constraints ->
        val row = measurables.first().measure(constraints)
        // A time of two lines beside a very low row reaches a little above and below it, and that's better than a row that grows.
        val its = measurables.getOrNull(1)?.measure(Constraints())
        layout(row.width, row.height) {
            val side = if (isFromRight) 1 else -1
            row.placeWithLayer(0, 0) { translationX = slide.by * side }
            its?.placeWithLayer(if (isFromRight) -its.width - TalkSlide.GAP.roundToPx() else row.width + TalkSlide.GAP.roundToPx(), (row.height - its.height) / 2) {
                translationX = slide.by * side
            }
        }
    }
}

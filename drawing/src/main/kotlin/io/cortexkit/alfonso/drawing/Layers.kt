@file:OptIn(ExperimentalComposeUiApi::class)

package io.cortexkit.alfonso.drawing

import android.graphics.Color
import android.graphics.Paint
import android.graphics.RectF
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.systemGestureExclusion
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.input.pointer.pointerInteropFilter
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalViewConfiguration
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.IntSize
import io.cortexkit.alfonso.ui.BlackRoom

// Three layers, one over the other, and each of them is only drawn when something of its own has changed: the photo when it's moved, the
// finished marks when one was added, and the mark that is being drawn with each point, within its own rectangle. So the weakest phone draws only
// that rectangle while a finger moves.

private val smooth = Paint(Paint.FILTER_BITMAP_FLAG)
private val white = Paint().apply { color = Color.WHITE }

/** Tells [looking] how large the page is, before anything on it is drawn. */
internal fun Modifier.measures(looking: Looking, room: BlackRoom, paper: (Room) -> Paper?) = layout { measurable, constraints ->
    val between = room.between.let { Room(it.left, it.top, it.right, it.bottom) }
    val page = IntSize(constraints.maxWidth, constraints.maxHeight)
    // It reads where the photo is, too, and the page must not be measured again whenever that changes.
    paper(between)?.let { Snapshot.withoutReadObservation { looking.fits(it, page, between) } }
    val placed = measurable.measure(constraints)
    layout(placed.width, placed.height) { placed.place(0, 0) }
}

/** The photo, or white paper when there's none. */
@Composable
internal fun PhotoLayer(looking: Looking, photo: Shown?) = Spacer(
    Modifier.fillMaxSize().graphicsLayer().drawBehind {
        val frame = looking.frame ?: return@drawBehind
        val view = looking.view ?: return@drawBehind
        drawIntoCanvas {
            val area = RectF(view.x, view.y, view.x(frame.paper.wide.toFloat()), view.y(frame.paper.high.toFloat()))
            // As in the file: what lets something through lies on white.
            if (photo == null || photo.bitmap.hasAlpha()) it.nativeCanvas.drawRect(area, white)
            if (photo != null) it.nativeCanvas.drawBitmap(photo.bitmap, null, area, smooth)
        }
    },
)

@Composable
internal fun FinishedLayer(desk: Desk) = Spacer(
    Modifier.fillMaxSize().graphicsLayer().drawBehind {
        desk.painted
        val view = desk.view ?: return@drawBehind
        val finished = desk.finished(view) ?: return@drawBehind
        drawIntoCanvas {
            val room = finished.room
            if (finished.view == view) return@drawIntoCanvas it.nativeCanvas.drawBitmap(finished.bitmap, room.left.toFloat(), room.top.toFloat(), null)
            val larger = view.scale / finished.view.scale
            val left = view.x + (room.left - finished.view.x) * larger
            val top = view.y + (room.top - finished.view.y) * larger
            it.nativeCanvas.drawBitmap(finished.bitmap, null, RectF(left, top, left + room.width * larger, top + room.height * larger), smooth)
        }
    },
)

@Composable
internal fun LiveLayer(desk: Desk) = Spacer(
    // As large as the rectangle and not as the page: Android then draws nothing outside of it.
    Modifier.layout { measurable, constraints ->
        val room = desk.liveRoom
        val placed = measurable.measure(Constraints.fixed(room?.width ?: 0, room?.height ?: 0))
        layout(constraints.maxWidth, constraints.maxHeight) { placed.place(room?.left ?: 0, room?.top ?: 0) }
    }.graphicsLayer(clip = true).drawBehind {
        desk.liveChanged
        val room = desk.liveRoom ?: return@drawBehind
        drawIntoCanvas { desk.drawsLive(it.nativeCanvas, room) }
    },
)

/** The fingers and the pen. At its sides Android's own gesture for "back" would take lines away that begin at the photo's edge. */
@Composable
internal fun Modifier.hears(means: Means, draws: Boolean, isOpen: () -> Boolean): Modifier {
    val still = LocalViewConfiguration.current.touchSlop
    val hand = remember(means, still) { Hand(still, draws, means) }
    val gestures = if (draws) systemGestureExclusion() else this
    return gestures.pointerInteropFilter {
        if (isOpen()) hand.hears(it) else hand.lost().let { true }
    }
}

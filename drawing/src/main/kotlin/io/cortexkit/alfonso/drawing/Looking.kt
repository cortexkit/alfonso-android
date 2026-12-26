package io.cortexkit.alfonso.drawing

import android.os.Build
import android.view.MotionEvent
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.unit.IntSize

/** How a photo lies on the page, and how two fingers move it and make it larger. */
@Stable
internal open class Looking {
    /** Null until the photo is read and the page is measured. */
    var frame by mutableStateOf<Frame?>(null)
        private set
    var view by mutableStateOf<View?>(null)
        private set

    /** The whole page in pixels. The photo can lie below the bars, too, once it's larger than the room between them. */
    var page = IntSize.Zero
        private set

    /** Comes with each measuring of the page. Only when something has changed there's something to do. */
    open fun fits(paper: Paper, page: IntSize, room: Room) {
        val next = Frame(paper, room)
        val before = frame
        if (before == next && page == this.page) return
        this.page = page
        val seen = view
        view = if (before == null || seen == null || before.paper != paper) next.fit else next.like(before, seen)
        frame = next
        rests()
    }

    fun moves(byX: Float, byY: Float, larger: Float, aroundX: Float, aroundY: Float) {
        view = frame?.moved(view ?: return, byX, byY, larger, aroundX, aroundY) ?: return
    }

    /** The photo lies still again, perhaps in another size. */
    open fun rests() = Unit
}

/** Android's own events for [Hand], with all the places between two of them. */
internal fun Hand.hears(event: MotionEvent): Boolean {
    val at = event.actionIndex
    val id = event.getPointerId(at)
    when (event.actionMasked) {
        MotionEvent.ACTION_DOWN, MotionEvent.ACTION_POINTER_DOWN -> {
            val tool = event.getToolType(at)
            down(id, event.getX(at), event.getY(at), event.eventTime, tool == MotionEvent.TOOL_TYPE_STYLUS || tool == MotionEvent.TOOL_TYPE_ERASER)
        }
        MotionEvent.ACTION_MOVE -> {
            for (one in 0 until event.pointerCount) {
                val its = event.getPointerId(one)
                if (!isDrawing(its)) continue
                // A phone asks its glass more often than it draws. Without the places between, a quick circle has corners.
                for (step in 0 until event.historySize) drew(its, event.getHistoricalX(one, step), event.getHistoricalY(one, step))
                drew(its, event.getX(one), event.getY(one))
            }
            moved { its -> event.findPointerIndex(its).takeIf { it >= 0 }?.let { event.getX(it) to event.getY(it) } }
        }
        MotionEvent.ACTION_UP, MotionEvent.ACTION_POINTER_UP -> {
            drew(id, event.getX(at), event.getY(at))
            // Before Android 13 it takes back all fingers together, with ACTION_CANCEL.
            up(id, isTakenBack = Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU && event.flags and MotionEvent.FLAG_CANCELED != 0)
        }
        MotionEvent.ACTION_CANCEL -> lost()
    }
    return true
}

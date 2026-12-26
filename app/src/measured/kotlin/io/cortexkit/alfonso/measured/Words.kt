package io.cortexkit.alfonso.measured

import android.graphics.Bitmap
import android.graphics.Rect
import android.os.Handler
import android.os.Looper
import android.view.PixelCopy
import android.view.View
import android.view.ViewGroup
import android.view.ViewTreeObserver
import android.view.Window
import androidx.compose.ui.node.RootForTest
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import kotlin.math.roundToInt

/**
 * Finds the first frame in which some words are on the display. That's asked in two ways: whether TalkBack would find them inside of the window, and
 * whether something is drawn at their place. The second one is needed because a page can have its rows for a while before it shows them.
 *
 * Looking costs the main thread some milliseconds. So nothing is looked at before [isReady], which says that the core has given the page something
 * to show, and then only after a frame and never inside of one.
 *
 * @param found gets the moment at which that frame was handed to the display, in nanoseconds of `System.nanoTime`.
 */
internal class Words(
    private val window: Window, private val isReady: () -> Boolean, private val isIt: (String) -> Boolean, private val found: (Long) -> Unit,
) : ViewTreeObserver.OnPreDrawListener {
    private val root = window.decorView
    private val main = Handler(Looper.getMainLooper())
    private var isOver = false
    private var isLooking = false

    /** When the last frame was handed over. Android says it on a thread of its own. */
    @Volatile private var handedOver = 0L

    fun begin() = root.viewTreeObserver.addOnPreDrawListener(this)

    fun end() {
        if (isOver) return
        isOver = true
        root.viewTreeObserver.removeOnPreDrawListener(this)
    }

    override fun onPreDraw(): Boolean {
        if (isReady()) {
            root.viewTreeObserver.registerFrameCommitCallback {
                handedOver = System.nanoTime()
                main.post(::look)
            }
        }
        return true
    }

    private fun look() {
        if (isOver || isLooking) return
        val place = root.composed().firstNotNullOfOrNull { placeOf(it.semanticsOwner.unmergedRootSemanticsNode) } ?: return
        val picture = Bitmap.createBitmap(place.width(), place.height(), Bitmap.Config.ARGB_8888)
        isLooking = true
        val asked = runCatching {
            PixelCopy.request(window, place, picture, { result ->
                isLooking = false
                // The copy shows the newest frame. That can be a later one than the one that was looked at, so its time counts.
                val at = handedOver
                if (isOver) return@request
                if (result == PixelCopy.SUCCESS && picture.hasSomething()) {
                    end()
                    found(at)
                } else {
                    // Perhaps this was the last frame for now, and nothing else would look again.
                    main.postDelayed(::look, AGAIN_MS)
                }
            }, main)
        }
        // The window has no picture yet.
        if (asked.isFailure) isLooking = false
    }

    private fun placeOf(node: SemanticsNode): Rect? {
        val said = node.config.getOrNull(SemanticsProperties.Text).orEmpty().map { it.text } + node.config.getOrNull(SemanticsProperties.ContentDescription).orEmpty()
        if (said.any(isIt)) {
            // Only the part that no edge cuts off. Something that stands beside the window on the next page has none.
            val part = node.boundsInWindow
            val place = Rect(part.left.roundToInt(), part.top.roundToInt(), part.right.roundToInt(), part.bottom.roundToInt())
            // Less than a tenth of the width is only the edge of a page that is still being pushed in.
            if (place.intersect(0, 0, root.width, root.height) && place.width() >= root.width / 10 && place.height() > 0) return place
        }
        return node.children.firstNotNullOfOrNull(::placeOf)
    }

    private companion object {
        const val AGAIN_MS = 8L
    }
}

/** Every part of the window that Compose draws. */
private fun View.composed(): Sequence<RootForTest> = sequence {
    if (this@composed is RootForTest) yield(this@composed)
    if (this@composed is ViewGroup) for (at in 0 until childCount) yieldAll(getChildAt(at).composed())
}

/** Whether there's a light and a dark spot in it. Bare paper has only one of them, and so has a page that is still hidden. */
private fun Bitmap.hasSomething(): Boolean {
    val pixels = IntArray(width * height)
    getPixels(pixels, 0, width, 0, 0, width, height)
    var least = 255
    var most = 0
    for (pixel in pixels) {
        // Green is the largest part of what the eye takes for light.
        val light = pixel shr 8 and 0xff
        if (light < least) least = light
        if (light > most) most = light
    }
    return most - least > 60
}

package io.cortexkit.alfonso.viewer

import android.app.UiAutomation
import android.content.Context
import android.content.res.Configuration
import android.graphics.Color
import android.os.Debug
import android.os.SystemClock
import android.view.MotionEvent
import android.view.Surface
import android.view.ViewConfiguration
import android.widget.FrameLayout
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.cortexkit.alfonso.viewer.pdf.DrawnPicture
import io.cortexkit.alfonso.viewer.pdf.PdfPlace
import io.cortexkit.alfonso.viewer.pdf.PdfState
import io.cortexkit.alfonso.viewer.pdf.PdfView
import java.util.concurrent.CopyOnWriteArrayList
import kotlin.math.abs
import kotlin.math.roundToInt
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class PdfOnPhoneTest {
    private val pictures = CopyOnWriteArrayList<DrawnPicture>()

    @Before
    fun start() {
        openPage()
    }

    @After
    fun tidyUp() {
        instrumentation.uiAutomation.setRotation(UiAutomation.ROTATION_UNFREEZE)
        onMain { ViewerPage.page!!.pdf?.close() }
    }

    private fun show(place: PdfPlace = PdfPlace()): PdfView {
        val view = onMain { ViewerPage.page!!.showPdf(sample("300-pages.pdf"), place) { onPicture = pictures::add } }
        view.settle()
        return view
    }

    private fun PdfView.settle() = waitUntil("everything visible is drawn, now $state") { onMain { isComplete } }

    /** Reads the number of the page that is the first one below the upper edge, from the ten squares on it. */
    private fun PdfView.numberOnTheScreen(place: PdfPlace): Int {
        val corner = IntArray(2)
        onMain { getLocationOnScreen(corner) }
        val picture = screenshot()
        val scale = width * place.zoom / 595f
        val left = width / 2f - place.across * width * place.zoom
        val top = -place.down * 842 * scale
        return (0 until 10).sumOf { bit ->
            val color = picture.getPixel(corner[0] + (left + (60 + 50 * bit) * scale).roundToInt(), corner[1] + (top + 70 * scale).roundToInt())
            if (Color.red(color) < 60) 1 shl bit else 0
        }
    }

    @Test
    fun theRightPageStandsWhereItShould() {
        val view = show()
        for (page in listOf(0, 7, 150, 290)) {
            onMain { view.place = PdfPlace(page) }
            view.settle()
            SystemClock.sleep(200)
            assertEquals(page, view.numberOnTheScreen(PdfPlace(page)))
            onMain { view.place = PdfPlace(page, 0.02f, 0.5f, 1.2f) }
            view.settle()
            SystemClock.sleep(200)
            assertEquals("enlarged", page, view.numberOnTheScreen(PdfPlace(page, 0.02f, 0.5f, 1.2f)))
        }
        assertEquals("the paper is white and the space between is the page's", Color.WHITE, view.colorAt(0.99f, 0.5f))
    }

    @Test
    fun threeHundredPagesFromOneEndToTheOther() {
        val view = show()
        val before = Debug.getPss()
        var most = 0
        while (onMain { view.canScrollVertically(1) }) {
            onMain { view.scrollBy(0, view.height / 3) }
            view.settle()
            onMain {
                most = maxOf(most, view.heldBytes)
                assertTrue("${view.heldBytes}", view.heldBytes <= view.mostBytes)
                val pages = view.heldPages
                assertTrue("$pages", pages.isEmpty() || pages.last() - pages.first() <= 2 + view.height / (view.width * 0.7f))
            }
        }
        waitUntil("the last ones are there, too") { pictures.any { it.page == 299 } }
        val perPage = pictures.groupingBy { it.page }.eachCount()
        assertEquals("every page", (0 until 300).toSet(), perPage.keys)
        val slowest = pictures.maxOf { it.milliseconds }
        note(
            "300 pages: ${pictures.size} pictures, $most bytes held at most, memory of the app before $before kB and after ${Debug.getPss()} kB, " +
                "${pictures.sumOf { it.milliseconds } / pictures.size} ms each, $slowest ms the slowest",
        )
        // A page of A4 has as many pictures as its height needs. The wide ones have fewer.
        val each = perPage.getValue(0)
        assertTrue("none twice: $perPage", perPage.values.all { it <= each })
    }

    @Test
    fun aQuickWayThroughWaitsForNothing() {
        val view = show()
        // As fast as a finger can throw it. Most pages are gone before anybody could draw them.
        repeat(600) {
            onMain {
                view.scrollBy(0, view.height)
                assertTrue(view.heldBytes <= view.mostBytes)
            }
        }
        view.settle()
        assertTrue(299 in onMain { view.heldPages })
        note("300 pages quickly: ${pictures.size} pictures")
        assertTrue("${pictures.size}", pictures.size < 300)
    }

    @Test
    fun nothingIsLeftWhenAndroidNeedsTheMemory() {
        val view = show()
        // Looked at in the same moment: the next page is still being drawn ahead, and while somebody looks at the view it may come.
        val held = onMain {
            ViewerPage.page!!.application.onTrimMemory(android.content.ComponentCallbacks2.TRIM_MEMORY_BACKGROUND)
            view.heldPages
        }
        assertTrue("$held", held.isEmpty())
        onMain { view.scrollBy(0, 1) }
        view.settle()
    }

    // The place

    @Test
    fun thePlaceStaysThroughTurningAndCovering() {
        val place = PdfPlace(123, 0.25f, 0.4f, 2.5f)
        show(place)
        for ((turn, orientation) in listOf(Surface.ROTATION_90 to Configuration.ORIENTATION_LANDSCAPE, Surface.ROTATION_0 to Configuration.ORIENTATION_PORTRAIT)) {
            val before = ViewerPage.page
            instrumentation.uiAutomation.setRotation(turn)
            waitUntil("a new page") { ViewerPage.page != before && ViewerPage.page!!.resources.configuration.orientation == orientation }
            val view = ViewerPage.page!!.pdf!!
            assertNotSame(before!!.pdf, view)
            view.settle()
            assertEquals(place, onMain { view.place })
        }
        waitUntil("only the last page has a process") { isolatedProcesses().size == 1 }
        pressHome()
        waitUntil("nobody sees it") { onMain { ViewerPage.page!!.pdf!!.windowVisibility != 0 } }
        openPage()
        val view = ViewerPage.page!!.pdf!!
        view.settle()
        assertEquals(place, onMain { view.place })
        assertEquals(PdfState.Open(300, 0), onMain { view.state })
    }

    // Fingers

    /** Like a page with several attachments: takes a movement sideways as soon as nobody forbids it. */
    private class Attachments(context: Context) : FrameLayout(context) {
        private var startX = 0f
        private var startY = 0f
        var taken = 0

        override fun onInterceptTouchEvent(event: MotionEvent): Boolean {
            if (event.actionMasked == MotionEvent.ACTION_DOWN) {
                startX = event.x
                startY = event.y
            }
            val across = abs(event.x - startX)
            val takes = event.pointerCount == 1 && across > ViewConfiguration.get(context).scaledTouchSlop && across > abs(event.y - startY)
            if (takes) taken++
            return takes
        }

        @Suppress("ClickableViewAccessibility")
        override fun onTouchEvent(event: MotionEvent) = true
    }

    private fun showInAttachments(): Pair<Attachments, PdfView> {
        val view = show()
        val attachments = onMain {
            val page = ViewerPage.page!!
            page.around.removeAllViews()
            Attachments(page).also {
                it.addView(view)
                page.around.addView(it)
            }
        }
        waitUntil("it's there again") { onMain { view.width > 0 && view.isAttachedToWindow } }
        view.settle()
        return attachments to view
    }

    /** Moves fingers in twenty steps from the first to the second point each. */
    private fun move(to: FrameLayout, vararg fingers: Pair<Pair<Float, Float>, Pair<Float, Float>>) {
        val start = SystemClock.uptimeMillis()
        fun send(action: Int, count: Int, step: Int) = onMain {
            val properties = Array(count) { MotionEvent.PointerProperties().apply { id = it; toolType = MotionEvent.TOOL_TYPE_FINGER } }
            val places = Array(count) { finger ->
                val (from, until) = fingers[finger]
                MotionEvent.PointerCoords().apply {
                    x = from.first + (until.first - from.first) * step / 20
                    y = from.second + (until.second - from.second) * step / 20
                    pressure = 1f
                    size = 1f
                }
            }
            val event = MotionEvent.obtain(start, SystemClock.uptimeMillis(), action, count, properties, places, 0, 0, 1f, 1f, 0, 0, android.view.InputDevice.SOURCE_TOUCHSCREEN, 0)
            to.dispatchTouchEvent(event)
            event.recycle()
        }
        send(MotionEvent.ACTION_DOWN, 1, 0)
        for (finger in 1 until fingers.size) send(MotionEvent.ACTION_POINTER_DOWN or (finger shl MotionEvent.ACTION_POINTER_INDEX_SHIFT), finger + 1, 0)
        for (step in 1..20) {
            SystemClock.sleep(8)
            send(MotionEvent.ACTION_MOVE, fingers.size, step)
        }
        // Resting before it's lifted, so that nothing flies on.
        SystemClock.sleep(200)
        send(MotionEvent.ACTION_MOVE, fingers.size, 20)
        for (finger in fingers.size - 1 downTo 1) send(MotionEvent.ACTION_POINTER_UP or (finger shl MotionEvent.ACTION_POINTER_INDEX_SHIFT), finger + 1, 20)
        send(MotionEvent.ACTION_UP, 1, 20)
    }

    @Test
    fun anEnlargedPageTakesTheMovementUntilItsEdge() {
        val (attachments, view) = showInAttachments()
        val width = view.width.toFloat()
        val middle = view.height / 2f

        move(attachments, (width * 0.9f to middle) to (width * 0.2f to middle))
        assertEquals("a page in its own size leaves it to the attachments", 1, attachments.taken)
        val before = onMain { view.place }
        move(attachments, (width / 2 to middle * 1.5f) to (width / 2 + 5 to middle * 0.5f))
        assertEquals("up and down is the page's", 1, attachments.taken)
        assertTrue(onMain { view.place.down } > before.down)

        move(attachments, (width * 0.45f to middle) to (width * 0.1f to middle), (width * 0.55f to middle) to (width * 0.9f to middle))
        val zoom = onMain { view.place.zoom }
        assertTrue("$zoom", zoom in 1.5f..5f)
        assertEquals(1, attachments.taken)

        var across = onMain { view.place.across }
        move(attachments, (width * 0.6f to middle) to (width * 0.4f to middle))
        assertTrue("it moves", onMain { view.place.across } > across)
        assertEquals(1, attachments.taken)

        var movements = 0
        while (attachments.taken == 1) {
            across = onMain { view.place.across }
            assertTrue("the edge comes at some time", movements++ < 30)
            move(attachments, (width * 0.8f to middle) to (width * 0.3f to middle))
            if (attachments.taken == 1) assertTrue("each movement before has moved the page", onMain { view.place.across } > across)
        }
        assertTrue("it was at the edge", !onMain { view.canScrollHorizontally(1) })
        move(attachments, (width * 0.3f to middle) to (width * 0.8f to middle))
        assertEquals("back into the page is the page's", 2, attachments.taken)

        // Two fingers together again: its own size.
        move(attachments, (width * 0.05f to middle) to (width * 0.48f to middle), (width * 0.95f to middle) to (width * 0.52f to middle))
        view.settle()
        assertEquals(1f, onMain { view.place.zoom })
    }

    @Test
    fun aThrowGoesOnAndStops() {
        val view = show()
        val told = CopyOnWriteArrayList<String>()
        onMain {
            view.listener = object : PdfView.Listener {
                override fun onState(state: PdfState) = Unit
                override fun onPlace(place: PdfPlace) {
                    told += "place"
                }

                override fun onMoving(page: Int, pages: Int) {
                    told += "$page of $pages"
                }
            }
        }
        // The times are written into the events, so that a busy computer doesn't turn a throw into a slow movement.
        val atTheEnd = onMain {
            val start = SystemClock.uptimeMillis()
            fun send(action: Int, step: Int) = MotionEvent.obtain(start, start + 8 * step, action, view.width / 2f, view.height * (0.8f - 0.05f * step), 0).let {
                view.dispatchTouchEvent(it)
                it.recycle()
            }
            send(MotionEvent.ACTION_DOWN, 0)
            for (step in 1..10) send(MotionEvent.ACTION_MOVE, step)
            send(MotionEvent.ACTION_UP, 10)
            view.place
        }
        waitUntil("it goes on") { onMain { view.place } != atTheEnd }
        var last: PdfPlace? = null
        waitUntil("it stops") {
            val now = onMain { view.place }
            val stands = now == last
            last = now
            SystemClock.sleep(200)
            stands
        }
        view.settle()
        assertEquals("the page is told while it moves, and the place at the end: $told", "1 of 300", told.first())
        assertEquals("$told", listOf(told.size - 1), told.indices.filter { told[it] == "place" })
        assertEquals("$told", told.distinct(), told)
        assertTrue("$told", told.size > 2)
    }
}

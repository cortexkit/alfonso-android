package io.cortexkit.alfonso.viewer.pdf

import android.annotation.SuppressLint
import android.content.ComponentCallbacks2
import android.content.Context
import android.content.Intent
import android.content.res.Configuration
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Rect
import android.os.Bundle
import android.os.ParcelFileDescriptor
import android.util.AttributeSet
import android.view.GestureDetector
import android.view.MotionEvent
import android.view.ScaleGestureDetector
import android.view.View
import android.view.ViewConfiguration
import android.view.accessibility.AccessibilityNodeInfo
import android.widget.OverScroller
import io.cortexkit.alfonso.viewer.R
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt

/** A page that is hardly enlarged was meant to go back to its own size. */
private const val HARDLY_ENLARGED = 1.03f

/** Measuring pages that nobody sees yet waits until nothing has moved for so long. */
private const val REST_MILLISECONDS = 300L

private const val MOST_BYTES = 24 * 1024 * 1024
private const val LEAST_BYTES = 16 * 1024 * 1024

/**
 * Shows a PDF: its pages one below the other, as wide as the view, enlarged with two fingers up to five times.
 *
 * No byte of the PDF is read in this process. Another process, which may do nothing else, draws the pages ([PdfService]),
 * and it can end or hang without any harm to the app. It exists while a PDF is open and this view is in a window.
 *
 * The view shows no words. The page around says what [state] means. The padding of the view is room that something else
 * covers, like the bars of the system: the PDF is drawn below it, but its first and last lines can be moved out of it.
 * Like every view it belongs to the main thread, and [listener] is called there.
 */
class PdfView @JvmOverloads constructor(context: Context, attributes: AttributeSet? = null) : View(context, attributes) {
    interface Listener {
        /** Said each time the state changes. Before the first time it is [PdfState.Closed]. */
        fun onState(state: PdfState)

        /** The person has moved the PDF, and it stands still now. The time to write [place] down. */
        fun onPlace(place: PdfPlace) {}

        /**
         * The PDF is moving, and this page is in the middle of the view, counted from 1. Said when a movement begins and
         * each time another page comes there. It ends with [onPlace].
         */
        fun onMoving(page: Int, pages: Int) {}
    }

    var listener: Listener? = null

    var state: PdfState = PdfState.Closed
        private set(new) {
            if (new == field) return
            field = new
            listener?.onState(new)
        }

    /** Where the person is. It can be read at any time, also before the PDF is open, and set to go somewhere else. */
    var place: PdfPlace
        get() = layout?.place ?: wish
        set(new) {
            wish = new
            layout?.goTo(new)
            stopMoving()
            takeSharpWidth()
            refresh()
        }

    /**
     * The most memory that pictures of this PDF may take: 24 MB, unless other pictures of the page need some of it, and
     * never less than 16 MB. What is needed to get them from the other process is counted, too. With less, pages that
     * will come next aren't drawn ahead, and enlarged ones are a little less sharp.
     */
    var mostBytes = MOST_BYTES
        set(new) {
            field = new.coerceIn(LEAST_BYTES, MOST_BYTES)
            takeSizes()
            refresh()
        }

    /** For trying out a phone: is called on the main thread after each picture. */
    var onPicture: ((DrawnPicture) -> Unit)? = null

    /** Called for each new process. Tests put a service in its place that misbehaves. */
    internal var service = { Intent(context, PdfService::class.java) }

    /** The PDF that is open. It belongs to this view. */
    private var source: ParcelFileDescriptor? = null
    private var wish = PdfPlace()
    private var layout: PdfLayout? = null
    private var reader: PdfReader? = null
    private val shelf = Shelf<Bitmap>({ mostBytes - BYTES_ON_THE_WAY }, Bitmap::recycle)

    /** What this view holds of the PDF now, in bytes. */
    internal val heldBytes get() = shelf.bytes + if (reader == null) 0 else BYTES_ON_THE_WAY
    internal val heldPages get() = shelf.held.map { it.piece.page }.toSortedSet()
    internal val isComplete get() = layout != null && lastPlan?.let { it.unmeasured < 0 && it.visible.all(shelf::contains) } == true
    private var lastPlan: Plan? = null

    private var sizes: Sizes? = null

    /** How wide an enlarged page is drawn. 0 when nothing is enlarged. */
    private var sharpWidth = 0

    /** How the piece is cut that is on its way. The person may enlarge the page before it's there. */
    private var asked: Cut? = null

    private var isShown = false
    private val gap = resources.getDimension(R.dimen.viewer_pdf_gap)
    private val paper = Paint().apply { color = Color.WHITE }
    private val picture = Paint(Paint.FILTER_BITMAP_FLAG)
    private val area = Rect()

    init {
        // Android could otherwise turn a white page dark at night.
        isForceDarkAllowed = false
        isFocusable = true
    }

    /**
     * Opens a PDF. The view owns [file] from now on and closes it.
     *
     * @param file must be open only for reading, and must be a real file whose bytes are all there.
     * @param place where to begin, for somebody who was here before.
     */
    fun open(file: ParcelFileDescriptor, place: PdfPlace = PdfPlace()) {
        close()
        source = file
        wish = place
        state = PdfState.Opening
        startReading()
    }

    /** Lets go of the PDF, all its pictures and the process that has read it. */
    fun close() {
        letGo()
        state = PdfState.Closed
    }

    private fun letGo() {
        stopReading()
        source?.close()
        source = null
        wish = place
        layout = null
        sizes = null
        sharpWidth = 0
        invalidate()
    }

    private fun startReading() {
        val file = source ?: return
        if (!isAttachedToWindow || reader != null) return
        reader = PdfReader(context.applicationContext, file, service, answers).also { it.open() }
    }

    private fun stopReading() {
        stopMoving()
        removeCallbacks(measureAhead)
        reader?.close()
        reader = null
        shelf.clear()
        lastPlan = null
    }

    private val answers = object : PdfReader.Listener {
        override fun onPages(pages: Int) {
            // The view may have left its window and come back meanwhile. Then its pages are known already.
            if (layout?.count != pages) layout = PdfLayout(pages, gap, place)
            resizeLayout()
            state = PdfState.Open(pages, layout!!.unreadable)
        }

        override fun onMeasured(from: Int, sizes: IntArray) {
            layout!!.measured(from, sizes)
            tellUnreadable()
            invalidate()
        }

        override fun onDrawn(piece: Piece, picture: Bitmap?, milliseconds: Long) {
            val layout = layout!!
            if (picture == null) {
                layout.markUnreadable(piece.page)
                return tellUnreadable()
            }
            onPicture?.invoke(DrawnPicture(piece.page, picture.width, picture.height, milliseconds))
            // Nobody sees the view any more, and Android may have taken back the memory of all pictures since this one was asked for.
            if (!isShown) return picture.recycle()
            shelf.add(piece, asked!!, picture)
            invalidate()
        }

        override fun onFree() = refresh()

        override fun onGivenUp(state: PdfState) {
            letGo()
            this@PdfView.state = state
        }
    }

    private fun tellUnreadable() {
        state = PdfState.Open(layout!!.count, layout!!.unreadable)
    }

    private fun cut(piece: Piece) = sizes!!.cut(piece.pageWidth, layout!!.ratio(piece.page))

    /** Gives the other process the most important work that is left, if there is any. */
    private fun refresh() {
        val layout = layout ?: return
        val reader = reader ?: return
        val sizes = sizes ?: return
        if (!isShown) return
        val plan = plan(layout, sizes, sharpWidth).also { lastPlan = it }
        if (!reader.isFree) return
        removeCallbacks(measureAhead)
        if (plan.unmeasured >= 0) return reader.measure(plan.unmeasured, isAhead = false)
        // The size is still changing between two fingers, so only pages that come into view get a picture, a coarse one.
        val next = if (twoFingers.isInProgress) shelf.nextIfThereIsRoom(plan(layout, sizes, 0), ::cut) else shelf.next(plan, ::cut)
        if (next == null) {
            if (!isMoving) postDelayed(measureAhead, if (isResting) 0 else REST_MILLISECONDS)
            return
        }
        val cut = cut(next).also { asked = it }
        reader.draw(next, Part(cut.left(next.column), cut.top(next.row), cut.width(next.column), cut.height(next.row)))
    }

    /** Whether the wait before measuring ahead is over. */
    private var isResting = false

    private val measureAhead = Runnable {
        isResting = true
        val reader = reader ?: return@Runnable
        val layout = layout ?: return@Runnable
        if (!isShown || isMoving || !reader.isFree || !reader.mayMeasureAhead) return@Runnable
        val page = layout.nextUnmeasured(layout.place.page)
        if (page >= 0) reader.measure(page, isAhead = true)
    }

    // Size

    override fun onSizeChanged(width: Int, height: Int, oldWidth: Int, oldHeight: Int) = resizeLayout()

    override fun setPadding(left: Int, top: Int, right: Int, bottom: Int) {
        super.setPadding(left, top, right, bottom)
        resizeLayout()
    }

    override fun setPaddingRelative(start: Int, top: Int, end: Int, bottom: Int) {
        super.setPaddingRelative(start, top, end, bottom)
        resizeLayout()
    }

    private fun resizeLayout() {
        if (width == 0 || height == 0) return
        stopMoving()
        layout?.resize(width, height, paddingLeft, paddingTop, paddingRight, paddingBottom)
        takeSizes()
        refresh()
        invalidate()
    }

    private fun takeSizes() {
        val layout = layout ?: return
        if (layout.width == 0) return
        sizes = Sizes(layout.width, height, mostBytes - BYTES_ON_THE_WAY)
        takeSharpWidth()
    }

    private fun takeSharpWidth() {
        sharpWidth = sizes?.sharp(layout?.zoom ?: 1f) ?: 0
    }

    // Life

    override fun onAttachedToWindow() {
        super.onAttachedToWindow()
        context.applicationContext.registerComponentCallbacks(memory)
        startReading()
    }

    /** Also happens when the page around goes and forgets to close the PDF. No process stays behind. */
    override fun onDetachedFromWindow() {
        super.onDetachedFromWindow()
        context.applicationContext.unregisterComponentCallbacks(memory)
        stopReading()
    }

    override fun onVisibilityAggregated(isVisible: Boolean) {
        super.onVisibilityAggregated(isVisible)
        isShown = isVisible
        if (isVisible) refresh() else stopMoving()
    }

    private val memory = object : ComponentCallbacks2 {
        override fun onTrimMemory(level: Int) {
            if (level >= ComponentCallbacks2.TRIM_MEMORY_BACKGROUND) shelf.clear()
        }

        override fun onConfigurationChanged(configuration: Configuration) = Unit

        @Deprecated("Android calls it only before version 14.")
        override fun onLowMemory() = Unit
    }

    // Fingers

    private val scroller = OverScroller(context)
    private var scrolledX = 0
    private var scrolledY = 0
    private val sideways = SidewaysMovement(ViewConfiguration.get(context).scaledTouchSlop.toFloat())
    private var isTouched = false

    /** The page of the last [Listener.onMoving] in this movement. */
    private var toldPage = -1

    /** Whether this movement belongs to the view, to the one around it, or nobody knows yet. */
    private var isMine: Boolean? = null
    private val isMoving get() = isTouched || !scroller.isFinished

    private val oneFinger = GestureDetector(context, object : GestureDetector.SimpleOnGestureListener() {
        override fun onDown(event: MotionEvent) = true

        override fun onSingleTapUp(event: MotionEvent) = performClick()

        override fun onScroll(start: MotionEvent?, now: MotionEvent, dx: Float, dy: Float): Boolean {
            val layout = layout ?: return false
            if (isMine == null) {
                val isSideways = start != null && abs(now.x - start.x) > abs(now.y - start.y)
                isMine = !isSideways || layout.canMoveSideways(if (dx < 0) -1 else 1)
                parent?.requestDisallowInterceptTouchEvent(isMine == true)
            }
            if (isMine == false) return true
            val left = layout.moveBy(dx, dy)
            // At the edge the view around may take over. When there is none that wants to, this one just goes on.
            if (now.pointerCount == 1 && layout.isEnlarged && sideways.moved(dx, left, dy)) parent?.requestDisallowInterceptTouchEvent(false)
            moved()
            return true
        }

        override fun onFling(start: MotionEvent?, now: MotionEvent, velocityX: Float, velocityY: Float): Boolean {
            val layout = layout ?: return false
            if (isMine != true) return false
            // As a distance from here, because the place itself can be larger than the numbers that the scroller knows.
            val (toLeft, up, toRight, down) = layout.room().map { min(it, Int.MAX_VALUE / 4.0).toInt() }
            scrolledX = 0
            scrolledY = 0
            scroller.fling(0, 0, -velocityX.roundToInt(), -velocityY.roundToInt(), -toLeft, toRight, -up, down)
            postInvalidateOnAnimation()
            return true
        }
    }).apply { setIsLongpressEnabled(false) }

    private val twoFingers = ScaleGestureDetector(context, object : ScaleGestureDetector.SimpleOnScaleGestureListener() {
        override fun onScale(detector: ScaleGestureDetector): Boolean {
            val layout = layout ?: return true
            layout.zoomTo(layout.zoom * detector.scaleFactor, detector.focusX, detector.focusY)
            moved()
            return true
        }

        override fun onScaleEnd(detector: ScaleGestureDetector) {
            val layout = layout ?: return
            if (layout.zoom < HARDLY_ENLARGED) layout.zoomTo(1f, detector.focusX, detector.focusY)
            takeSharpWidth()
            moved()
        }
    }).apply {
        isQuickScaleEnabled = false
        isStylusScaleEnabled = false
    }

    @SuppressLint("ClickableViewAccessibility") // The detector for one finger calls performClick.
    override fun onTouchEvent(event: MotionEvent): Boolean {
        if (layout == null) return super.onTouchEvent(event)
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                scroller.abortAnimation()
                isTouched = true
                isMine = null
                sideways.start()
                // The view around would otherwise decide first, because it looks at each movement before this one does.
                if (layout!!.isEnlarged) parent?.requestDisallowInterceptTouchEvent(true)
            }
            MotionEvent.ACTION_POINTER_DOWN -> {
                isMine = true
                parent?.requestDisallowInterceptTouchEvent(true)
            }
        }
        twoFingers.onTouchEvent(event)
        oneFinger.onTouchEvent(event)
        if (event.actionMasked == MotionEvent.ACTION_UP || event.actionMasked == MotionEvent.ACTION_CANCEL) {
            isTouched = false
            stoodStill()
        }
        return true
    }

    override fun computeScroll() {
        val layout = layout ?: return
        if (scroller.isFinished) return
        scroller.computeScrollOffset()
        layout.moveBy((scroller.currX - scrolledX).toFloat(), (scroller.currY - scrolledY).toFloat())
        scrolledX = scroller.currX
        scrolledY = scroller.currY
        moved()
        stoodStill()
    }

    private fun moved() {
        isResting = false
        val page = layout!!.middle
        if (page != toldPage) {
            toldPage = page
            listener?.onMoving(page + 1, layout!!.count)
        }
        refresh()
        postInvalidateOnAnimation()
    }

    private fun stoodStill() {
        val layout = layout ?: return
        if (isMoving) return
        toldPage = -1
        listener?.onPlace(layout.place)
        refresh()
    }

    private fun stopMoving() = scroller.forceFinished(true)

    // Other ways to move, for people who can't use two fingers or see the screen

    /** Enlarges the middle of what is seen to [zoom], from 1 to 5. For a button or an action of a screen reader. */
    fun enlarge(zoom: Float) {
        val layout = layout ?: return
        stopMoving()
        layout.zoomTo(zoom, width / 2f, height / 2f)
        takeSharpWidth()
        moved()
        stoodStill()
    }

    /** Moves by this many points, as far as the PDF goes. */
    override fun scrollBy(x: Int, y: Int) {
        val layout = layout ?: return
        stopMoving()
        layout.moveBy(x.toFloat(), y.toFloat())
        moved()
        stoodStill()
    }

    override fun canScrollHorizontally(direction: Int) = layout?.canMoveSideways(direction) ?: false
    override fun canScrollVertically(direction: Int) = layout?.canMoveUpOrDown(direction) ?: false

    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.isScrollable = canScrollVertically(1) || canScrollVertically(-1)
        if (canScrollVertically(1)) info.addAction(AccessibilityNodeInfo.AccessibilityAction.ACTION_SCROLL_FORWARD)
        if (canScrollVertically(-1)) info.addAction(AccessibilityNodeInfo.AccessibilityAction.ACTION_SCROLL_BACKWARD)
    }

    override fun performAccessibilityAction(action: Int, arguments: Bundle?): Boolean {
        val direction = when (action) {
            AccessibilityNodeInfo.ACTION_SCROLL_FORWARD -> 1
            AccessibilityNodeInfo.ACTION_SCROLL_BACKWARD -> -1
            else -> return super.performAccessibilityAction(action, arguments)
        }
        if (!canScrollVertically(direction)) return false
        // A little of what was seen stays, so that no line is lost.
        scrollBy(0, direction * (height - paddingTop - paddingBottom) * 9 / 10)
        return true
    }

    // Drawing

    override fun onDraw(canvas: Canvas) {
        val layout = layout ?: return
        if (state !is PdfState.Open || layout.width == 0) return
        val left = layout.pageLeft()
        val width = layout.pageWidth()
        for (page in layout.firstVisible..layout.lastVisible) {
            val top = layout.pageTop(page)
            val height = layout.pageHeight(page)
            // Cut at the edges of the view: the graphics chip can't count as far as a very long page goes.
            canvas.drawRect(
                max(left, 0).toFloat(), max(top, 0L).toFloat(),
                min(left + width, this.width).toFloat(), min(top + height, this.height.toLong()).toFloat(), paper,
            )
            for (layer in 0..2) drawPictures(canvas, page, left, top, width, height, layer)
        }
    }

    /** The sharpest pictures lie on top. The ones in the middle are from before the person has enlarged the page further. */
    private fun layerOf(pageWidth: Int) = when (pageWidth) {
        sizes?.base -> 0
        sharpWidth -> 2
        else -> 1
    }

    private fun drawPictures(canvas: Canvas, page: Int, left: Int, top: Long, width: Int, height: Long, layer: Int) {
        for (held in shelf.held) {
            if (held.piece.page != page || layerOf(held.piece.pageWidth) != layer) continue
            // Only on a screen. Such a picture can't be drawn into another one, and the white sheet stays.
            if (!canvas.isHardwareAccelerated && held.picture.config == Bitmap.Config.HARDWARE) continue
            val cut = held.cut
            fun across(points: Int) = left + (points.toLong() * width / cut.pageWidth).toInt()
            fun down(points: Int) = top + points * height / cut.pageHeight
            val column = held.piece.column
            val row = held.piece.row
            val upper = down(cut.top(row))
            val lower = down(cut.top(row + 1))
            if (lower <= 0 || upper >= this.height) continue
            area.set(across(cut.left(column)), upper.toInt(), across(cut.left(column + 1)), lower.toInt())
            canvas.drawBitmap(held.picture, null, area, picture)
        }
    }
}

/** For trying out a phone: one picture of a part of a page, and how long it took from asking for it until it was there. */
data class DrawnPicture(val page: Int, val width: Int, val height: Int, val milliseconds: Long)

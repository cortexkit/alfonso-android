package io.cortexkit.alfonso.viewer.video

import android.app.Activity
import android.content.Context
import android.content.ContextWrapper
import android.graphics.Color
import android.util.AttributeSet
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.view.ViewGroup

/**
 * Shows a video on black. A tap shows or hides the controls that lie over it: play and pause, ten seconds back and on,
 * and a line of time with two times.
 *
 * Android's own `VideoView` isn't used: it reads subtitles out of the video in this process, and no byte of the file
 * may be read here (see [VideoPlayer]).
 *
 * The view shows no words. The page around says what [state] means. The padding of the view keeps the controls away
 * from what covers the edges, like the bars of the system; the video itself has the whole view. The decoder is let go
 * whenever the view can't be seen, so a page can't forget it. Like every view it belongs to the main thread, and
 * [listener] is called there.
 */
class VideoView @JvmOverloads constructor(context: Context, attributes: AttributeSet? = null) : ViewGroup(context, attributes) {
    fun interface Listener {
        /** Said each time the state changes. Before the first time it is [VideoState.Closed]. */
        fun onState(state: VideoState)

        /** The controls have come or gone. What the page around has laid over the video should do the same. */
        fun onControls(areShown: Boolean) {}
    }

    var listener: Listener? = null

    val state: VideoState get() = picture?.state ?: VideoState.Closed

    /**
     * Where the person is. After the page was made anew because the phone was turned, a video that has played plays on
     * from here. In every other case in which the page was gone, it stands.
     */
    val place: VideoPlace get() = picture?.let { VideoPlace(it.at, it.wanted) } ?: VideoPlace()

    /** What is open, for a view that leaves its window and comes back. */
    private var bytes: VideoBytes? = null
    private var length = -1L
    private var player: VideoPlayer? = null
    private var picture: VideoPicture? = null
    private var isShown = false

    private val screen = SurfaceView(context)
    private val controls = VideoControls(context, object : VideoControls.Hand {
        override fun playOrPause() = this@VideoView.playOrPause()
        override fun skip(milliseconds: Long) {
            player?.skip(milliseconds)
        }

        override fun jumpTo(part: Float, isLast: Boolean) {
            player?.jumpTo(part, isLast)
        }
    })

    /** What the controls are called for somebody who can't see them. */
    var names: VideoNames? by controls::names

    /**
     * Whether the controls are there. A tap changes it. They also come by themselves when the video stops for any
     * reason, because a picture that stands without a sign looks like an app that hangs.
     */
    var areControlsShown = true
        set(new) {
            if (new == field) return
            field = new
            controls.visibility = if (new) VISIBLE else GONE
            listener?.onControls(new)
        }

    init {
        setBackgroundColor(Color.BLACK)
        addView(screen)
        addView(controls)
        screen.holder.addCallback(object : SurfaceHolder.Callback {
            override fun surfaceCreated(holder: SurfaceHolder) {
                player?.surface(holder.surface)
            }

            override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) = Unit

            override fun surfaceDestroyed(holder: SurfaceHolder) {
                player?.surfaceIsGoing()
            }
        })
        setOnClickListener { areControlsShown = !areControlsShown }
    }

    /**
     * Opens a video and plays it from [place] on.
     *
     * @param length how many bytes it has. -1 when nobody knows.
     */
    fun open(bytes: VideoBytes, length: Long, place: VideoPlace = VideoPlace()) {
        close()
        show(VideoPicture(VideoState.Loading, place.at, 0, 0, 0, place.plays))
        this.bytes = bytes
        this.length = length
        start()
    }

    private fun start() {
        val bytes = bytes ?: return
        val isOver = state is VideoState.NotPlayable || state == VideoState.StoppedLoading
        if (!isAttachedToWindow || player != null || isOver) return
        player = VideoPlayer(context.applicationContext, bytes, length, place, ::show).also { player ->
            if (screen.holder.surface.isValid) player.surface(screen.holder.surface)
            player.visible(isShown, goesOn = true)
        }
    }

    /** Plays it, or lets it stand. */
    fun playOrPause() {
        player?.playOrPause()
    }

    /**
     * Ends with [VideoState.StoppedLoading]. For the page around when all bytes have come and their checksum is wrong:
     * then nothing of the video may be shown any longer, and the player has no reason to ask for anything.
     */
    fun stopLoading() {
        player?.stopLoading()
    }

    /** Lets go of the video. */
    fun close() {
        player?.close()
        player = null
        bytes = null
        if (picture == null) return
        picture = null
        keepScreenOn = false
        listener?.onState(VideoState.Closed)
    }

    private fun show(new: VideoPicture) {
        val old = picture
        picture = new
        if (old?.width != new.width || old.height != new.height) requestLayout()
        val state = new.state
        keepScreenOn = state == VideoState.Playing || state == VideoState.Waiting
        // Black instead of the last picture.
        screen.visibility = if (state is VideoState.NotPlayable || state == VideoState.StoppedLoading) INVISIBLE else VISIBLE
        controls.show(new)
        if (old?.state != state && state != VideoState.Playing && state != VideoState.Waiting) areControlsShown = true
        if (old?.state != state) listener?.onState(state)
    }

    override fun onVisibilityAggregated(isVisible: Boolean) {
        super.onVisibilityAggregated(isVisible)
        isShown = isVisible
        val goesOn = isVisible || isPageMadeAnew()
        player?.visible(isVisible, goesOn)
        // At once and not when the player answers: the page around may be writing the place down in this moment.
        picture?.let {
            val stands = it.state == VideoState.Playing || it.state == VideoState.Waiting
            if (!goesOn) show(it.copy(state = if (stands) VideoState.Standing else it.state, wanted = false))
        }
    }

    private fun isPageMadeAnew(): Boolean =
        generateSequence(context) { (it as? ContextWrapper)?.baseContext }.filterIsInstance<Activity>().firstOrNull()?.isChangingConfigurations == true

    override fun onAttachedToWindow() {
        super.onAttachedToWindow()
        start()
    }

    /** Also happens when the page around goes and forgets to close the video. No player and no thread stays behind. */
    override fun onDetachedFromWindow() {
        super.onDetachedFromWindow()
        player?.close()
        player = null
    }

    // Size

    override fun onMeasure(widthSpec: Int, heightSpec: Int) {
        val width = getDefaultSize(suggestedMinimumWidth, widthSpec)
        val height = getDefaultSize(suggestedMinimumHeight, heightSpec)
        setMeasuredDimension(width, height)
        val (across, down) = fit(picture?.width ?: 0, picture?.height ?: 0, width, height)
        fun exactly(size: Int) = MeasureSpec.makeMeasureSpec(size, MeasureSpec.EXACTLY)
        screen.measure(exactly(across), exactly(down))
        controls.measure(exactly(width), exactly(height))
    }

    override fun onLayout(changed: Boolean, left: Int, top: Int, right: Int, bottom: Int) {
        val width = right - left
        val height = bottom - top
        val (across, down) = screen.measuredWidth to screen.measuredHeight
        screen.layout((width - across) / 2, (height - down) / 2, (width + across) / 2, (height + down) / 2)
        controls.layout(0, 0, width, height)
    }

    override fun setPadding(left: Int, top: Int, right: Int, bottom: Int) {
        super.setPadding(left, top, right, bottom)
        controls.setPadding(left, top, right, bottom)
    }
}

/** The largest size with the shape of the video that fits. Without a size yet, one point, because a surface needs one to be there. */
internal fun fit(width: Int, height: Int, most: Int, high: Int): Pair<Int, Int> = when {
    width <= 0 || height <= 0 || most <= 0 || high <= 0 -> 1 to 1
    width.toLong() * high > height.toLong() * most -> most to maxOf(1, (height.toLong() * most / width).toInt())
    else -> maxOf(1, (width.toLong() * high / height).toInt()) to high
}

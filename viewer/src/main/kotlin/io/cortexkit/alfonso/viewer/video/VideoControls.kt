package io.cortexkit.alfonso.viewer.video

import android.annotation.SuppressLint
import android.content.Context
import android.content.res.ColorStateList
import android.graphics.Color
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.ImageButton
import android.widget.SeekBar
import android.widget.TextView
import io.cortexkit.alfonso.design.TextLook
import io.cortexkit.alfonso.viewer.R
import java.util.Locale
import kotlin.concurrent.thread
import kotlin.math.roundToInt

/** Steps of the line of time. More than any phone has points in a row. */
private const val STEPS = 10_000

/** What the controls are called for somebody who can't see them. The page around has the words. */
data class VideoNames(val play: CharSequence, val pause: CharSequence, val back: CharSequence, val on: CharSequence, val line: CharSequence)

/** What lies over a video: play and pause, ten seconds back and on, the line of time and two times below it. */
@SuppressLint("ViewConstructor") // Only VideoView makes one, and never from XML.
internal class VideoControls(context: Context, private val hand: Hand) : ViewGroup(context) {
    /** What the person does. */
    interface Hand {
        fun playOrPause()
        fun skip(milliseconds: Long)

        /** @param isLast the finger has let go of the line. */
        fun jumpTo(part: Float, isLast: Boolean)
    }

    var names: VideoNames? = null
        set(new) {
            field = new
            back.contentDescription = new?.back
            on.contentDescription = new?.on
            line.contentDescription = new?.line
            namePlay()
        }

    private val back = button(R.drawable.viewer_back_10) { hand.skip(-10_000) }
    private val play = button(R.drawable.viewer_pause) { hand.playOrPause() }
    private val on = button(R.drawable.viewer_on_10) { hand.skip(10_000) }
    private val line = SeekBar(context)
    private val now = time(Gravity.START)
    private val whole = time(Gravity.END)

    private var picture: VideoPicture? = null
    private var isDragged = false
    private var hasTypeface = false
    private var isPlaying = true

    init {
        line.apply {
            max = STEPS
            thumbTintList = ColorStateList.valueOf(Color.WHITE)
            progressTintList = ColorStateList.valueOf(Color.WHITE)
            progressBackgroundTintList = ColorStateList.valueOf(0x4dffffff)
            setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
                override fun onProgressChanged(bar: SeekBar, progress: Int, byHand: Boolean) {
                    if (!byHand) return
                    val part = progress / STEPS.toFloat()
                    // A screen reader moves the line without touching it.
                    hand.jumpTo(part, isLast = !isDragged)
                    picture?.let { if (it.length > 0) now.show((part.toDouble() * it.length).toLong()) }
                }

                override fun onStartTrackingTouch(bar: SeekBar) {
                    isDragged = true
                }

                override fun onStopTrackingTouch(bar: SeekBar) {
                    isDragged = false
                    hand.jumpTo(bar.progress / STEPS.toFloat(), isLast = true)
                }
            })
        }
        for (child in listOf(back, play, on, line, now, whole)) addView(child)
        // Time runs from left to right in every language, as on every other player.
        layoutDirection = LAYOUT_DIRECTION_LTR
    }

    private fun button(sign: Int, press: () -> Unit) = ImageButton(context).apply {
        setImageResource(sign)
        setBackgroundResource(R.drawable.viewer_round)
        setPadding(0, 0, 0, 0)
        setOnClickListener { press() }
    }

    private fun time(side: Int) = TextView(context).apply {
        setTextColor(Color.WHITE)
        textSize = TextLook.meta.sizeSp(resources)
        // All numbers equally wide, so that they don't tremble while the time runs.
        fontFeatureSettings = "tnum"
        gravity = side or Gravity.CENTER_VERTICAL
        // The line says the same to somebody who can't see it.
        importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO
    }

    private fun TextView.show(milliseconds: Long) {
        val text = clock(milliseconds)
        if (this.text.toString() != text) this.text = text
    }

    fun show(new: VideoPicture) {
        picture = new
        val isPlayable = new.state !is VideoState.NotPlayable && new.state != VideoState.StoppedLoading
        // Before the video is known, nothing can be played yet, but a place can be chosen.
        val signs = if (isPlayable && new.state != VideoState.Loading) VISIBLE else GONE
        for (sign in listOf(back, play, on)) sign.visibility = signs
        for (child in listOf(line, now, whole)) child.visibility = if (isPlayable) VISIBLE else GONE
        val plays = new.state == VideoState.Playing || new.state == VideoState.Waiting
        if (plays != isPlaying) {
            isPlaying = plays
            play.setImageResource(if (plays) R.drawable.viewer_pause else R.drawable.viewer_play)
            namePlay()
        }
        if (isDragged || new.length <= 0) return
        line.progress = (new.at.toDouble() / new.length * STEPS).roundToInt()
        now.show(new.at)
        whole.show(new.length)
    }

    private fun namePlay() {
        play.contentDescription = if (isPlaying) names?.pause else names?.play
    }

    override fun onAttachedToWindow() {
        super.onAttachedToWindow()
        if (hasTypeface) return
        hasTypeface = true
        // Its first use reads its file.
        thread(name = "video-typeface") {
            val face = TextLook.meta.face.typeface(context, TextLook.meta.weight)
            post {
                now.typeface = face
                whole.typeface = face
            }
        }
    }

    override fun onMeasure(widthSpec: Int, heightSpec: Int) {
        val width = MeasureSpec.getSize(widthSpec)
        setMeasuredDimension(width, MeasureSpec.getSize(heightSpec))
        fun exactly(size: Int) = MeasureSpec.makeMeasureSpec(maxOf(0, size), MeasureSpec.EXACTLY)
        fun pixels(id: Int) = resources.getDimensionPixelSize(id)
        play.measure(exactly(pixels(R.dimen.viewer_play)), exactly(pixels(R.dimen.viewer_play)))
        for (sign in listOf(back, on)) sign.measure(exactly(pixels(R.dimen.viewer_ten)), exactly(pixels(R.dimen.viewer_ten)))
        val inside = width - paddingLeft - paddingRight - 2 * pixels(R.dimen.viewer_line_margin)
        // The bar keeps some room at both ends for its handle. Without it, the line begins exactly above the time.
        line.measure(exactly(inside + line.paddingLeft + line.paddingRight), exactly(pixels(R.dimen.viewer_line_height)))
        for (time in listOf(now, whole)) time.measure(exactly(inside / 2), exactly((time.textSize * 1.5f).roundToInt()))
    }

    override fun onLayout(changed: Boolean, left: Int, top: Int, right: Int, bottom: Int) {
        val width = right - left
        val height = bottom - top
        fun pixels(id: Int) = resources.getDimensionPixelSize(id)
        fun View.around(x: Int) = layout(x - measuredWidth / 2, (height - measuredHeight) / 2, x + (measuredWidth + 1) / 2, (height + measuredHeight + 1) / 2)
        val step = pixels(R.dimen.viewer_play) / 2 + pixels(R.dimen.viewer_sign_gap) + pixels(R.dimen.viewer_ten) / 2
        back.around(width / 2 - step)
        play.around(width / 2)
        on.around(width / 2 + step)
        val margin = pixels(R.dimen.viewer_line_margin)
        val low = height - paddingBottom - margin
        val timesTop = low - now.measuredHeight
        now.layout(paddingLeft + margin, timesTop, paddingLeft + margin + now.measuredWidth, low)
        whole.layout(width - paddingRight - margin - whole.measuredWidth, timesTop, width - paddingRight - margin, low)
        val lineLow = timesTop + pixels(R.dimen.viewer_times_raised)
        val lineLeft = paddingLeft + margin - line.paddingLeft
        line.layout(lineLeft, lineLow - line.measuredHeight, lineLeft + line.measuredWidth, lineLow)
    }
}

/** 1:05 or 1:02:03. */
internal fun clock(milliseconds: Long): String {
    val seconds = milliseconds / 1000
    val locale = Locale.getDefault()
    return if (seconds < 3600) String.format(locale, "%d:%02d", seconds / 60, seconds % 60)
    else String.format(locale, "%d:%02d:%02d", seconds / 3600, seconds / 60 % 60, seconds % 60)
}

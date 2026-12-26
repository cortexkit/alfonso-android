package io.cortexkit.alfonso.viewer.video

import android.content.Context
import android.media.MediaPlayer
import android.os.Handler
import android.os.HandlerThread
import android.os.Looper
import android.os.SystemClock
import android.view.Surface
import io.cortexkit.alfonso.viewer.video.VideoState.Why
import java.io.IOException
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit

/** So long a picture may stand before the page says that it waits. */
private const val WAITING_MILLISECONDS = 5_000L

/** Playing, but the time hasn't moved for so long: it stands. */
private const val STANDING_MILLISECONDS = 1_000L

private const val LOOK_MILLISECONDS = 250L

/** All bytes that the player has asked for are there, and it still isn't ready after so long: it never will be. */
private const val READY_MILLISECONDS = 20_000L

/** So close to the end there may be no picture any more, only the rest of the sound. */
private const val LAST_PICTURE_MILLISECONDS = 250L

/** The player has every byte that it wants, should play, and the time hasn't moved for so long: it hangs. */
private const val HANGING_MILLISECONDS = 10_000L

/** The player waits for bytes, and doesn't just happen to be asking for some. */
private const val STUCK_MILLISECONDS = 100L

/** So long the main thread waits for the player to let go of the screen, at most. */
private const val SURFACE_MILLISECONDS = 500L

/** What the view shows. */
internal data class VideoPicture(
    val state: VideoState,
    val at: Long,
    /** 0 until it's known. */
    val length: Long,
    /** 0 by 0 until it's known. */
    val width: Int,
    val height: Int,
    /** The person wants it to play, or wanted to when the page was turned. */
    val wanted: Boolean,
)

/**
 * Plays one video with Android's own [MediaPlayer]. The video is read and decoded in processes of the system that have
 * neither our files nor our keys. A library that plays videos would do both in this process.
 *
 * Everything happens on a thread of its own, because each call to the player waits for one of those processes.
 *
 * There is one answer to every difficulty: let the player go and make a new one at the same place. It's done when nobody
 * looks, because a cheap phone has few decoders; when the person jumps while the player waits for bytes, because it can't
 * hear anything then; once when the system's process has died; and once when it hangs, which Android's player sometimes
 * does on a busy phone when it's told to jump in the moment in which it begins to play.
 */
internal class VideoPlayer(
    private val context: Context,
    private val bytes: VideoBytes,
    private val length: Long,
    from: VideoPlace,
    private val show: (VideoPicture) -> Unit,
) {
    private val thread = HandlerThread("video").apply { start() }
    private val handler = Handler(thread.looper)
    private val main = Handler(Looper.getMainLooper())
    @Volatile private var isClosed = false

    // From here on, only the thread touches anything.
    private val sound = Sound(context, handler) { pause() }
    private var facts = VideoFacts(wanted = from.plays)
    private var at = from.at
    /** How long the video is. 0 until it's known. */
    private var lasts = 0L
    private var width = 0
    private var height = 0

    /** A place that was chosen on the line of time before anybody knew how long the video is. */
    private var part: Float? = null

    private var surface: Surface? = null
    private var isVisible = false
    private var hasDiedBefore = false

    /** It has hung, and hasn't moved since. */
    private var hasHung = false

    /** One of Android's players with its bytes. Whatever an earlier one still says is about nothing any more. */
    private class Run(val bytes: PatientBytes, val player: MediaPlayer) {
        var isPrepared = false
        var isPlaying = false
        var isSeeking = false
        var hasPlayed = false
        var hasJumped = false
        var hasPicture = false
        var nextJump: Jump? = null
        var lastAt = -1L
        var lastMoved = 0L

        /**
         * A player that has just failed throws at every call, and its own message about the failure is still on the way.
         * That message is what counts.
         */
        inline fun call(what: MediaPlayer.() -> Unit) = try {
            player.what()
        } catch (_: IllegalStateException) {
        }
    }

    private class Jump(val to: Long, val isLast: Boolean)

    private var run: Run? = null

    // What the view says

    fun surface(new: Surface) = later {
        surface = new
        settle()
    }

    /**
     * The surface is about to vanish. A decoder that draws on it afterwards fails, so this waits until the player is
     * gone, which is usually the case already, because the view stops being visible first.
     */
    fun surfaceIsGoing() {
        if (isClosed) return
        val gone = CountDownLatch(1)
        later {
            surface = null
            settle()
            gone.countDown()
        }
        gone.await(SURFACE_MILLISECONDS, TimeUnit.MILLISECONDS)
    }

    /** @param goesOn the page is only made anew, because the phone was turned. Otherwise the video stands from now on. */
    fun visible(new: Boolean, goesOn: Boolean) = later {
        isVisible = new
        if (!new && !goesOn) facts = facts.copy(wanted = false)
        settle()
    }

    fun playOrPause() = later {
        when (facts.state) {
            // Somebody who taps now is impatient, and doesn't want it to stand once it's there.
            VideoState.Loading -> return@later
            VideoState.Ended -> {
                facts = facts.copy(hasEnded = false, wanted = true)
                jump(Jump(0, isLast = true))
            }
            else -> facts = facts.copy(wanted = !facts.wanted)
        }
        settle()
    }

    private fun pause() {
        facts = facts.copy(wanted = false)
        settle()
    }

    /** @param isLast the finger has let go. Before that, the nearest picture that can be shown quickly is good enough. */
    fun jumpTo(part: Float, isLast: Boolean) = later {
        if (facts.hasEnded) facts = facts.copy(hasEnded = false, wanted = false)
        if (lasts > 0) jump(Jump((part.toDouble() * lasts).toLong(), isLast)) else this.part = part
        settle()
    }

    /** Back when it's below 0. Pressed several times quickly, the steps add up. */
    fun skip(by: Long) = later {
        if (!facts.isKnown || facts.trouble != null || facts.hasEnded && by > 0) return@later
        run?.let { if (it.isPlaying && !it.isSeeking) it.call { at = currentPosition.toLong() } }
        facts = facts.copy(hasEnded = false)
        jump(Jump((at + by).coerceIn(0, lasts), isLast = true))
        settle()
    }

    fun stopLoading() = later { fail(VideoState.StoppedLoading) }

    fun close() {
        isClosed = true
        handler.removeCallbacksAndMessages(null)
        handler.post {
            letGo()
            thread.quit()
        }
    }

    private fun later(work: () -> Unit) {
        if (!isClosed) handler.post(work)
    }

    // Keeping the player as it should be

    /** Brings the player to what [facts] say, and tells the view. */
    private fun settle() {
        if (facts.trouble != null || !isVisible || surface == null) letGo() else if (run == null) make()
        run?.let(::playOrStand)
        if (run != null && facts.wanted) {
            if (!handler.hasCallbacks(look)) handler.postDelayed(look, LOOK_MILLISECONDS)
        } else {
            handler.removeCallbacks(look)
            facts = facts.copy(isStarved = false)
        }
        tell()
    }

    private fun playOrStand(run: Run) {
        val shouldPlay = run.isPrepared && facts.wanted && !facts.hasEnded
        if (shouldPlay && !run.isPlaying) {
            if (!sound.take()) {
                facts = facts.copy(wanted = false)
                showPicture(run)
                return
            }
            run.isPlaying = true
            run.hasPlayed = true
            run.lastMoved = SystemClock.elapsedRealtime()
            run.call { start() }
        } else if (!shouldPlay && run.isPlaying) {
            run.isPlaying = false
            if (!facts.hasEnded) run.call {
                pause()
                if (!run.isSeeking) at = currentPosition.toLong()
            }
            sound.giveBack()
            showPicture(run)
        }
    }

    /** One that has to stand before its first picture has come would stay black. A jump to where it is brings the picture. */
    private fun showPicture(run: Run) {
        if (!run.hasPicture && !run.isSeeking && !facts.hasEnded) jump(Jump(at, isLast = true))
    }

    private fun tell() {
        val picture = VideoPicture(facts.state, at, lasts, width, height, facts.wanted)
        main.post { if (!isClosed) show(picture) }
    }

    private fun fail(trouble: VideoState) {
        // The first reason is the right one. A player whose bytes stop calls the file broken.
        if (facts.trouble == null) facts = facts.copy(trouble = trouble)
        settle()
    }

    private fun letGo() {
        val old = run ?: return
        if (old.isPlaying && !old.isSeeking) old.call { at = currentPosition.toLong() }
        old.nextJump?.let { at = it.to }
        run = null
        handler.removeCallbacks(lookIfReady)
        handler.removeCallbacks(lookAtJump)
        // First this, or the player would wait for its bytes before it goes.
        old.bytes.abandon()
        old.player.release()
        sound.giveBack()
    }

    private fun make() {
        val player = MediaPlayer()
        try {
            player.setSurface(surface)
        } catch (_: IllegalArgumentException) {
            // On a busy phone the surface can vanish before this thread hears of it. The next one is told when it's there.
            player.release()
            surface = null
            return
        }
        val patient = PatientBytes(bytes, length, SystemClock::elapsedRealtime) { handler.post { fail(VideoState.StoppedLoading) } }
        val new = Run(patient, player)
        run = new
        fun ifStillThis(what: () -> Unit) {
            if (run === new) what()
        }
        player.setAudioAttributes(sound.attributes)
        player.setOnVideoSizeChangedListener { _, width, height ->
            ifStillThis {
                if (width > 0 && height > 0) {
                    this.width = width
                    this.height = height
                    tell()
                }
            }
        }
        player.setOnPreparedListener { ifStillThis { prepared(new) } }
        player.setOnSeekCompleteListener { ifStillThis { jumped(new) } }
        player.setOnCompletionListener { ifStillThis { ended() } }
        player.setOnErrorListener { _, what, extra ->
            ifStillThis { failed(what, extra) }
            true
        }
        player.setOnInfoListener { _, what, _ ->
            if (what == MediaPlayer.MEDIA_INFO_VIDEO_RENDERING_START) new.hasPicture = true
            // It would go on with the sound alone.
            if (what == MediaPlayer.MEDIA_INFO_VIDEO_NOT_PLAYING) ifStillThis { fail(VideoState.NotPlayable(Why.UnknownKind)) }
            true
        }
        try {
            player.setDataSource(patient.source())
            player.prepareAsync()
            handler.postDelayed(lookIfReady, READY_MILLISECONDS)
        } catch (_: IOException) {
            fail(VideoState.NotPlayable(Why.Broken))
        } catch (_: IllegalStateException) {
            fail(VideoState.NotPlayable(Why.Broken))
        }
    }

    // What the player says

    private fun prepared(run: Run) {
        handler.removeCallbacks(lookIfReady)
        run.isPrepared = true
        val player = run.player
        width = player.videoWidth
        height = player.videoHeight
        if (width == 0 || height == 0) return fail(VideoState.NotPlayable(whyNoPicture(player)))
        lasts = maxOf(0, player.duration).toLong()
        part?.let { at = (it.toDouble() * lasts).toLong() }
        part = null
        facts = facts.copy(isKnown = true)
        at = at.coerceIn(0, lasts)
        // A player that hasn't started shows a picture only after a jump, also when it's one to the start.
        if (at > 0 || !facts.wanted) jump(Jump(at, isLast = true))
        settle()
    }

    private fun whyNoPicture(player: MediaPlayer): Why {
        val hasOne = player.trackInfo.any { it.trackType != MediaPlayer.TrackInfo.MEDIA_TRACK_TYPE_AUDIO }
        return if (hasOne) Why.UnknownKind else Why.NoPicture
    }

    private fun jump(jump: Jump) {
        at = jump.to
        val run = run ?: return
        if (!run.isPrepared) return
        if (run.bytes.waitsFor() > STUCK_MILLISECONDS) {
            // It hears nothing until its bytes are there. A new one asks for the ones at the new place.
            run.nextJump = jump
            if (jump.isLast) startAnew()
            return
        }
        if (run.hasJumped && !run.hasPlayed) {
            // As long as it has never played, it shows the picture of its first jump and of no other.
            run.nextJump = jump
            if (jump.isLast) startAnew()
            return
        }
        if (run.isSeeking) {
            run.nextJump = jump
            handler.removeCallbacks(lookAtJump)
            if (jump.isLast) handler.postDelayed(lookAtJump, 2 * STUCK_MILLISECONDS)
            return
        }
        run.isSeeking = true
        run.hasJumped = true
        // One that stands should show the last picture there, and not keep the one from before the jump.
        val to = if (facts.wanted) jump.to else minOf(jump.to, maxOf(0, lasts - LAST_PICTURE_MILLISECONDS))
        run.call { seekTo(to, if (jump.isLast) MediaPlayer.SEEK_CLOSEST else MediaPlayer.SEEK_PREVIOUS_SYNC) }
    }

    private fun jumped(run: Run) {
        run.isSeeking = false
        run.lastMoved = SystemClock.elapsedRealtime()
        val next = run.nextJump ?: return
        run.nextJump = null
        jump(next)
    }

    /** The jump before may have run into bytes that aren't there, and this one must not wait for them. */
    private val lookAtJump: Runnable = object : Runnable {
        override fun run() {
            val run = run ?: return
            val next = run.nextJump ?: return
            if (run.bytes.waitsFor() > STUCK_MILLISECONDS && next.isLast) startAnew() else handler.postDelayed(this, 2 * STUCK_MILLISECONDS)
        }
    }

    private fun startAnew() {
        letGo()
        settle()
    }

    private fun ended() {
        at = lasts
        facts = facts.copy(hasEnded = true, wanted = false)
        settle()
    }

    private fun failed(what: Int, extra: Int) {
        if (what == MediaPlayer.MEDIA_ERROR_SERVER_DIED && !hasDiedBefore) {
            hasDiedBefore = true
            // It has forgotten where it was.
            run?.isPlaying = false
            return startAnew()
        }
        val isPrepared = run?.isPrepared == true
        // Before it's ready, the player says only that it has failed. It doesn't tell a kind that it doesn't know from a
        // file that never was a video, and to the person both are a file that this phone can't play.
        val isUnknown = extra == MediaPlayer.MEDIA_ERROR_UNSUPPORTED || !isPrepared && extra != MediaPlayer.MEDIA_ERROR_MALFORMED
        fail(VideoState.NotPlayable(if (isUnknown) Why.UnknownKind else Why.Broken))
    }

    /** While it plays or should: how far it is, and whether it stands for want of bytes. */
    private val look: Runnable = object : Runnable {
        override fun run() {
            val run = run ?: return
            val now = SystemClock.elapsedRealtime()
            if (run.isPlaying) run.call {
                val place = currentPosition.toLong()
                if (place != run.lastAt) {
                    if (run.lastAt >= 0) hasHung = false
                    run.lastMoved = now
                }
                run.lastAt = place
                if (!run.isSeeking) at = place.coerceIn(0, lasts)
            }
            if (run.isPlaying && run.bytes.waitsFor() == 0L && now - run.lastMoved > HANGING_MILLISECONDS) {
                if (hasHung) return fail(VideoState.NotPlayable(Why.Broken))
                hasHung = true
                return startAnew()
            }
            val stands = now - run.lastMoved > STANDING_MILLISECONDS && run.bytes.waitsFor() >= WAITING_MILLISECONDS
            facts = facts.copy(isStarved = stands)
            tell()
            handler.postDelayed(this, LOOK_MILLISECONDS)
        }
    }

    private val lookIfReady: Runnable = object : Runnable {
        override fun run() {
            val run = run ?: return
            val left = READY_MILLISECONDS - run.bytes.restsFor()
            if (run.bytes.waitsFor() == 0L && left <= 0) fail(VideoState.NotPlayable(Why.Broken))
            else handler.postDelayed(this, maxOf(left, 1_000L))
        }
    }
}

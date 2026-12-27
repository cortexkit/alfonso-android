package io.cortexkit.alfonso.ui

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.compose.currentStateAsState
import io.cortexkit.alfonso.design.TextLook
import io.cortexkit.alfonso.words.Ages
import io.cortexkit.alfonso.words.Clock
import io.cortexkit.alfonso.words.Running
import io.cortexkit.alfonso.words.Timed
import io.cortexkit.alfonso.words.clockOf
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.withTimeoutOrNull

/**
 * The time for a whole screen, with one alarm for everything that is visible: it rings when the first of the shown ages is another one.
 * Then only those words are made anew that have changed. With nothing visible that changes, or with the app in the back, there is none.
 *
 * @param timeOfDay in Unix milliseconds. For the core's moments that's `Core.timeOfDay()`, because the demo has a time of its own.
 * @param steady the clock that runs since the phone was started, for the few moments of the core that are on it.
 */
@Stable
class Moments(private val timeOfDay: () -> Long, private val steady: () -> Long) {
    /** Each time the alarm rings, this is another number. Everything with a time in it reads it. */
    private var rings by mutableLongStateOf(0L)
    private val shown = ArrayList<Shown>()
    private val changed = Channel<Unit>(Channel.CONFLATED)

    private class Shown(val isSteady: Boolean, val changesAt: () -> Long?)

    /** How the person writes times and days. It's another one when they have changed something in the settings. */
    @Composable
    fun clock(): Clock {
        val context = LocalContext.current
        val look = LocalLook.current
        val again = again
        return remember(context, look, again) { clockOf(context) }
    }

    private var again by mutableLongStateOf(0L)

    /** The time of day now, for something that is measured once and not in a composition. Words that go on by themselves want [timed]. */
    internal fun now() = timeOfDay()

    @Composable
    internal fun timed(isSteady: Boolean, words: (now: Long) -> Timed?): Timed? = changing(isSteady, { it?.changesAt }, words)

    @Composable
    internal fun <T> changing(isSteady: Boolean, changesAt: (T) -> Long?, says: (now: Long) -> T): T {
        val now = rememberUpdatedState(says)
        val timed by remember(this, isSteady) {
            derivedStateOf {
                rings
                now.value(if (isSteady) steady() else timeOfDay())
            }
        }
        DisposableEffect(this, isSteady) {
            val mine = Shown(isSteady) { changesAt(timed) }
            shown += mine
            onDispose { shown -= mine }
        }
        LaunchedEffect(changesAt(timed)) { changed.trySend(Unit) }
        return timed
    }

    /** Stands once around the whole screen. */
    @Composable
    internal fun Runs() {
        val life by LocalLifecycleOwner.current.lifecycle.currentStateAsState()
        if (life.isAtLeast(Lifecycle.State.STARTED)) LaunchedEffect(this) {
            // Everything may have become older while the app was in the back.
            rings++
            while (true) {
                val wait = untilNext()
                if (wait == null) changed.receive()
                else if (withTimeoutOrNull(wait) { changed.receive() } == null) rings++
            }
        }
        val context = LocalContext.current
        DisposableEffect(this, context) {
            val receiver = object : BroadcastReceiver() {
                override fun onReceive(context: Context, intent: Intent) {
                    rings++
                    again++
                }
            }
            val filter = IntentFilter(Intent.ACTION_TIME_CHANGED).apply { addAction(Intent.ACTION_TIMEZONE_CHANGED) }
            context.registerReceiver(receiver, filter)
            onDispose { context.unregisterReceiver(receiver) }
        }
    }

    private fun untilNext(): Long? {
        val day = timeOfDay()
        val awake = steady()
        return shown.mapNotNull { one -> one.changesAt()?.let { it - if (one.isSteady) awake else day } }.minOrNull()?.coerceAtLeast(1)
    }
}

/**
 * Words with a time in them that change by themselves: `timed { now -> Ages.ago(row.at, now) }`. Every function of `words/` that gives a
 * [Timed] fits. Null when there's nothing to say.
 *
 * @param isSteady for a moment on the steady clock, as the core's page says it.
 */
@Composable
fun timed(isSteady: Boolean = false, words: (now: Long) -> Timed?): Words? = LocalMoments.current.timed(isSteady, words)?.words?.let { say(it) }

/**
 * How long something runs by now that began at this moment. Null in its first seconds, and then the words come by themselves. Only what calls this is made
 * anew with each of them, so it belongs right around the text and not around a whole row.
 */
@Composable
internal fun runningSince(began: Long): Words? = LocalMoments.current.changing(isSteady = false, { it.changesAt }) { now -> Running.soFar(began, now) }.words?.let { say(it) }

/**
 * Whether a moment on the steady clock is over. It becomes true by itself. For a button that comes to life a little after its page, so that
 * nobody presses something that has only just come below the finger.
 */
@Composable
fun isOver(steady: Long): Boolean = LocalMoments.current.changing(isSteady = true, { isOver -> if (isOver) null else steady }) { now -> now >= steady }

/**
 * Many words with a time in them that change by themselves, for something that draws all of them itself.
 *
 * @param isSteady whether the moments are on the steady clock instead of the time of day.
 * @param words what each of them says now. As long as none of them says something else, it's the same list as before.
 */
@Composable
fun timedAll(isSteady: Boolean = false, words: (now: Long) -> List<Timed>): List<Timed> =
    LocalMoments.current.changing(isSteady, { all -> all.mapNotNull { it.changesAt }.minOrNull() }, words)

/** The time of day whenever it's asked for, for what is prepared before it's shown. What is shown and goes on by itself wants [timed] or [timedAll]. */
@Composable
fun rememberNow(): () -> Long = LocalMoments.current.let { remember(it) { it::now } }

/** The person's own way to write a time or a day, for the functions of `words/` that want a [Clock]. */
@Composable
fun clock(): Clock = LocalMoments.current.clock()

/** How long ago something was, in the small letters at the end of a card. */
@Composable
fun Age(at: Long, form: AgeForm = AgeForm.Ago, tone: Tone = Tone.Faint) {
    val words = timed { now -> form.of(at, now) } ?: return
    Text(words, TextLook.meta, tone.color(colors), Modifier)
}

/** The forms of [Ages]. */
enum class AgeForm(internal val of: (at: Long, now: Long) -> Timed) {
    /** "5m ago" */
    Ago(Ages::ago),

    /** "5m", at the end of a row */
    Short(Ages::short),

    /** "just now", "5m ago" */
    Changed(Ages::changed),

    /** "4 min ago" */
    Spelled(Ages::spelled),
}

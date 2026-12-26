package io.cortexkit.alfonso.voice

/** So far may the finger wander from the button, on each side, in points (dp). */
private const val FREEDOM = 44

/** A shorter recording is a tap that has taken too long, and nothing has happened. In milliseconds. */
const val SHORTEST = 500L

/** What the person has done, for whoever starts and stops the recorder. */
enum class HoldSays {
    /** A short touch. The button does what it does without a voice message. */
    Tap,

    /** The microphone isn't allowed yet. This hold records nothing. Ask with [MicrophonePermission]. */
    AskForMicrophone,

    /** Record. The phone makes a short tick. */
    Begin,

    /** The recording is over, and the person wants it. Another tick. */
    LetGo,

    /** The person doesn't want it. */
    Discard,

    /** Less than half a second: as if nothing had happened. The recording is thrown away. */
    TooShort,

    /** Something has taken the touch away: a call, a sheet, the notifications. The recording ends and stays. */
    CutOff,

    /**
     * Ten minutes are over while the finger was away from the button. The recording ends and stays, as after [CutOff]: letting go
     * there is a decision, and a clock that runs out isn't one. On the button, it's [LetGo].
     */
    TimeIsUp,
}

/** What the button and the strip show. */
sealed interface HoldState {
    data object Idle : HoldState

    /** Touched, and nobody knows yet whether it's a tap or a hold. */
    data object Touched : HoldState

    data class Recording(
        /** The time at which it began, for the time in the strip. */
        val since: Long,
        /** The finger is away from the button: "Release to cancel". */
        val letGoCancels: Boolean,
        /** It was started without holding, so the strip has the buttons "Stop" and "Cancel". */
        val hasButtons: Boolean,
    ) : HoldState
}

/**
 * The rules of the button that is held to record. It has no view, no clock and no microphone: a screen passes on the touches and the
 * time, does what the answers say, and draws [state] after each call.
 *
 * All times are in milliseconds of one clock that only goes forward. `MotionEvent.getEventTime` and `SystemClock.uptimeMillis` are the
 * same clock. All places are in pixels from the upper left corner of the button. Everything belongs to one thread.
 *
 * @param density pixels in one point (dp)
 * @param holdAfter a touch of this length is a hold: `ViewConfiguration.getLongPressTimeout()`, which a person can make longer
 * @param isAllowed whether the app may use the microphone: [MicrophonePermission.isGiven]
 */
class Hold(density: Float, private val holdAfter: Long, private val isAllowed: () -> Boolean) {
    var state: HoldState = HoldState.Idle
        private set

    /** The time at which [tick] has to be called, unless something else happens before. Null when it needn't. */
    val wakeAt: Long?
        get() = when (val now = state) {
            HoldState.Idle -> null
            HoldState.Touched -> touchedAt + holdAfter
            is HoldState.Recording -> now.since + LONGEST
        }

    private val freedom = FREEDOM * density
    private var width = 0
    private var height = 0
    private var touchedAt = 0L

    /** A finger has come down on the button, which has this size. */
    fun down(width: Int, height: Int, now: Long): HoldSays? {
        val before = state
        // What was started without a finger isn't ended by one. The button is only in the way of it.
        if (before is HoldState.Recording && before.hasButtons) return null
        // Nobody has said that the finger before went up. What was said so far stays.
        if (before is HoldState.Recording) return takenAway(now)
        this.width = width
        this.height = height
        touchedAt = now
        state = HoldState.Touched
        return null
    }

    fun move(x: Float, y: Float, now: Long): HoldSays? {
        val isAway = x < -freedom || y < -freedom || x > width + freedom || y > height + freedom
        when (val before = state) {
            HoldState.Idle -> return null
            HoldState.Touched -> if (isAway) {
                state = HoldState.Idle
                return null
            }
            is HoldState.Recording -> if (!before.hasButtons) state = before.copy(letGoCancels = isAway)
        }
        return tick(now)
    }

    /** The finger has gone up, here. */
    fun up(x: Float, y: Float, now: Long): HoldSays? {
        if (state == HoldState.Touched && now - touchedAt >= holdAfter) {
            // Too long for a tap. The main thread was busy when it should have begun, and now there is nothing to record.
            state = HoldState.Idle
            return null
        }
        val said = move(x, y, now)
        val before = state
        return when {
            said != null -> said
            before == HoldState.Touched -> HoldSays.Tap.also { state = HoldState.Idle }
            before is HoldState.Recording && !before.hasButtons -> letGo(before, now)
            else -> null
        }
    }

    /** Android has taken the touch away (`ACTION_CANCEL`), or the button has left the screen under the finger. */
    fun takenAway(now: Long): HoldSays? {
        val before = state
        if (before is HoldState.Recording && before.hasButtons) return null
        state = HoldState.Idle
        return if (before is HoldState.Recording) unlessTooShort(before, now, HoldSays.CutOff) else null
    }

    /** The time that [wakeAt] has named has come. Too early does no harm. */
    fun tick(now: Long): HoldSays? = when (val before = state) {
        HoldState.Idle -> null
        HoldState.Touched -> if (now - touchedAt >= holdAfter) begin(now, hasButtons = false) else null
        is HoldState.Recording -> if (now - before.since >= LONGEST) timeIsUp() else null
    }

    /** For people who can't hold: the button's action "Record a voice message", for example with TalkBack. */
    fun startWithoutHolding(now: Long): HoldSays? =
        if (state is HoldState.Recording) null else begin(now, hasButtons = true)

    /** "Stop" was tapped. */
    fun stop(now: Long): HoldSays? = withButtons { unlessTooShort(it, now, HoldSays.LetGo) }

    /** "Cancel" was tapped. */
    fun cancel(): HoldSays? = withButtons { HoldSays.Discard }

    /** The recorder counts the sound itself and has ended with [Why.TimeIsUp] before [tick] was called. */
    fun timeIsUp(): HoldSays? {
        val before = state as? HoldState.Recording ?: return null
        state = HoldState.Idle
        return if (before.letGoCancels) HoldSays.TimeIsUp else HoldSays.LetGo
    }

    /** The recording has ended without the person, or has never begun. A finger that is still down means nothing any more. */
    fun ended() {
        state = HoldState.Idle
    }

    private fun begin(now: Long, hasButtons: Boolean): HoldSays {
        if (!isAllowed()) {
            state = HoldState.Idle
            return HoldSays.AskForMicrophone
        }
        state = HoldState.Recording(now, letGoCancels = false, hasButtons)
        return HoldSays.Begin
    }

    private fun letGo(before: HoldState.Recording, now: Long): HoldSays {
        state = HoldState.Idle
        return if (before.letGoCancels) HoldSays.Discard else unlessTooShort(before, now, HoldSays.LetGo)
    }

    private fun unlessTooShort(before: HoldState.Recording, now: Long, otherwise: HoldSays) =
        if (now - before.since < SHORTEST) HoldSays.TooShort else otherwise

    private fun withButtons(end: (HoldState.Recording) -> HoldSays): HoldSays? {
        val before = state as? HoldState.Recording ?: return null
        if (!before.hasButtons) return null
        state = HoldState.Idle
        return end(before)
    }
}

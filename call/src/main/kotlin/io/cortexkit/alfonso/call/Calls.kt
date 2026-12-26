package io.cortexkit.alfonso.call

import android.content.Context
import android.os.Handler
import android.os.HandlerThread
import android.os.SystemClock
import android.view.View

/**
 * What only Android can do for a call with a Fonso: the connection to the voice's provider, the sound, the camera, and the call
 * as Android knows it. The core decides everything and says it with an [Order]. This does it and answers with a [Report].
 *
 * Make one in `Application.onCreate`. It stays as long as the process, and costs nothing before the first call: neither its thread
 * nor WebRTC is there before.
 *
 * When a new core starts in the same process, give it the same [Calls]. **Its first word is `CallOrder.HangUpAll`, for which there's no
 * [Order] here:** whoever connects the two remembers the number of the last [Order.Prepare] and makes an [Order.HangUp] with it. The
 * [Order.HangUp] that the core gives by itself isn't enough: a core can end before it has written down that there is a call, and an unknown
 * number does nothing here.
 */
class Calls internal constructor(context: Context, loud: Float, private val listener: Listener, trial: Trial) {
    /**
     * @param loud the level from which on somebody counts as heard: `phone_call::HEARD`.
     */
    constructor(context: Context, loud: Float, listener: Listener) : this(context, loud, listener, Trial())

    interface Listener {
        /** Comes on the thread of the calls, in the order in which things have happened, and must return at once. */
        fun onReport(report: Report)

        /**
         * A call wants to begin, and the app may not use the microphone. Show Android's question, or what helps when Android
         * doesn't show it any more, and call [then] when that is over, whatever the person has said. Comes on the main thread.
         */
        fun askForMicrophone(then: () -> Unit)

        /** For the list behind "Speaker". Comes on the thread of the calls. Without a call there are no ways. */
        fun onSoundWays(ways: SoundWays)
    }

    private val thread by lazy { Handler(HandlerThread("calls").apply { start() }.looper) }
    private val gate = HeldGate(SystemClock::elapsedRealtime)
    private val own = OwnPicture()
    private val switchboard by lazy {
        val place = ConnectionPlace(context.applicationContext, thread, gate, own, loud, trial)
        Switchboard(AndroidParts(place, listener::askForMicrophone), gate, listener::onReport, listener::onSoundWays)
    }

    /** Does what the core wants. Give the orders on one thread, in their order. It returns at once. */
    fun give(order: Order) {
        // What takes something back must not wait while the thread is busy, for example with loading WebRTC.
        when (order) {
            is Order.Gate -> return gate.set(order)
            is Order.HangUp -> gate.shut(order.call)
            is Order.Farewell -> gate.shut(order.call)
            else -> Unit
        }
        thread.post { switchboard.handle(order) }
    }

    /**
     * The person has pressed "End call" on a page of the app. It ends as it does in the notification: at once and without the core, which may
     * hang. [Report.HangUp] tells the core. For an unknown call it does nothing.
     */
    fun hangUp(call: CallNumber) {
        gate.shut(call)
        thread.post { switchboard.hangUp(call) }
    }

    /** The person has chosen where the sound comes out. [Listener.onSoundWays] says when it does. */
    fun choose(way: SoundWay) {
        thread.post { switchboard.choose(way) }
    }

    /**
     * A view with the person's own picture. It's empty while the camera is off, and fills its place in any size. The page may
     * make a new one whenever it's built anew.
     */
    fun ownPicture(context: Context): View = OwnPictureView(context, own)
}

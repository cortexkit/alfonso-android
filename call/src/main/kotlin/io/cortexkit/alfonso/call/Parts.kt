package io.cortexkit.alfonso.call

/**
 * What only Android and WebRTC can do for a call, so that the tests can put something else in their place.
 *
 * Everything belongs to the thread of the calls. The answers come there, too, and never before the function that asked has
 * returned. After an `end` or a `close`, some may still come. [Switchboard] throws those away.
 */
internal interface Parts {
    /** Asks the person if need be. It answers when that is over, and perhaps more than once. */
    fun askForMicrophone(then: (isAllowed: Boolean) -> Unit)

    fun mayUseCamera(): Boolean

    /** Begins the service in the foreground, with its notification. */
    fun beginService(call: CallNumber, who: Who, events: ServiceEvents): RunningService

    /** Tells Android of the call. */
    fun beginSystemCall(who: Who, events: SystemCallEvents): SystemCall

    /** Whether the screen goes dark as long as something is close to it. */
    fun darkAtEar(isWanted: Boolean)

    /** Makes a connection and its offer. */
    fun openConnection(call: CallNumber, kind: Kind, events: ConnectionEvents): Connection

    /** Runs [then] after so many milliseconds. */
    fun later(milliseconds: Long, then: () -> Unit)
}

internal interface ServiceEvents {
    fun began()

    /** It may not begin. */
    fun refused()

    /** The person has tapped "Hang up" in the notification. */
    fun hangUp()

    /** Android has taken the service away. */
    fun gone()
}

internal interface RunningService {
    /** The call has begun, and the notification counts its time from now on. */
    fun runs()

    /** Ends it, also when it hasn't begun yet. */
    fun end()
}

internal interface SystemCallEvents {
    fun began()

    fun refused()

    fun active()

    fun onHold()

    fun muted(isMuted: Boolean)

    fun ways(ways: SoundWays)

    /** Android has ended the call. */
    fun ended()
}

internal interface SystemCall {
    /** Asks for the sound. Answered with [SystemCallEvents.active] or [SystemCallEvents.onHold]. */
    fun activate()

    fun choose(way: SoundWay)

    /** Ends it, also when it hasn't begun yet. */
    fun end()
}

internal interface ConnectionEvents {
    /** The whole offer, or null if there's none. */
    fun offer(offer: Sdp?)

    fun lost()

    /** The microphone or the loudspeaker can't be used, and won't be. */
    fun soundFailed()

    fun message(message: ByteArray)

    fun heard(side: Side)
}

internal interface Connection {
    fun connect(answer: Sdp)

    /** Opens the microphone and the loudspeaker, or lets go of both. Whether sound leaves the phone is up to [HeldGate]. */
    fun sound(isOn: Boolean)

    /** Starts a camera in place of the one that runs. [on] comes with its first picture, [off] when it fails, also later. */
    fun startCamera(lens: Lens, on: () -> Unit, off: () -> Unit)

    fun stopCamera()

    /** Says this to the provider, behind everything before it. [taken] comes when its channel has taken it. */
    fun say(message: ByteArray, taken: () -> Unit)

    /** Lets go of the microphone, the loudspeaker and the camera for good. Only messages still come and go. */
    fun hush()

    /** [gone] comes when nothing of it is left, and behind every message that has still arrived. */
    fun close(gone: () -> Unit)
}

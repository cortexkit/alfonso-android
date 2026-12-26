package io.cortexkit.alfonso.call

/**
 * How long, in milliseconds, sound stays inside after the gate has opened. Between a word and the moment at which the app gets its
 * sound, a phone takes some tens of milliseconds. Without this, the end of what was said while muted would still go out.
 */
internal const val OLD_SOUND = 100L

/**
 * What may leave the phone at this moment. The two places where something leaves ask it for every hundredth of a second of
 * sound and for every picture, on their own threads. So it also shuts in time when nobody else in the app has any.
 *
 * [Order.Gate] is the only thing that opens it. Everything else here can only keep it shut.
 *
 * @param steady the milliseconds of a clock that never jumps and goes on while the phone sleeps.
 */
internal class HeldGate(private val steady: () -> Long) {
    /** [owner] is the call that Android has given the sound to. */
    private class Held(val gate: Order.Gate, val owner: CallNumber?, val soundFrom: Long)

    @Volatile private var held = Held(Order.Gate.Shut, null, 0)

    @Synchronized
    fun set(gate: Order.Gate) = change(gate, held.owner)

    /** Android has given the sound to this call. */
    @Synchronized
    fun give(call: CallNumber) = change(held.gate, call)

    /**
     * Android has put the call on hold. The core shuts the gate as well when it hears of it, but until then an order that it
     * gave a moment before could still open it.
     */
    @Synchronized
    fun take() = change(held.gate, null)

    /** Shuts it for this call. Only a new order opens it again. */
    @Synchronized
    fun shut(call: CallNumber) {
        val owner = held.owner.takeIf { it != call }
        change(if (held.gate.call == call) Order.Gate.Shut else held.gate, owner)
    }

    fun letsSound(call: CallNumber): Boolean {
        val held = held
        val now = steady()
        return held.gate.sound && isFor(call, held, now) && now >= held.soundFrom
    }

    fun letsPicture(call: CallNumber): Boolean {
        val held = held
        return held.gate.picture && isFor(call, held, steady())
    }

    private fun isFor(call: CallNumber, held: Held, now: Long) =
        held.gate.call == call && held.owner == call && now < held.gate.until

    private fun change(gate: Order.Gate, owner: CallNumber?) {
        val now = steady()
        val before = held
        val wasOpen = before.gate.sound && before.gate.call == gate.call && before.owner == before.gate.call && now < before.gate.until
        held = Held(gate, owner, if (wasOpen) before.soundFrom else now + OLD_SOUND)
    }
}

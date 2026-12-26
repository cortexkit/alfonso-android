package io.cortexkit.alfonso.call

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse

internal val ONE = CallNumber(1, 1)
internal val TWO = CallNumber(1, 2)
internal val JUNIPER = Who("Juniper", null, null)

/** Parts that do nothing but count. A test says for them what Android and the provider say. */
internal class FakeParts : Parts {
    var mayUseCamera = true

    /** Each change, in its order. */
    val darkAtEar = mutableListOf<Boolean>()
    val isDarkAtEar get() = darkAtEar.lastOrNull() == true

    /** The questions for the microphone that nobody has answered yet. */
    val questions = mutableListOf<(isAllowed: Boolean) -> Unit>()
    val services = mutableListOf<FakeService>()
    val systems = mutableListOf<FakeSystemCall>()
    val connections = mutableListOf<FakeConnection>()

    val service get() = services.last()
    val system get() = systems.last()
    val connection get() = connections.last()

    override fun askForMicrophone(then: (Boolean) -> Unit) {
        questions += then
    }

    override fun mayUseCamera() = mayUseCamera

    override fun darkAtEar(isWanted: Boolean) {
        darkAtEar += isWanted
    }

    override fun beginService(call: CallNumber, who: Who, events: ServiceEvents) = FakeService(call, events).also { services += it }

    override fun beginSystemCall(who: Who, events: SystemCallEvents) =
        FakeSystemCall(services.last().call, events).also { systems += it }

    /** What is to happen after a while, with that while. */
    val laters = mutableListOf<Pair<Long, () -> Unit>>()

    override fun openConnection(call: CallNumber, kind: Kind, events: ConnectionEvents): Connection {
        // The other end may believe the old one to be there until it's really gone.
        val old = connections.filter { it.call == call && !it.isGone }
        assertEquals("never two connections of one call", emptyList<FakeConnection>(), old)
        return FakeConnection(call, kind, events).also { connections += it }
    }

    override fun later(milliseconds: Long, then: () -> Unit) {
        laters += milliseconds to then
    }

    fun answer(isAllowed: Boolean) = questions.removeAt(0)(isAllowed)

    /** How often each part of this call was ended. */
    fun ends(call: CallNumber) = services.filter { it.call == call }.map { it.ends } +
        systems.filter { it.call == call }.map { it.ends } +
        connections.filter { it.call == call }.map { it.closes }
}

internal class FakeService(val call: CallNumber, val events: ServiceEvents) : RunningService {
    var ends = 0
    var runs = 0

    override fun runs() {
        runs++
    }

    override fun end() {
        ends++
    }
}

internal class FakeSystemCall(val call: CallNumber, val events: SystemCallEvents) : SystemCall {
    var ends = 0
    var activations = 0
    var chosen: SoundWay? = null

    override fun activate() {
        activations++
    }

    override fun choose(way: SoundWay) {
        chosen = way
    }

    override fun end() {
        ends++
    }
}

internal class FakeConnection(val call: CallNumber, val kind: Kind, val events: ConnectionEvents) : Connection {
    var closes = 0
    var isHushed = false

    /** Nothing of it is left. A test says when, with [goes]. */
    var isGone = false
    private var gone: () -> Unit = {}

    /** What it was given to say, each with the word that its channel has taken it. */
    val said = mutableListOf<Pair<String, () -> Unit>>()
    var isSoundOn = false
    var answer: Sdp? = null
    var failsToClose = false

    /** The camera that is on, with what it says. */
    var on: (() -> Unit)? = null
    var off: (() -> Unit)? = null
    var lens: Lens? = null

    override fun connect(answer: Sdp) {
        this.answer = answer
    }

    override fun sound(isOn: Boolean) {
        assertEquals("nothing opens the microphone after the end", 0, closes)
        assertFalse("nor in the farewell", isHushed)
        isSoundOn = isOn
    }

    override fun startCamera(lens: Lens, on: () -> Unit, off: () -> Unit) {
        assertEquals("nothing opens the camera after the end", 0, closes)
        this.lens = lens
        this.on = on
        this.off = off
    }

    override fun stopCamera() {
        lens = null
    }

    override fun say(message: ByteArray, taken: () -> Unit) {
        said += String(message) to taken
    }

    override fun hush() {
        isHushed = true
        isSoundOn = false
        lens = null
    }

    fun goes() {
        isGone = true
        gone()
    }

    override fun close(gone: () -> Unit) {
        this.gone = gone
        closes++
        isSoundOn = false
        lens = null
        check(!failsToClose) { "an invented failure" }
    }
}

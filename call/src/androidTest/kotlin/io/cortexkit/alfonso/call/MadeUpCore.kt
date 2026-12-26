package io.cortexkit.alfonso.call

import android.os.SystemClock
import java.util.concurrent.CopyOnWriteArrayList
import kotlin.random.Random
import org.junit.Assert.assertTrue

private const val CONNECTED = """{"event_type":"interaction.connected"}"""

/** Gives the orders of a call as the core would. The microphone hears [Talk] the whole time, muted or not. */
internal class MadeUpCore : Calls.Listener {
    val reports = CopyOnWriteArrayList<Report>()
    @Volatile var ways = SoundWays.None
    @Volatile var asked = 0
    private val talk = Talk()

    val calls = Calls(context, 0.02f, this, Trial(record = { talk.fill(it) }, options = ::everyNetwork))
    var call = CallNumber(0, 0)
        private set
    private var cameras = 0L
    private var closes = 0L
    private var said = 0L

    override fun onReport(report: Report) {
        reports += report
    }

    override fun askForMicrophone(then: () -> Unit) {
        asked++
        then()
    }

    override fun onSoundWays(ways: SoundWays) {
        this.ways = ways
    }

    inline fun <reified T : Report> await(): T {
        waitUntil("${T::class.java.simpleName}, and there was $reports") { reports.any { it is T } }
        return reports.first { it is T } as T
    }

    fun prepare() {
        reports.clear()
        call = CallNumber(Random.nextLong(), Random.nextLong())
        calls.give(Order.Prepare(call, Who("Juniper", null, null)))
    }

    fun makeOffer(): Sdp {
        await<Report.Ready>()
        calls.give(Order.MakeOffer(call, Kind.OpenAi))
        return checkNotNull(await<Report.Offer>().offer) { "an offer" }
    }

    /** Puts a connection to Google in the place of the one that's there, as the core does at the beginning and after a loss. */
    fun connectWithGoogle(provider: MadeUpProvider) {
        val close = ++closes
        calls.give(Order.Close(call, close))
        waitUntil("the old connection is gone") { Report.Closed(close) in reports }
        reports.removeAll { it is Report.Offer || it is Report.Provider }
        calls.give(Order.MakeOffer(call, Kind.Google))
        calls.give(Order.Connect(call, provider.answer(checkNotNull(await<Report.Offer>().offer) { "an offer" })))
        provider.say(CONNECTED)
        waitUntil("Google is there") { messages() == listOf(CONNECTED) }
    }

    /** Up to the moment at which a call with Google's voices runs. The gate is still shut. */
    fun beginWithGoogle(provider: MadeUpProvider) {
        prepare()
        makeOffer()
        connectWithGoogle(provider)
        calls.give(Order.Activate(call))
        await<Report.Active>()
    }

    /** What the provider has said, in its order. */
    fun messages() = reports.filterIsInstance<Report.Provider>().map { String(it.message) }

    /** Says it to Google and waits until the channel has taken it. */
    fun say(message: String) {
        val say = ++said
        calls.give(Order.Say(call, say, message.toByteArray()))
        waitUntil("the channel has taken it") { Report.Told(say) in reports }
    }

    /** Up to the moment at which the call runs. The gate is still shut. */
    fun begin(provider: MadeUpProvider) {
        prepare()
        calls.give(Order.Connect(call, provider.answer(makeOffer())))
        provider.say("""{"type":"session.started"}""")
        val first = await<Report.Provider>()
        assertTrue("session.started" in String(first.message))
        calls.give(Order.Activate(call))
        await<Report.Active>()
    }

    fun gate(sound: Boolean = false, picture: Boolean = false, milliseconds: Long = 110_000) =
        calls.give(Order.Gate(call, sound, picture, SystemClock.elapsedRealtime() + milliseconds))

    fun shutGate() = calls.give(Order.Gate.Shut)

    /** Starts a camera and waits for its answer. */
    fun startCamera(lens: Lens = Lens.Back): Report {
        val camera = ++cameras
        calls.give(Order.StartCamera(call, camera, lens))
        fun answer() = reports.firstOrNull { it is Report.CameraOn && it.camera == camera || it is Report.CameraOff && it.camera == camera }
        waitUntil("an answer about the camera") { answer() != null }
        return answer()!!
    }

    fun hangUp() = calls.give(Order.HangUp(call))
}

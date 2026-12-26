package io.cortexkit.alfonso

import io.cortexkit.alfonso.bridge.OnVoice
import io.cortexkit.alfonso.bridge.RecorderOrder
import io.cortexkit.alfonso.bridge.voice.RecordingId
import io.cortexkit.alfonso.voice.Recorder
import io.cortexkit.alfonso.voice.RecordingEnd
import io.cortexkit.alfonso.voice.Why
import java.io.File
import java.util.concurrent.ConcurrentLinkedQueue
import kotlin.concurrent.thread
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.receiveAsFlow
import org.junit.Assert.assertEquals
import org.junit.Test

/** The core and the recorder are played. The bridge gives its orders through such a channel, too. */
class RecorderForCoreTest : RecorderForCore.Page {
    private val orders = Channel<RecorderOrder>(Channel.UNLIMITED)
    private val a = RecordingId("a")
    private val b = RecordingId("b")

    /** What the recorder has done, what the page has heard and what the core has heard, in the order in which it was. */
    private val done = ConcurrentLinkedQueue<Any>()
    private val listeners = HashMap<String, Recorder.Listener>()
    private var atStart: (Recorder.Listener) -> Unit = {}

    /** What the page says when it hears of an end. */
    private var pageSays: OnVoice? = null

    private val its = RecorderForCore(::start, done::add).also { it.follow(orders.receiveAsFlow()) }

    private fun start(file: File, listener: Recorder.Listener): () -> Unit {
        done += "start $file"
        listeners[file.name] = listener
        atStart(listener)
        return { done += "stop ${file.name}" }
    }

    override fun onLevel(recording: RecordingId, level: Float) {
        done += "level ${recording.text} $level"
    }

    override fun onEnd(recording: RecordingId, end: RecordingEnd) {
        done += end
        pageSays?.let(done::add)
    }

    private fun give(vararg given: RecorderOrder) = given.forEach { orders.trySend(it) }
    private fun record(recording: RecordingId) = RecorderOrder.Record(recording, "/voice/${recording.text}")
    private fun ends(recording: RecordingId, end: RecordingEnd) = listeners.getValue(recording.text).onEnd(end)

    /** Returns what has happened since the last time. */
    private fun news() = generateSequence(done::poll).toList()

    @Test
    fun `each order is done once, in its order, and before the core goes on`() {
        val expected = ArrayList<Any>()
        val sizes = ArrayList<Int>()
        thread(name = "core-reader") {
            repeat(50) {
                give(record(RecordingId("$it")))
                give(RecorderOrder.Stop(RecordingId("$it")))
                // The finger has let go before the microphone was on.
                expected.addAll(listOf("start ${File("/voice/$it")}", "stop $it"))
                sizes += done.size
            }
        }.join()
        assertEquals(List(50) { 2 * it + 2 }, sizes)
        assertEquals(expected, news())
    }

    /** As when the app has been made only now: what was ordered before is done then. */
    @Test
    fun `orders from before are done, too`() {
        val early = Channel<RecorderOrder>(Channel.UNLIMITED)
        early.trySend(record(a))
        early.trySend(RecorderOrder.Stop(a))
        RecorderForCore(::start, done::add).follow(early.receiveAsFlow())
        assertEquals(listOf("start ${File("/voice/a")}", "stop a"), news())
    }

    @Test
    fun `the core hears of each end what it means`() {
        val byItself = listOf(
            Why.Call, Why.MicrophoneTaken, Why.SoundTaken, Why.LeftScreen, Why.StorageFull, Why.MicrophoneFails, Why.NotAllowed, Why.NoMicrophone,
            Why.AnotherRuns, Why.FileExists, Why.Other("java.lang.IllegalStateException"),
        )
        for (why in byItself) assertEquals(listOf(OnVoice.CutOff(a), OnVoice.IsOff(a)), RecordingEnd.Kept(why).forCore(a))
        for (why in byItself + Why.Asked) assertEquals(listOf(OnVoice.NoMicrophone(a)), RecordingEnd.NotBegun(why).forCore(a))
        assertEquals(listOf(OnVoice.IsOff(a)), RecordingEnd.Kept(Why.Asked).forCore(a))
        assertEquals(listOf(OnVoice.IsOff(a)), RecordingEnd.Discarded.forCore(a))
    }

    @Test
    fun `after ten minutes the page says where the finger is, and only then the core hears that the recorder is off`() {
        its.page = this
        pageSays = OnVoice.LetGo(a)
        give(record(a))
        listeners.getValue("a").onLevel(0.5f)
        ends(a, RecordingEnd.Kept(Why.TimeIsUp))
        assertEquals(
            listOf("start ${File("/voice/a")}", "level a 0.5", RecordingEnd.Kept(Why.TimeIsUp), OnVoice.LetGo(a), OnVoice.IsOff(a)),
            news(),
        )
        // The core stops what it has just been told of, and the recorder needn't hear it.
        give(RecorderOrder.Stop(a))
        assertEquals(emptyList<Any>(), news())
    }

    @Test
    fun `without a page everything is recorded all the same`() {
        give(record(a))
        listeners.getValue("a").onLevel(0.5f)
        ends(a, RecordingEnd.Kept(Why.TimeIsUp))
        assertEquals(listOf("start ${File("/voice/a")}", OnVoice.IsOff(a)), news())
    }

    /** The bridge gives the stop for a core that has ended. */
    @Test
    fun `when a core ends in the middle of a recording, it's stopped and stays, and the next core has the same recorder`() {
        give(record(a), RecorderOrder.Stop(a), record(b))
        ends(a, RecordingEnd.Kept(Why.Asked))
        assertEquals(listOf("start ${File("/voice/a")}", "stop a", "start ${File("/voice/b")}", OnVoice.IsOff(a)), news())
        give(RecorderOrder.Stop(b))
        ends(b, RecordingEnd.Kept(Why.Asked))
        assertEquals(listOf("stop b", OnVoice.IsOff(b)), news())
    }

    /** Otherwise the microphone would stay open. */
    @Test
    fun `a recording can be stopped also after another one was ordered`() {
        give(record(a), record(b))
        ends(b, RecordingEnd.NotBegun(Why.AnotherRuns))
        give(RecorderOrder.Stop(b), RecorderOrder.Stop(a))
        assertEquals(listOf("start ${File("/voice/a")}", "start ${File("/voice/b")}", OnVoice.NoMicrophone(b), "stop a"), news())
    }

    @Test
    fun `an end that comes from another thread while the recording begins is told once`() {
        lateinit var main: Thread
        atStart = { listener -> main = thread { listener.onEnd(RecordingEnd.NotBegun(Why.LeftScreen)) } }
        give(record(a))
        main.join()
        give(RecorderOrder.Stop(a))
        assertEquals(listOf("start ${File("/voice/a")}", OnVoice.NoMicrophone(a)), news())
    }
}

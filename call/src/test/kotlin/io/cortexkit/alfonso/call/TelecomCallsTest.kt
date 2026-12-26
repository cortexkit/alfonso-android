package io.cortexkit.alfonso.call

import android.os.ParcelUuid
import android.telecom.DisconnectCause
import androidx.core.telecom.CallControlResult
import androidx.core.telecom.CallControlScope
import androidx.core.telecom.CallEndpointCompat
import androidx.core.telecom.CallException
import java.util.UUID
import java.util.concurrent.Executor
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit
import kotlin.coroutines.CoroutineContext
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The call as Android knows it, with an Android that a test leads. */
class TelecomCallsTest {
    private val work = LinkedBlockingQueue<Runnable>()

    /** Does everything that waits, in its order, as the thread of the calls would. */
    private fun run() {
        while (true) (work.poll() ?: return).run()
    }

    private fun runUntil(what: String, condition: () -> Boolean) {
        while (!condition()) (work.poll(60, TimeUnit.SECONDS) ?: throw AssertionError("waited for: $what")).run()
        run()
    }

    private class FakeCall(
        override val coroutineContext: CoroutineContext,
        val onEnd: suspend () -> Unit,
        val onActive: suspend () -> Unit,
        val onHold: suspend () -> Unit,
        private val begun: CallControlScope.() -> Unit,
    ) : CallControlScope {
        val isAdded = CompletableDeferred<Boolean>()
        val isOver = CompletableDeferred<Unit>()
        var disconnects = 0
        var givesTheSound = true
        var answers = true

        fun begin() = begun(this)

        override fun getCallId() = ParcelUuid(UUID(0, 0))

        override suspend fun setActive() = if (givesTheSound) CallControlResult.Success() else CallControlResult.Error(CallException.ERROR_UNKNOWN)

        override suspend fun setInactive() = CallControlResult.Success()

        override suspend fun answer(callType: Int) = CallControlResult.Success()

        override suspend fun disconnect(disconnectCause: DisconnectCause): CallControlResult {
            disconnects++
            if (!answers) awaitCancellation()
            isOver.complete(Unit)
            return CallControlResult.Success()
        }

        override suspend fun requestEndpointChange(endpoint: CallEndpointCompat) = CallControlResult.Success()

        // As the real ones, they never end by themselves.
        override val currentCallEndpoint: Flow<CallEndpointCompat> = MutableSharedFlow()
        override val availableEndpoints: Flow<List<CallEndpointCompat>> = MutableSharedFlow()
        override val isMuted = MutableStateFlow(false)
    }

    private val calls = mutableListOf<FakeCall>()
    private val telecom = object : Telecom {
        override suspend fun add(
            name: String,
            onEnd: suspend () -> Unit,
            onActive: suspend () -> Unit,
            onHold: suspend () -> Unit,
            begun: CallControlScope.() -> Unit,
        ) {
            assertEquals("Juniper", name)
            val call = FakeCall(currentCoroutineContext(), onEnd, onActive, onHold, begun)
            calls += call
            if (!call.isAdded.await()) throw CallException(CallException.ERROR_CALL_NOT_PERMITTED_AT_PRESENT_TIME)
            call.begin()
            call.isOver.await()
        }
    }
    private val telecomCalls = TelecomCalls(telecom, Executor { work.add(it) }.asCoroutineDispatcher(), answer = 200)

    private class Heard : SystemCallEvents {
        val all = mutableListOf<String>()
        override fun began() { all += "began" }
        override fun refused() { all += "refused" }
        override fun active() { all += "active" }
        override fun onHold() { all += "on hold" }
        override fun muted(isMuted: Boolean) { all += if (isMuted) "muted" else "not muted" }
        override fun ways(ways: SoundWays) = Unit
        override fun ended() { all += "ended" }
    }

    private fun begin(heard: Heard) = telecomCalls.begin(JUNIPER, heard).also {
        run()
        calls.last().isAdded.complete(true)
        run()
    }

    @Test
    fun aCallBeginsAndEndsOnce() {
        val heard = Heard()
        val call = begin(heard)
        call.activate()
        run()
        assertEquals(listOf("began", "active"), heard.all)
        call.end()
        call.end()
        run()
        assertEquals(1, calls.single().disconnects)
        assertEquals("whoever ends it knows it already", listOf("began", "active"), heard.all)
    }

    @Test
    fun aRefusalIsTold() {
        val heard = Heard()
        telecomCalls.begin(JUNIPER, heard)
        run()
        calls.single().isAdded.complete(false)
        run()
        assertEquals(listOf("refused"), heard.all)
    }

    @Test
    fun oneThatIsHungUpWhileAndroidAddsItEndsAsSoonAsItIsThere() {
        val heard = Heard()
        val call = telecomCalls.begin(JUNIPER, heard)
        run()
        call.end()
        run()
        calls.single().isAdded.complete(true)
        run()
        assertEquals(1, calls.single().disconnects)
        assertEquals(emptyList<String>(), heard.all)
    }

    @Test
    fun androidsOwnEndIsTold() {
        val heard = Heard()
        val call = begin(heard)
        calls.single().run { runBlocking { onEnd() }; isOver.complete(Unit) }
        run()
        assertEquals(listOf("began", "ended"), heard.all)
        call.end()
        run()
        assertEquals("it's gone already", 0, calls.single().disconnects)
    }

    @Test
    fun holdAndTheWayBackAreTold() {
        val heard = Heard()
        begin(heard)
        runBlocking {
            calls.single().onHold()
            assertEquals("Android takes the end of this function as the end of the sound", "on hold", heard.all.last())
            calls.single().onActive()
        }
        assertEquals(listOf("began", "on hold", "active"), heard.all)
    }

    @Test
    fun aRefusedSoundIsAHold() {
        val heard = Heard()
        val call = begin(heard)
        calls.single().givesTheSound = false
        call.activate()
        run()
        assertEquals(listOf("began", "on hold"), heard.all)
    }

    @Test
    fun onlyAChangeOfMuteIsNews() {
        val heard = Heard()
        begin(heard)
        assertEquals("that it isn't muted at first says nothing", listOf("began"), heard.all)
        calls.single().isMuted.value = true
        run()
        calls.single().isMuted.value = false
        run()
        assertEquals(listOf("began", "muted", "not muted"), heard.all)
    }

    @Test
    fun theNextCallWaitsForTheEndOfTheLast() {
        val first = telecomCalls.begin(JUNIPER, Heard())
        run()
        first.end()
        val heard = Heard()
        telecomCalls.begin(JUNIPER, heard)
        run()
        assertEquals("Android is still adding the first", 1, calls.size)
        calls.first().isAdded.complete(true)
        run()
        assertEquals(2, calls.size)
        calls.last().isAdded.complete(true)
        run()
        assertEquals(listOf("began"), heard.all)
    }

    @Test
    fun anAndroidThatNeverAnswersHoldsUpNobody() {
        val first = begin(Heard())
        calls.single().answers = false
        first.end()
        telecomCalls.begin(JUNIPER, Heard())
        runUntil("the second call") { calls.size == 2 }
        assertTrue(calls.first().disconnects == 1)
    }

    @Test
    fun oneThatIsHungUpBeforeItsTurnNeverReachesAndroid() {
        val first = telecomCalls.begin(JUNIPER, Heard())
        val heard = Heard()
        val second = telecomCalls.begin(JUNIPER, heard)
        run()
        second.end()
        first.end()
        calls.single().isAdded.complete(true)
        run()
        assertEquals(1, calls.size)
        assertEquals(emptyList<String>(), heard.all)
    }
}

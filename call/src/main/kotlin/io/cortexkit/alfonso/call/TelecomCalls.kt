package io.cortexkit.alfonso.call

import android.content.Context
import android.net.Uri
import android.telecom.DisconnectCause
import androidx.core.telecom.CallAttributesCompat
import androidx.core.telecom.CallControlResult
import androidx.core.telecom.CallControlScope
import androidx.core.telecom.CallEndpointCompat
import androidx.core.telecom.CallException
import androidx.core.telecom.CallsManager
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.emitAll
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.onStart
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull

/** Android answers within five seconds, by its own rule. After that nobody waits for it any more. */
private const val ANSWER = 5_000L

/** The one function of core-telecom that begins a call. It returns when the call is over, and throws when Android refuses it. */
internal interface Telecom {
    suspend fun add(
        name: String,
        onEnd: suspend () -> Unit,
        onActive: suspend () -> Unit,
        onHold: suspend () -> Unit,
        begun: CallControlScope.() -> Unit,
    )
}

internal class AndroidTelecom(private val context: Context) : Telecom {
    private var manager: CallsManager? = null

    override suspend fun add(
        name: String,
        onEnd: suspend () -> Unit,
        onActive: suspend () -> Unit,
        onHold: suspend () -> Unit,
        begun: CallControlScope.() -> Unit,
    ) {
        // A tablet can lack this part of Android altogether. The constructor then throws, which counts as a refusal.
        val manager = manager ?: CallsManager(context).also {
            it.registerAppWithTelecom(CallsManager.CAPABILITY_BASELINE)
            manager = it
        }
        val call = CallAttributesCompat(
            displayName = name,
            // Android wants an address. A Fonso has none, and this one says nothing about whom the call is with.
            address = Uri.fromParts("sip", context.packageName, null),
            direction = CallAttributesCompat.DIRECTION_OUTGOING,
            // From the second release of Android 16 on, Android would otherwise write the call into the phone's list of calls.
            isLogExcluded = true,
        )
        try {
            manager.addCall(
                call,
                onAnswer = {},
                onDisconnect = { onEnd() },
                onSetActive = onActive,
                onSetInactive = onHold,
                block = begun,
            )
        } catch (e: CallException) {
            // Perhaps Android has forgotten the app. The next call introduces it anew.
            this.manager = null
            throw e
        }
    }
}

/**
 * The calls as Android knows them, one after the other: core-telecom refuses a second one while it's still busy with the
 * beginning of the first, and somebody who hangs up and calls again at once would see that as an error.
 */
internal class TelecomCalls(private val telecom: Telecom, thread: CoroutineDispatcher, private val answer: Long = ANSWER) {
    private val scope = CoroutineScope(SupervisorJob() + thread)
    private var last: Job? = null

    fun begin(who: Who, events: SystemCallEvents): SystemCall {
        val call = TelecomCall(scope, telecom, who.name, last, answer, events)
        last = call.job
        return call
    }
}

private class TelecomCall(
    private val scope: CoroutineScope,
    private val telecom: Telecom,
    private val name: String,
    before: Job?,
    private val answer: Long,
    private val events: SystemCallEvents,
) : SystemCall {
    private var control: CallControlScope? = null
    private var isOver = false

    /**
     * What Android says about the sound of the call. It's a job of its own, and not one of the call's as core-telecom proposes:
     * these flows never end, and `addCall` would wait for them for ever.
     */
    private var watching: Job? = null
    private var endpoints = emptyList<CallEndpointCompat>()

    val job = scope.launch {
        before?.join()
        if (!isOver) add()
    }

    private suspend fun add() {
        try {
            telecom.add(
                name,
                onEnd = { isEnded() },
                onActive = { if (!isOver) events.active() },
                onHold = { if (!isOver) events.onHold() },
                begun = { hasBegun(this) },
            )
        } catch (_: Exception) {
            // Whatever it says, it's a refusal, unless we ourselves have given up.
            currentCoroutineContext().ensureActive()
        }
        isEnded()
    }

    private fun hasBegun(control: CallControlScope) {
        this.control = control
        if (isOver) {
            disconnect(control)
            return
        }
        events.began()
        if (!isOver) watching = scope.launch { watch(control) }
    }

    private fun isEnded() {
        if (isOver) return
        isOver = true
        watching?.cancel()
        if (control == null) events.refused() else events.ended()
    }

    private fun CoroutineScope.watch(control: CallControlScope) {
        launch {
            // Android may tell the list before the present way, or the other way round.
            combine(
                control.availableEndpoints.onStart { emit(emptyList()) },
                flow<CallEndpointCompat?> {
                    emit(null)
                    emitAll(control.currentCallEndpoint)
                },
            ) { all, present -> all to present }.collect { (all, present) ->
                endpoints = all
                if (!isOver) events.ways(SoundWays(all.map(::soundWay), present?.let(::soundWay)))
            }
        }
        launch {
            // It says "not muted" when a call begins. Told as news, that would take back what the person has tapped meanwhile.
            var isMuted = false
            control.isMuted.collect {
                if (it != isMuted && !isOver) {
                    isMuted = it
                    events.muted(it)
                }
            }
        }
    }

    override fun activate() {
        val control = control ?: return
        scope.launch {
            val result = answerOf { control.setActive() }
            if (isOver) return@launch
            // The core has no word for a refusal here. "On hold" is what it is: another call has the sound, and the page
            // offers to try again.
            if (result is CallControlResult.Success) events.active() else events.onHold()
        }
    }

    override fun choose(way: SoundWay) {
        val control = control ?: return
        val endpoint = endpoints.find { it.identifier.toString() == way.id } ?: return
        scope.launch { answerOf { control.requestEndpointChange(endpoint) } }
    }

    override fun end() {
        if (isOver) return
        isOver = true
        watching?.cancel()
        // Android can't be told to stop while it's adding a call. Then it hears of the end as soon as it has added it.
        control?.let(::disconnect)
    }

    private fun disconnect(control: CallControlScope) {
        scope.launch {
            answerOf { control.disconnect(DisconnectCause(DisconnectCause.LOCAL)) }
            // The next call waits for the end of this one, so it has to come whether or not Android answers.
            withTimeoutOrNull(answer) { job.join() }
            job.cancel()
        }
    }

    private suspend fun answerOf(question: suspend () -> CallControlResult) = try {
        withTimeoutOrNull(answer) { question() }
    } catch (_: Exception) {
        currentCoroutineContext().ensureActive()
        null
    }
}

internal fun soundWay(endpoint: CallEndpointCompat) = SoundWay(
    endpoint.identifier.toString(),
    when (endpoint.type) {
        CallEndpointCompat.TYPE_EARPIECE -> SoundWay.Kind.Earpiece
        CallEndpointCompat.TYPE_SPEAKER -> SoundWay.Kind.Speaker
        CallEndpointCompat.TYPE_WIRED_HEADSET -> SoundWay.Kind.Headset
        CallEndpointCompat.TYPE_BLUETOOTH -> SoundWay.Kind.Bluetooth
        else -> SoundWay.Kind.Other
    },
    endpoint.name.toString(),
)

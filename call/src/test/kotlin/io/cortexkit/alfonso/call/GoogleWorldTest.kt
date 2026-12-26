package io.cortexkit.alfonso.call

import kotlin.random.Random
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Calls with Google's voices whose connections are lost, replaced and closed at any moment, while late words of old ones still come. The
 * core in it keeps its own promises: it makes a connection only when the one before is gone.
 */
class GoogleWorldTest {
    @Test
    fun thePromisesHoldInAnyWorld() {
        var replaced = 0
        var left = 0
        var told = 0
        for (seed in 0 until 3_000) {
            val world = World(Random(seed), seed)
            repeat(150) { world.step() }
            world.settle()
            replaced += world.replaced
            left += world.left
            told += world.told
        }
        assertTrue("$replaced connections were replaced, $left farewells, $told messages taken", replaced > 1_000 && left > 500 && told > 1_000)
    }

    private class World(private val random: Random, private val seed: Int) {
        var replaced = 0
        var left = 0
        var told = 0
        private var now = 0L
        private val gate = HeldGate { now }
        private val parts = FakeParts()
        private val switchboard = Switchboard(parts, gate, ::hear, {})

        private var numbers = 0L
        private var call = CallNumber(0, 0)
        private var state = State.Over
        private var isReady = false

        /** The only connection about which the switchboard may tell something. */
        private var used: FakeConnection? = null
        private val closes = mutableListOf<Long>()
        private var speaker: FakeConnection? = null

        private enum class State { There, Leaving, Over }

        private fun check(isRight: Boolean, what: String) = assertTrue("seed $seed: $what", isRight)

        private fun hear(report: Report) {
            check(state != State.Over, "$report after the end")
            when (report) {
                is Report.Ready -> isReady = true
                is Report.Closed -> {
                    check(closes.remove(report.close), "an order has one answer")
                    check(used?.isGone != false, "it's still there")
                    used = null
                }
                is Report.Provider, is Report.Told -> check(speaker != null && speaker === used, "a word of an old connection")
                is Report.Offer, is Report.Lost, is Report.Heard -> {
                    check(speaker === used && (closes.isEmpty() || report is Report.Lost && state == State.Leaving), "$report about an old connection")
                }
                is Report.NotReady -> state = State.Over
                // The connection stays for the core's goodbye, if there's one.
                is Report.HangUp, is Report.SoundFailed -> state = if (used != null && closes.isEmpty() && used!!.kind == Kind.Google) State.Leaving else State.Over
                else -> Unit
            }
            if (report is Report.Told) told++
            // A lost connection to OpenAI ends the call.
            val isLost = report is Report.Lost || report is Report.Offer && report.offer == null
            if (isLost && (state == State.Leaving || used?.kind == Kind.OpenAi)) state = State.Over
        }

        private fun order(order: Order) = switchboard.handle(order)

        private fun prepare() {
            call = CallNumber(0, ++numbers)
            state = State.There
            isReady = false
            used = null
            closes.clear()
            order(Order.Prepare(call, JUNIPER))
        }

        private fun makeOffer() {
            if (!isReady || used != null || closes.isNotEmpty()) return
            val isFirst = parts.connections.none { it.call == call }
            order(Order.MakeOffer(call, if (isFirst) Kind.OpenAi else Kind.Google))
            used = parts.connection
            if (!isFirst) replaced++
        }

        /** Something is said by this connection. */
        private fun FakeConnection.says(what: FakeConnection.() -> Unit) {
            speaker = this
            what()
            speaker = null
        }

        /** The next thing that happens in a call in which all goes well. Without it, hardly any would come as far as Google. */
        private fun goesOn() {
            val connection = used
            when {
                parts.questions.isNotEmpty() -> parts.answer(true)
                !isReady -> {
                    parts.services.lastOrNull()?.events?.began()
                    parts.systems.lastOrNull()?.events?.began()
                }
                closes.isNotEmpty() -> connection?.says { goes() }
                connection == null -> makeOffer()
                connection.kind == Kind.OpenAi -> close()
            }
        }

        private fun close() {
            val close = ++numbers
            closes += close
            order(Order.Close(call, close))
        }

        fun step() {
            now += random.nextLong(200)
            if (state == State.There && random.nextInt(3) == 0) goesOn()
            chance()
            look()
        }

        private fun chance() {
            val isThere = state == State.There
            when (random.nextInt(24)) {
                0 -> if (state == State.Over || random.nextInt(20) == 0) prepare()
                1, 2 -> if (isThere) makeOffer()
                3, 4 -> if (isThere && isReady && closes.isEmpty() && random.nextInt(3) == 0) close()
                5, 6 -> if (used?.kind == Kind.Google && closes.isEmpty()) order(Order.Say(call, ++numbers, "a".toByteArray()))
                7 -> if (random.nextInt(4) == 0 && isThere && used?.kind == Kind.Google && closes.isEmpty()) {
                    state = State.Leaving
                    left++
                    order(Order.Farewell(call))
                }
                8 -> if (random.nextInt(4) == 0) {
                    state = State.Over
                    order(Order.HangUp(call))
                }
                9, 10 -> if (isReady && isThere) order(Order.Activate(call))
                11 -> if (isThere) order(Order.Gate(call, sound = true, picture = random.nextBoolean(), now + random.nextLong(1_000)))
                12, 13 -> if (parts.questions.isNotEmpty()) parts.answer(random.nextInt(10) > 0)
                14, 15 -> parts.services.lastOrNull()?.events?.run { if (random.nextInt(60) == 0) hangUp() else began() }
                16, 17 -> parts.systems.lastOrNull()?.events?.run {
                    when (random.nextInt(60)) {
                        0 -> ended()
                        in 1..5 -> onHold()
                        in 6..30 -> active()
                        else -> began()
                    }
                }
                18 -> parts.connections.filter { it.closes > 0 && !it.isGone }.randomOrNull(random)?.says { goes() }
                19 -> parts.laters.randomOrNull(random)?.let { later ->
                    parts.laters -= later
                    val leavesNow = parts.laters.isEmpty() && state == State.Leaving
                    later.second()
                    if (leavesNow) state = State.Over
                }
                else -> (if (random.nextInt(3) > 0) parts.connections.lastOrNull() else parts.connections.randomOrNull(random))?.says {
                    when (random.nextInt(12)) {
                        0 -> events.lost()
                        1 -> if (random.nextInt(10) == 0) events.soundFailed()
                        2 -> if (kind == Kind.Google) events.offer(null)
                        3, 4 -> events.offer(Sdp("v=0"))
                        5 -> events.heard(Side.Fonso)
                        6, 7, 8 -> said.randomOrNull(random)?.second?.invoke()
                        else -> events.message("a".toByteArray())
                    }
                }
            }
        }

        private fun look() {
            if (state == State.Leaving || state == State.Over) {
                check(!gate.letsSound(call) && !gate.letsPicture(call) && !parts.isDarkAtEar, "something goes on after the call")
                check(parts.connections.none { it.isSoundOn }, "the microphone is open after the call")
                check((parts.services.map { it.ends } + parts.systems.map { it.ends }).all { it == 1 }, "a part of Android's stays")
            }
            check(parts.connections.all { it.closes <= 1 }, "closed twice")
            val open = parts.connections.count { it.closes == 0 }
            check(open <= 1 && (state != State.Over || open == 0), "$open are open in $state")
            if (gate.letsSound(call)) check(parts.connections.lastOrNull { it.call == call }?.isHushed != true, "sound in the farewell")
        }

        fun settle() {
            parts.connections.filter { it.closes > 0 && !it.isGone }.forEach { it.says { goes() } }
            assertEquals("seed $seed: orders to close without an answer", emptyList<Long>(), closes.filter { state != State.Over && state != State.Leaving })
            state = State.Over
            order(Order.HangUp(call))
            look()
            assertFalse(parts.connections.any { it.closes == 0 })
        }
    }
}

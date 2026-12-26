package io.cortexkit.alfonso.call

import kotlin.random.Random
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Orders, Android and the provider in any order: answers that are late, come twice or never, calls that end anywhere. After every
 * step the promises of [Switchboard] are looked at.
 */
class RandomWorldTest {
    @Test
    fun thePromisesHoldInAnyWorld() {
        var ready = 0
        var cameras = 0
        for (seed in 0 until 3_000) {
            val world = World(Random(seed), seed)
            repeat(120) { world.step() }
            world.settle()
            ready += world.reports.count { it is Report.Active }
            cameras += world.reports.count { it is Report.CameraOn }
        }
        // Worlds in which nothing ever begins would keep every promise.
        assertTrue("$ready calls had the sound", ready > 1_000)
        assertTrue("$cameras cameras were on", cameras > 100)
    }

    private class World(private val random: Random, private val seed: Int) {
        private var now = 0L
        private val gate = HeldGate { now }
        private val parts = FakeParts()
        val reports = mutableListOf<Report>()
        private val switchboard = Switchboard(parts, gate, ::hear, {})

        private var numbers = 0L
        private var call = CallNumber(0, 0)
        private val over = mutableSetOf(call)
        private var shut = false

        /** Which answers each call's orders still wait for. */
        private val waiting = mutableListOf<Pair<CallNumber, (Report) -> Boolean>>()

        private fun hear(report: Report) {
            reports += report
            val about = when (report) {
                is Report.Ready -> report.call
                is Report.NotReady -> report.call
                is Report.Offer -> report.call
                is Report.Active -> report.call
                is Report.OnHold -> report.call
                is Report.Lost -> report.call
                is Report.SoundFailed -> report.call
                is Report.Provider -> report.call
                is Report.Heard -> report.call
                is Report.Mute -> report.call
                is Report.HangUp -> report.call
                is Report.CameraOn, is Report.CameraOff -> call
                is Report.Closed, is Report.Told -> throw AssertionError("seed $seed: nobody has asked for that")
            }
            assertTrue("seed $seed: $report after its call has ended", about !in over)
            val answered = waiting.indexOfFirst { it.first == about && it.second(report) }
            if (answered >= 0) {
                waiting.removeAt(answered)
            } else if (report is Report.Ready || report is Report.Offer || report is Report.CameraOn) {
                throw AssertionError("seed $seed: $report answers nothing")
            }
            val isEnd = when (report) {
                is Report.NotReady, is Report.Lost, is Report.SoundFailed, is Report.HangUp -> true
                is Report.Offer -> report.offer == null
                else -> false
            }
            if (isEnd) isOver(about)
        }

        private fun isOver(call: CallNumber) {
            over += call
            waiting.removeAll { it.first == call }
        }

        private fun order(order: Order, answer: ((Report) -> Boolean)? = null) {
            if (answer != null && call !in over) waiting += call to answer
            switchboard.handle(order)
        }

        private fun prepare() {
            if (call !in over) isOver(call)
            call = CallNumber(0, ++numbers)
            order(Order.Prepare(call, JUNIPER)) { it is Report.Ready || it is Report.NotReady }
        }

        private var isReady = false

        /** Whose turn it is to say something: mostly the newest, which is that of the present call, and sometimes one of a call that is over. */
        private fun <T : Any> newestOrAny(all: List<T>): T? = if (random.nextInt(4) > 0) all.lastOrNull() else all.randomOrNull(random)

        fun step() {
            now += random.nextLong(200)
            isReady = reports.any { it == Report.Ready(call) }
            val connection = parts.connections.lastOrNull { it.call == call }
            when (random.nextInt(26)) {
                0 -> if (call in over || random.nextInt(8) == 0) prepare()
                1 -> if (isReady && connection == null) order(Order.MakeOffer(call, Kind.OpenAi)) { it is Report.Offer }
                2 -> order(Order.Connect(call, Sdp("v=0")))
                3, 4 -> if (isReady) order(Order.Activate(call)) { it is Report.Active || it is Report.OnHold }
                5, 6 -> order(Order.Gate(call, random.nextBoolean(), random.nextBoolean(), now + random.nextLong(1_000)))
                7, 8 -> if (isReady) {
                    val camera = ++numbers
                    order(Order.StartCamera(call, camera, Lens.entries.random(random))) {
                        it == Report.CameraOn(camera) || it is Report.CameraOff && it.camera == camera
                    }
                }
                9 -> order(Order.StopCamera(call))
                10 -> if (random.nextInt(4) == 0) {
                    isOver(call)
                    order(Order.HangUp(call))
                }
                11 -> order(Order.HangUp(CallNumber(0, random.nextLong(numbers + 1))).also { if (it.call == call) isOver(call) })
                in 12..15 -> if (parts.questions.isNotEmpty()) {
                    val question = parts.questions.random(random)
                    if (random.nextInt(5) > 0) parts.questions -= question
                    question(random.nextInt(8) > 0)
                }
                16, 17 -> newestOrAny(parts.services)?.let { service ->
                    when (random.nextInt(40)) {
                        0 -> service.events.refused()
                        1 -> service.events.gone()
                        2 -> service.events.hangUp()
                        else -> service.events.began()
                    }
                }
                18, 19, 20, 21 -> newestOrAny(parts.systems)?.let { system ->
                    when (random.nextInt(40)) {
                        0 -> system.events.refused()
                        1 -> system.events.ended()
                        in 30..39 -> SoundWay("1", SoundWay.Kind.entries.random(random), "").let { system.events.ways(SoundWays(listOf(it), it)) }
                        2, 3 -> system.events.onHold()
                        in 4..15 -> system.events.active()
                        else -> system.events.began()
                    }
                }
                else -> newestOrAny(parts.connections)?.let { any ->
                    when (random.nextInt(40)) {
                        0 -> any.events.lost()
                        1 -> any.events.offer(null)
                        in 2..14 -> any.events.offer(Sdp("v=0"))
                        15 -> any.off?.invoke()
                        16 -> any.events.heard(Side.Fonso)
                        17 -> any.events.soundFailed()
                        else -> any.on?.invoke()
                    }
                }
            }
            look()
        }

        private fun look() {
            for (number in 0..numbers) {
                val some = CallNumber(0, number)
                val ends = parts.ends(some)
                if (some in over) {
                    assertTrue("seed $seed: a call that is over has parts that ended $ends times", ends.all { it == 1 })
                    assertTrue("seed $seed: something leaves after the end", !gate.letsSound(some) && !gate.letsPicture(some))
                } else {
                    assertTrue("seed $seed: a call that runs has lost a part: $ends", ends.all { it == 0 })
                }
            }
            val connection = parts.connections.lastOrNull { it.call == call }
            if (parts.isDarkAtEar) {
                assertTrue("seed $seed: a dark screen without a call at the ear", call !in over && connection?.lens == null)
                assertTrue("seed $seed: a dark screen without the sound", connection == null || connection.isSoundOn)
            }
            if (connection == null) return
            if (!connection.isSoundOn) {
                assertTrue("seed $seed: something leaves without Android's sound", !gate.letsSound(call) && !gate.letsPicture(call))
            }
        }

        /** Whoever still waits gets an answer now, as in a world that works. Then no order may be left without one. */
        fun settle() {
            if (call in over) return
            repeat(3) {
                parts.questions.toList().also { parts.questions.clear() }.forEach { it(true) }
                parts.services.last().events.began()
                parts.systems.lastOrNull { it.call == call }?.events?.run { began(); active() }
                parts.connections.lastOrNull { it.call == call }?.run {
                    events.offer(Sdp("v=0"))
                    on?.invoke()
                }
                look()
            }
            // Two wishes for the sound at the same time are one, and Android's one answer is for both.
            val left = waiting.filterNot { it.second(Report.Active(call)) }
            assertEquals("seed $seed: orders without an answer", 0, left.size)
        }
    }
}

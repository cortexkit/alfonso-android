package io.cortexkit.alfonso.call

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** What is different with Google's voices: a connection can be replaced, and it stays for a moment after the call. */
class GoogleCallTest {
    private var now = 0L
    private val gate = HeldGate { now }
    private val parts = FakeParts()
    private val reports = mutableListOf<Report>()
    private val ways = mutableListOf<SoundWays>()
    private val switchboard = Switchboard(parts, gate, reports::add, ways::add)

    private fun give(vararg orders: Order) = orders.forEach(switchboard::handle)

    private fun told() = reports.toList().also { reports.clear() }

    /** Up to the offer for OpenAI, with which each call begins. */
    private fun getReady(call: CallNumber = ONE) {
        give(Order.Prepare(call, JUNIPER))
        parts.answer(true)
        parts.service.events.began()
        parts.system.events.began()
        give(Order.MakeOffer(call, Kind.OpenAi))
        parts.connection.events.offer(Sdp("v=0"))
        assertEquals(2, told().size)
    }

    /** The old connection goes, and one to Google takes its place. */
    private fun connect(call: CallNumber = ONE, close: Long = 1) {
        give(Order.Close(call, close))
        parts.connection.goes()
        give(Order.MakeOffer(call, Kind.Google))
        parts.connection.events.offer(Sdp("v=0"))
        give(Order.Connect(call, Sdp("v=0 answer")))
    }

    private fun openTheGate(call: CallNumber = ONE) {
        give(Order.Gate(call, sound = true, picture = true, until = 100_000))
        now += OLD_SOUND
    }

    private fun begin(call: CallNumber = ONE) {
        getReady(call)
        connect(call)
        give(Order.Activate(call))
        parts.system.events.active()
        openTheGate(call)
        told()
        assertTrue(gate.letsSound(call) && parts.connection.isSoundOn)
    }

    private fun assertOnlyTheConnectionStays(call: CallNumber = ONE) {
        assertFalse(gate.letsSound(call) || gate.letsPicture(call))
        assertEquals("Android's part is over", listOf(1, 1), listOf(parts.service.ends, parts.system.ends))
        assertEquals(SoundWays.None, ways.last())
        assertFalse(parts.isDarkAtEar)
        val connection = parts.connection
        assertTrue(connection.isHushed && !connection.isSoundOn && connection.lens == null)
        assertEquals("its channel is open", 0, connection.closes)
    }

    // ---- One connection after the other ----

    @Test
    fun closedIsToldOnlyWhenItIsReallyGone() {
        getReady()
        val old = parts.connection
        give(Order.Close(ONE, 7))
        assertEquals(1, old.closes)
        assertEquals("it takes a while", emptyList<Report>(), told())
        give(Order.MakeOffer(ONE, Kind.Google))
        assertEquals("nothing beside the old one", 1, parts.connections.size)
        val last = "the last count".toByteArray()
        old.events.message(last)
        assertEquals("that has still arrived", listOf(last), told().map { (it as Report.Provider).message })
        old.goes()
        assertEquals(listOf(Report.Closed(7)), told())

        old.events.message(last)
        old.events.offer(Sdp("v=0"))
        old.events.lost()
        old.events.soundFailed()
        old.events.heard(Side.Fonso)
        assertEquals("nothing about it afterwards", emptyList<Report>(), told())
        assertEquals("the call is still there", listOf(0, 0), listOf(parts.service.ends, parts.system.ends))

        give(Order.MakeOffer(ONE, Kind.Google))
        assertEquals(Kind.Google, parts.connection.kind)
        old.events.lost()
        old.events.message(last)
        assertEquals("nor beside the new one", emptyList<Report>(), told())
        parts.connection.events.offer(Sdp("v=0"))
        assertTrue(told().single() is Report.Offer)
    }

    @Test
    fun closingWhatIsNotThereIsAnsweredAtOnce() {
        give(Order.Prepare(ONE, JUNIPER), Order.Close(ONE, 3), Order.Close(TWO, 4))
        assertEquals("a call that nobody knows gets no answer", listOf(Report.Closed(3)), told())
    }

    @Test
    fun whileItClosesOnlyMessagesAreTold() {
        begin()
        give(Order.StartCamera(ONE, 9, Lens.Back))
        val old = parts.connection
        give(Order.Close(ONE, 7))
        assertEquals("each order gets its answer", listOf(Report.CameraOff(9, CameraTrouble.Failed)), told())
        assertEquals(null, old.lens)
        old.events.lost()
        old.events.soundFailed()
        old.events.heard(Side.Person)
        assertEquals("the call doesn't end by it", emptyList<Report>(), told())
        assertEquals(0, parts.service.ends)
    }

    @Test
    fun aLostConnectionToGoogleIsToldOnceAndEndsNothing() {
        begin()
        parts.connection.events.lost()
        parts.connection.events.lost()
        assertEquals(listOf(Report.Lost(ONE)), told())
        assertEquals("the core closes it", listOf(0, 0, 0), parts.ends(ONE).let { it.take(2) + it.last() })

        connect(close = 8)
        assertTrue("the new one has the call's sound", parts.connection.isSoundOn)
        assertTrue(gate.letsSound(ONE))
        assertEquals("the notification counts on", 1, parts.service.runs)
        assertEquals(1, parts.system.activations)
        assertEquals(listOf(Report.Closed(8)), told().filter { it is Report.Closed })
    }

    @Test
    fun aConnectionThatComesOnHoldStaysSilent() {
        begin()
        parts.system.events.onHold()
        connect(close = 8)
        assertFalse(parts.connection.isSoundOn)
        parts.system.events.active()
        assertTrue(parts.connection.isSoundOn)
    }

    @Test
    fun anOfferForGoogleThatCannotBeMadeEndsNothing() {
        for (fails in listOf<FakeConnection.() -> Unit>({ events.offer(null) }, { events.lost() })) {
            val test = GoogleCallTest()
            with(test) {
                begin()
                give(Order.Close(ONE, 2))
                parts.connection.goes()
                give(Order.MakeOffer(ONE, Kind.Google))
                told()
                parts.connection.fails()
                parts.connection.fails()
                assertEquals(listOf(Report.Offer(ONE, null)), told())
                assertEquals(0, parts.service.ends)
                connect(close = 3)
                assertTrue(told().contains(Report.Closed(3)))
            }
        }
    }

    // ---- What Google is told ----

    @Test
    fun whatGoogleHasTakenIsTold() {
        begin()
        give(Order.Say(ONE, 1, "a".toByteArray()), Order.Say(ONE, 2, "b".toByteArray()), Order.Say(TWO, 3, "c".toByteArray()))
        val said = parts.connection.said
        assertEquals(listOf("a", "b"), said.map { it.first })
        assertEquals(emptyList<Report>(), told())
        said[0].second()
        assertEquals(listOf(Report.Told(1)), told())
        // The channel has taken the other one while the connection was being closed.
        give(Order.Close(ONE, 9))
        said[1].second()
        parts.connection.goes()
        assertEquals(listOf(Report.Told(2), Report.Closed(9)), told())
        said[1].second()
        assertEquals(emptyList<Report>(), told())
    }

    // ---- The end ----

    @Test
    fun theFarewellLeavesOnlyASilentConnection() {
        begin()
        give(Order.StartCamera(ONE, 9, Lens.Back))
        parts.connection.on!!()
        told()
        give(Order.Farewell(ONE), Order.Farewell(ONE), Order.Say(ONE, 5, "it's over".toByteArray()))
        assertOnlyTheConnectionStays()
        assertEquals("it's over", parts.connection.said.single().first)
        parts.connection.said.single().second()
        val last = "the last count".toByteArray()
        parts.connection.events.message(last)
        val told = told()
        assertEquals(Report.Told(5), told[0])
        assertEquals(last, (told[1] as Report.Provider).message)
        parts.connection.events.heard(Side.Fonso)
        parts.connection.events.soundFailed()
        assertEquals(emptyList<Report>(), told())
        assertOnlyTheConnectionStays()

        give(Order.HangUp(ONE), Order.HangUp(ONE))
        assertEquals("each part once", listOf(1, 1, 1), parts.ends(ONE).let { it.take(2) + it.last() })
        parts.connection.events.message(last)
        parts.connection.events.lost()
        assertEquals(emptyList<Report>(), told())
    }

    @Test
    fun theNextCallCanBeginRightBehindTheHangUp() {
        begin(ONE)
        give(Order.Farewell(ONE))
        val old = parts.connection
        give(Order.HangUp(ONE), Order.Prepare(TWO, JUNIPER))
        assertEquals(1, old.closes)
        old.events.message("late".toByteArray())
        old.events.lost()
        assertEquals(emptyList<Report>(), told())
        parts.answer(true)
        parts.service.events.began()
        parts.system.events.began()
        assertEquals(listOf(Report.Ready(TWO)), told())
        // The time of the first call's farewell is over now, and that is about nobody any more.
        parts.laters.forEach { it.second() }
        assertEquals(0, parts.service.ends)
    }

    /** A core that has died doesn't send that. */
    @Test
    fun theNextCallCanBeginWithoutTheHangUp() {
        begin(ONE)
        give(Order.Farewell(ONE), Order.Prepare(TWO, JUNIPER))
        assertEquals(1, parts.connection.closes)
    }

    @Test
    fun aFarewellThatTheCoreForgetsEndsByItself() {
        begin()
        give(Order.Farewell(ONE))
        val (milliseconds, ends) = parts.laters.single()
        assertTrue("the core waits for three seconds", milliseconds > 3_000)
        ends()
        ends()
        assertEquals(1, parts.connection.closes)
    }

    @Test
    fun aLossInTheFarewellIsTold() {
        begin()
        give(Order.Farewell(ONE))
        parts.connection.events.lost()
        assertEquals(listOf(Report.Lost(ONE)), told())
        assertEquals(1, parts.connection.closes)
    }

    /** The person hangs up in the notification or in a car. The core then says goodbye to Google as after its own button. */
    @Test
    fun whoeverHangsUpOutsideOfTheAppLeavesTheLastCountToGoogle() {
        val ends = listOf<Pair<GoogleCallTest.() -> Unit, Report>>(
            Pair({ parts.service.events.hangUp() }, Report.HangUp(ONE)),
            Pair({ parts.system.events.ended() }, Report.HangUp(ONE)),
            Pair({ parts.connection.events.soundFailed() }, Report.SoundFailed(ONE)),
        )
        for ((end, report) in ends) {
            val test = GoogleCallTest()
            with(test) {
                begin()
                end()
                assertEquals(listOf(report), told())
                assertOnlyTheConnectionStays()
                give(Order.Farewell(ONE), Order.Say(ONE, 5, "it's over".toByteArray()))
                assertEquals(1, parts.connection.said.size)
                give(Order.HangUp(ONE))
                assertEquals(1, parts.connection.closes)
            }
        }
    }

    @Test
    fun hangingUpWhileAConnectionIsBeingReplacedEndsEverything() {
        begin()
        val old = parts.connection
        give(Order.Close(ONE, 7), Order.HangUp(ONE))
        old.goes()
        old.events.message("late".toByteArray())
        assertEquals(emptyList<Report>(), told())
        assertEquals("each part once", listOf(1, 1), listOf(parts.service.ends, parts.system.ends))
        assertEquals(1, old.closes)
    }

    @Test
    fun oneThatFailsToFallSilentLeavesNothingElseOpen() {
        begin()
        parts.connection.failsToClose = true
        give(Order.Farewell(ONE), Order.HangUp(ONE))
        assertEquals(listOf(1, 1, 1), parts.ends(ONE).let { it.take(2) + it.last() })
    }
}

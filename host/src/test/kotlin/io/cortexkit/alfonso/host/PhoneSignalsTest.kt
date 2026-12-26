package io.cortexkit.alfonso.host

import java.net.InetAddress
import org.junit.Assert.assertEquals
import org.junit.Test

class PhoneSignalsTest {
    private val names = GivenNames("Mina's phone |\u202e", "Xiaomi", "POCO C71")
    private val later = PlayedLater()
    private val told = mutableListOf<Signal>()
    private val signals = PhoneSignals(later) { told += it }

    private val home = connected(1, "192.168.1.20")
    private val other = connected(2, "10.0.0.7")

    /** What was told since the last call. */
    private fun told() = told.toList().also { told.clear() }

    private fun open(inFront: Boolean = true, network: NetworkState = home) {
        if (inFront) signals.screenStarted()
        assertEquals(Answer.OpeningState(names, inFront, network, isLocalNetworkAllowed = true), signals.openingState(names, true) { network })
    }

    @Test
    fun nothingIsToldBeforeTheCoreAskedForTheOpeningState() {
        signals.networkIs(home)
        signals.screenStarted()
        signals.timeChanged()
        signals.lowMemory()
        signals.networkIs(other)
        assertEquals(emptyList<Signal>(), told())

        val state = signals.openingState(names, true) { error("the network is known already") }

        assertEquals(Answer.OpeningState(names, true, other, isLocalNetworkAllowed = true), state)
        assertEquals("the opening state is no change", emptyList<Signal>(), told())
    }

    @Test
    fun theFirstReportAfterOpeningIsNoChange() {
        open()
        signals.networkIs(home)
        assertEquals(emptyList<Signal>(), told())
    }

    @Test
    fun aReportThatArrivesWhileAndroidIsAskedIsNewer() {
        val state = signals.openingState(names, true) { signals.networkIs(other); home }
        assertEquals(other, state.network)
    }

    @Test
    fun aCoreThatBeganWithoutAnAnswerHearsOfTheNetworkAllTheSame() {
        signals.screenStarted()
        signals.openingFailed()
        assertEquals("nobody knows one yet", emptyList<Signal>(), told())
        signals.networkIs(home)
        signals.localNetworkIs(false)
        assertEquals(listOf(Signal.Network(home), Signal.LocalNetwork(false)), told())
    }

    @Test
    fun whatIsKnownWhenTheAnswerFailsIsToldAtOnce() {
        signals.networkIs(home)
        signals.openingFailed()
        assertEquals("the core takes the app for being in front", listOf(Signal.Network(home), Signal.Back), told())
        signals.screenStarted()
        assertEquals(listOf(Signal.Network(home), Signal.Front), told())
    }

    @Test
    fun aChangeIsToldOnce() {
        open()
        repeat(3) { signals.networkIs(other) }
        repeat(2) { signals.networkIs(NetworkState.None) }
        signals.networkIs(other)
        assertEquals(listOf(other, NetworkState.None, other).map(Signal::Network), told())
    }

    @Test
    fun aDecisionAboutTheNetworkAtHomeIsToldOnce() {
        signals.localNetworkIs(false)
        assertEquals("nobody listens yet", emptyList<Signal>(), told())
        open()
        repeat(2) { signals.localNetworkIs(true) }
        repeat(2) { signals.localNetworkIs(false) }
        assertEquals(listOf(Signal.LocalNetwork(false)), told())
    }

    @Test
    fun aDarkDisplayIsToldAlsoInTheBack() {
        signals.displayIsDark()
        assertEquals("nobody listens yet", emptyList<Signal>(), told())
        open(inFront = false)
        repeat(2) { signals.displayIsDark() }
        assertEquals(listOf(Signal.Locked, Signal.Locked), told())
    }

    @Test
    fun anOpenLockIsToldEachTime() {
        signals.lockIsOpen()
        assertEquals("nobody listens yet", emptyList<Signal>(), told())
        open()
        signals.displayIsDark()
        repeat(2) { signals.lockIsOpen() }
        assertEquals(listOf(Signal.Locked, Signal.Unlocked, Signal.Unlocked), told())
    }

    @Test
    fun aTurnOfThePhoneTellsNothing() {
        open()
        repeat(3) {
            signals.screenStopped()
            later.pass(299)
            signals.screenStarted()
            later.pass(1000)
        }
        assertEquals(emptyList<Signal>(), told())
    }

    @Test
    fun aChangeOfScreensTellsNothing() {
        open()
        // Android starts the next activity before it stops the present one.
        signals.screenStarted()
        signals.screenStopped()
        later.pass(1000)
        assertEquals(emptyList<Signal>(), told())
    }

    @Test
    fun theHomeButtonTellsBackOnceAndTheReturnTellsTheNetworkFirst() {
        open()
        signals.screenStopped()
        later.pass(299)
        assertEquals(emptyList<Signal>(), told())
        later.pass(1)
        assertEquals(listOf(Signal.Back), told())
        later.pass(10_000)
        assertEquals(emptyList<Signal>(), told())

        signals.screenStarted()
        assertEquals("the network is told even if it is the same", listOf(Signal.Network(home), Signal.Front), told())
    }

    @Test
    fun inTheBackNoNetworkIsToldAndTheReturnTellsOnlyThePresentOne() {
        open()
        signals.screenStopped()
        later.pass(300)
        told()

        signals.networkIs(NetworkState.None)
        signals.networkIs(home)
        signals.networkIs(other)
        assertEquals(emptyList<Signal>(), told())

        signals.screenStarted()
        assertEquals(listOf(Signal.Network(other), Signal.Front), told())
    }

    @Test
    fun workInTheBackHearsOfThePresentNetworkAtOnceAndOfEachChange() {
        open()
        signals.screenStopped()
        later.pass(300)
        signals.networkIs(other)
        told()

        signals.isWorking(true)
        assertEquals("before anything else", listOf(Signal.Network(other)), told())
        signals.networkIs(other)
        signals.networkIs(NetworkState.None)
        assertEquals(listOf(Signal.Network(NetworkState.None)), told())

        // A call beside the job. The end of the first one doesn't silence the other.
        signals.isWorking(true)
        signals.isWorking(false)
        signals.networkIs(home)
        assertEquals(listOf(Signal.Network(home)), told())
        signals.isWorking(false)
        signals.networkIs(other)
        assertEquals("the rule for the back holds again", emptyList<Signal>(), told())
        // An end too many takes nothing from the next one.
        signals.isWorking(false)
        signals.isWorking(true)
        assertEquals(listOf(Signal.Network(other)), told())
    }

    /** Android starts the process only for the work, and has no network ready yet. */
    @Test
    fun workThatStartsTheAppHearsOfTheNetworkThatComesAfterTheOpening() {
        signals.isWorking(true)
        assertEquals("nobody listens yet", emptyList<Signal>(), told())
        open(inFront = false, network = NetworkState.None)
        signals.networkIs(home)
        assertEquals(listOf(Signal.Network(home)), told())
    }

    @Test
    fun anotherProxyInTheSameNetworkIsAChange() {
        open()
        val firm = (home as NetworkState.Connected).copy(proxy = PhoneProxy("proxy.example", 8080, listOf("*.example")))
        repeat(2) { signals.networkIs(firm) }
        signals.networkIs(home)
        assertEquals(listOf(firm, home).map(Signal::Network), told())
        assertEquals("no text says which one", false, "proxy.example" in firm.toString())
    }

    /** An alert can start the process, long before a person opens the app. */
    @Test
    fun theFirstScreenAfterOpeningTellsTheNetworkOnlyWhenItChanged() {
        open(inFront = false)
        signals.screenStarted()
        assertEquals(listOf(Signal.Front), told())
    }

    @Test
    fun theFirstScreenAfterOpeningTellsAChangeBeforeFront() {
        open(inFront = false)
        signals.networkIs(other)
        assertEquals(emptyList<Signal>(), told())
        signals.screenStarted()
        assertEquals(listOf(Signal.Network(other), Signal.Front), told())
    }

    @Test
    fun aNewCoreInTheSameProcessStartsWithThePresentState() {
        open()
        signals.networkIs(other)
        told()
        val state = signals.openingState(names, true) { error("the network is known already") }
        assertEquals(Answer.OpeningState(names, true, other, isLocalNetworkAllowed = true), state)
        signals.networkIs(other)
        assertEquals(emptyList<Signal>(), told())
    }

    @Test
    fun aScreenFromBeforeTheCountingDoesNotDisturbIt() {
        open(inFront = false)
        signals.screenStopped()
        later.pass(1000)
        signals.screenStarted()
        assertEquals(listOf(Signal.Front), told())
    }

    @Test
    fun aScreenOfAnotherProcessKeepsTheAppInFront() {
        open()
        // Its own screen goes when the other one is there, and comes back before that one goes.
        signals.isShownElsewhere(true)
        signals.screenStopped()
        later.pass(60_000)
        signals.screenStarted()
        signals.isShownElsewhere(false)
        later.pass(1000)
        assertEquals("nothing has changed for the core", emptyList<Signal>(), told())
    }

    @Test
    fun anotherProcessThatSaysItTwiceCountsOnce() {
        open()
        repeat(2) { signals.isShownElsewhere(true) }
        signals.screenStopped()
        // The person has left the app from there, or the process has died.
        repeat(2) { signals.isShownElsewhere(false) }
        later.pass(1000)
        assertEquals(listOf(Signal.Back), told())
        signals.screenStarted()
        assertEquals(listOf(Signal.Network(home), Signal.Front), told())
    }

    @Test
    fun timeAndMemoryAreToldInTheBackToo() {
        open(inFront = false)
        signals.timeChanged()
        signals.lowMemory()
        assertEquals(listOf(Signal.TimeChanged, Signal.LowMemory), told())
    }

    private fun connected(connection: Long, address: String): NetworkState =
        NetworkState.Connected(setOf(connection), setOf(PhoneAddress(InetAddress.getByName(address), 24)), isMetered = false, proxy = null)
}

/** A clock that moves only when the test says so. */
private class PlayedLater : Later {
    private var now = 0L
    private val waiting = mutableMapOf<Runnable, Long>()

    override fun after(milliseconds: Long, action: Runnable) {
        waiting[action] = now + milliseconds
    }

    override fun cancel(action: Runnable) {
        waiting.remove(action)
    }

    fun pass(milliseconds: Long) {
        now += milliseconds
        val due = waiting.filterValues { it <= now }.keys
        waiting.keys.removeAll(due)
        due.forEach(Runnable::run)
    }
}

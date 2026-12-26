package io.cortexkit.alfonso.host

/** A turn of the phone ends one screen and starts the next, and must not look like a visit to the back. */
private const val BACK_AFTER_MILLISECONDS = 300L

/** Runs something later on the main thread. */
internal interface Later {
    fun after(milliseconds: Long, action: Runnable)
    fun cancel(action: Runnable)
}

/**
 * Decides which signals the core gets, and when.
 *
 * [tell] is called while this object is locked. That way every signal which comes
 * after an answer to [Question.OpeningState] is newer than that answer. So [tell]
 * must return at once.
 */
internal class PhoneSignals(private val later: Later, private val tell: (Signal) -> Unit) {
    /** The network at this moment. Null until Android has said something about it. */
    private var network: NetworkState? = null

    /** The network that the core knows. Null until it has asked for the opening state: before that, nobody listens. */
    private var toldNetwork: NetworkState? = null
    private var toldBack = false

    /** Whether the app may connect to devices at home, as the core knows it. */
    private var localNetwork: Boolean? = null

    private var screens = 0
    private var isElsewhere = false
    private var inFront = false
    private val goBack = Runnable(::screensAreGone)

    /** How many things have to reach a computer although nobody may look. */
    private var works = 0

    /**
     * What a new core has to know. [read] asks Android for the network. It may take a
     * while, and is used only when Android hasn't reported anything by itself yet.
     */
    fun openingState(names: GivenNames, isLocalNetworkAllowed: Boolean, read: () -> NetworkState): Answer.OpeningState {
        // Read before locking, because the main thread would wait for the lock.
        val state = synchronized(this) { network } ?: read()
        return synchronized(this) {
            val present = network ?: state
            network = present
            toldNetwork = present
            toldBack = false
            localNetwork = isLocalNetworkAllowed
            Answer.OpeningState(names, inFront, present, isLocalNetworkAllowed)
        }
    }

    /**
     * The question had no answer. After some tries the core goes on without one: in front, without a network, and allowed to connect at home. So
     * it has to hear everything that is different, now and from now on. Without this it would never hear of a network again.
     */
    @Synchronized
    fun openingFailed() {
        toldNetwork = NetworkState.None
        localNetwork = true
        tellNetwork(always = false)
        toldBack = !inFront
        if (toldBack) tell(Signal.Back)
    }

    @Synchronized
    fun screenStarted() {
        screens++
        later.cancel(goBack)
        if (inFront) return
        inFront = true
        if (toldNetwork == null) return
        // At a return the core hears the network in any case: its connections have
        // slept, and it shouldn't have to guess whether they can still be good.
        tellNetwork(always = toldBack)
        toldBack = false
        tell(Signal.Front)
    }

    @Synchronized
    fun screenStopped() {
        // A screen that was started before anybody counted can stop, too.
        if (screens == 0) return
        screens--
        if (screens == 0) later.after(BACK_AFTER_MILLISECONDS, goBack)
    }

    /** Counts as one more screen. The two processes don't change over in one moment, and the wait before the back covers that, too. */
    @Synchronized
    fun isShownElsewhere(isShown: Boolean) {
        if (isShown == isElsewhere) return
        isElsewhere = isShown
        if (isShown) screenStarted() else screenStopped()
    }

    @Synchronized
    private fun screensAreGone() {
        if (screens > 0 || !inFront) return
        inFront = false
        if (toldNetwork == null) return
        toldBack = true
        tell(Signal.Back)
    }

    @Synchronized
    fun networkIs(state: NetworkState) {
        network = state
        if ((inFront || works > 0) && toldNetwork != null) tellNetwork(always = false)
    }

    /** In the back the core hears of no network, and what it knows can be an old one when something has to leave. */
    @Synchronized
    fun isWorking(isIt: Boolean) {
        if (isIt) works++ else if (works > 0) works--
        // Before the core has asked for the opening state, nobody listens, and that brings the present network.
        if (isIt && toldNetwork != null) tellNetwork(always = false)
    }

    @Synchronized
    fun timeChanged() {
        if (toldNetwork != null) tell(Signal.TimeChanged)
    }

    /** To be said whenever the person may have decided about it. */
    @Synchronized
    fun localNetworkIs(allowed: Boolean) {
        if (localNetwork == null || localNetwork == allowed) return
        localNetwork = allowed
        tell(Signal.LocalNetwork(allowed))
    }

    @Synchronized
    fun displayIsDark() {
        if (toldNetwork != null) tell(Signal.Locked)
    }

    @Synchronized
    fun lockIsOpen() {
        if (toldNetwork != null) tell(Signal.Unlocked)
    }

    @Synchronized
    fun lowMemory() {
        if (toldNetwork != null) tell(Signal.LowMemory)
    }

    private fun tellNetwork(always: Boolean) {
        val present = network ?: return
        if (present == toldNetwork && !always) return
        toldNetwork = present
        tell(Signal.Network(present))
    }
}

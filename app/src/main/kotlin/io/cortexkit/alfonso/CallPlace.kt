package io.cortexkit.alfonso

import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.CallNumber
import io.cortexkit.alfonso.bridge.CallPage
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.OnCall
import io.cortexkit.alfonso.bridge.call.State
import io.cortexkit.alfonso.navigation.Where
import java.security.SecureRandom

/**
 * Whether the page of a call lies over the other pages, and what may be seen of the app while the phone is locked. There's one for the process,
 * because a call outlives the activity. Only the main thread uses it.
 *
 * **It tells Android and the pages in the same moment,** and never waits for a page to be drawn: in the back nothing is drawn, and a call that ended
 * there must not leave the app before the lock.
 *
 * @param command tells the core what the person does.
 * @param hangUp ends a call on this phone without waiting for the core, and tells the core.
 * @param startCamera asks for the permission first.
 * @param onLock called whenever [isLocked] has changed.
 */
@Stable
internal class CallPlace(
    private val command: (CallNumber, OnCall, (End) -> Unit) -> Unit, private val hangUp: (CallNumber) -> Unit, private val startCamera: (CallNumber) -> Unit,
    private val onLock: () -> Unit,
) {
    /** The page of the call as the core has made it last. */
    var page by mutableStateOf<CallPage?>(null)
        private set
    private var isOpen by mutableStateOf(false)

    /** The phone leaves its account or a computer. That goes before everything, and it ends the call. */
    private var isLeaving by mutableStateOf(false)

    /** The page of the call lies over all others. */
    val isShown get() = isOpen && page != null && !isLeaving

    /** The person has pressed "End call" for this one. */
    private var hungUp by mutableStateOf<CallNumber?>(null)

    /** A call that didn't begin, for whom it was, and what became of it. The page says it and then [hasRead]. */
    var refused by mutableStateOf<Pair<FonsoId, End>?>(null)
        private set

    /** The tap on the phone beside a name, and "Try again". Each has a number that nobody can guess and that never comes again. */
    fun begins(fonso: FonsoId) {
        refused = null
        opens()
        command(CallNumber(random.nextLong(), random.nextLong()), OnCall.Begin(fonso)) { end ->
            if (end != End.Done) {
                refused = fonso to end
                // "Try again" was tapped on the page of the last one, and that is still there.
                if (page == null) closes()
            }
        }
    }

    fun hasRead() {
        refused = null
    }

    fun does(call: CallNumber, what: OnCall) = when {
        what is OnCall.Begin -> begins(what.fonso)
        what == OnCall.HangUp -> {
            hungUp = call
            hangUp(call)
        }
        what is OnCall.Camera && what.on -> startCamera(call)
        else -> command(call, what) {}
    }

    /** With no call it opens as soon as there is one. */
    fun opens() {
        isOpen = true
        tellsAndroid()
    }

    /** An alert can open a page under the call; setting up the desk's home shouldn't take its place. */
    fun navigationChanged(where: Where) {
        if (!where.isAll || where.above.isNotEmpty() || where.sheet != null) closes()
    }

    fun closes() {
        isOpen = false
        tellsAndroid()
    }

    /** What the core says now. */
    fun stands(now: CallPage?, isLeaving: Boolean) {
        if (now == null && page != null) isOpen = false
        page = now
        this.isLeaving = isLeaving
        tellsAndroid()
    }

    /** The core hasn't said yet that this call is over, but on this phone it is. */
    fun hasHungUp(page: CallPage) = hungUp == page.call && page.state !is State.Over

    // ---- The locked phone ----

    /** The phone is locked, and the app stands before its lock with the page of the call. Nothing else of the app may be made. */
    var isLocked by mutableStateOf(false)
        private set

    /** Android may show the app before its lock. */
    private var standsBeforeLock = false
    private var android: ((Boolean) -> Unit)? = null

    /**
     * There's an activity, and this tells Android whether it may stand before the lock. It's called at once: a new one may not, until it's said.
     */
    fun follows(tells: (Boolean) -> Unit) {
        android = tells
        tells(standsBeforeLock)
    }

    /** Only a call that runs may. What a page offers after one that couldn't begin or that wants something is for the owner of the phone. */
    private fun tellsAndroid() {
        val may = isShown && page?.let { it.state !is State.Over || it.closesByItself } == true
        if (may == standsBeforeLock) return
        standsBeforeLock = may
        android?.invoke(may)
    }

    /**
     * The activity has left the screen. When it comes back, the phone may be locked, and the first picture that is drawn then must already be the
     * one for strangers. So the phone counts as locked until Android has said that it isn't.
     */
    fun isLeft() {
        if (standsBeforeLock) locks(true)
    }

    /**
     * Android says whether the phone is locked. When the app didn't stand before the lock, nobody can see it then, so nothing has to be hidden. Once
     * something is hidden, it stays so until the phone is unlocked, also when the call has ended meanwhile.
     */
    fun looks(isPhoneLocked: Boolean) = locks(isPhoneLocked && (standsBeforeLock || isLocked))

    private fun locks(now: Boolean) {
        if (now == isLocked) return
        isLocked = now
        onLock()
    }

    private companion object {
        val random by lazy(LazyThreadSafetyMode.NONE) { SecureRandom() }
    }
}

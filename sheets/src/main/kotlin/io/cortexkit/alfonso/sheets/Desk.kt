package io.cortexkit.alfonso.sheets

import java.util.Collections
import java.util.IdentityHashMap

/**
 * Before our screen counts as back, it has to be in front for so long. Android turns a screen on and off for a moment when the phone is
 * turned, and one page of Google's can follow another. It's also the pause before a page opens again.
 */
internal const val SETTLES = 1_000L

/** So long our screen stands in front while a page doesn't come. On a slow network Google's can need ten seconds. */
internal const val GIVES_UP = 30_000L

/** So long a page that nobody needs any more, and that hasn't appeared yet, may still appear. */
internal const val MAY_STILL_COME = 5_000L

/**
 * Decides which of Android's pages opens when, and what its end means.
 *
 * - One page at a time. The next one opens only when the last one is certainly gone.
 * - A page opens only while a screen of ours is in front.
 * - Every errand gets at most one answer, and none after the core has taken it back, except where [Errand.takenBack] says otherwise.
 * - Nothing waits for ever for a word of Android's. Every wait counts only the time in which our screen is in front, because until then
 *   a person may be busy with the page.
 *
 * Everything here happens on the main thread.
 *
 * @param record gets one line for each end.
 */
internal class Desk<S : Any>(private val later: Later, private val record: (String) -> Unit) {
    /** Our screens that are in front. It's one, but on a large display Android allows several. */
    private val inFront = ArrayList<S>()
    private val front: S? get() = inFront.lastOrNull()

    private var errands: List<Errand<S>> = emptyList()

    /** Those that never open again: they were answered, their word can come at any time, or they lie in a browser that says nothing. */
    private val done: MutableSet<Errand<S>> = Collections.newSetFromMap(IdentityHashMap())
    private val tries = IdentityHashMap<Errand<S>, Tries>()

    /** What lies over the app now, is about to, or can't be known to be gone. */
    private var page: Page? = null

    /** A pause before the next page. */
    private var pause: Pause? = null

    /** How often a page has opened again on this screen, for each reason. */
    private inner class Tries(var screen: S?) {
        val again = HashMap<String, Int>()
    }

    private inner class Pause(val endsWithReturn: Boolean) : Runnable {
        override fun run() {
            if (pause !== this) return
            pause = null
            next()
        }
    }

    /** The core wants these now, and nothing else. */
    fun wanted(now: List<Errand<S>>) {
        val neverOpened = errands.filter { errand -> errand !in done && errand !== page?.errand && now.none { it === errand } }
        errands = now.sortedBy { it.number }
        done.retainAll { errand -> now.any { it === errand } }
        tries.keys.retainAll { errand -> now.any { it === errand } }
        page?.let { page -> if (page.isWanted && now.none { it === page.errand }) page.takeBack() }
        for (errand in neverOpened) wasTakenBack(errand)
        next()
    }

    /** The core doesn't want it any more, and its page has never opened. */
    fun wasTakenBack(errand: Errand<S>) {
        (errand.takenBack() as? End.Decided)?.let { decide(errand, it) }
    }

    fun resumed(screen: S) {
        inFront -= screen
        inFront += screen
        pause?.let { if (it.endsWithReturn) it.run() }
        page?.waits()
        next()
    }

    fun paused(screen: S) {
        inFront -= screen
        page?.wasLeft()
    }

    fun destroyed(screen: S) {
        inFront -= screen
        // Nothing may hold a screen that is gone. And the next one begins to count anew: it isn't there because of a failure.
        for (each in tries.values) if (each.screen === screen) each.screen = null
        page?.isGone(screen)
        next()
    }

    /** The browser has given its address to the app. So the person hasn't just closed it, whatever becomes of the address. */
    fun addressCame() {
        page?.addressCame()
        next()
    }

    private fun next() {
        if (page != null || pause != null) return
        val screen = front ?: return
        val errand = errands.firstOrNull { it !in done } ?: return
        tries.getOrPut(errand) { Tries(screen) }.let {
            if (it.screen !== screen) {
                it.screen = screen
                it.again.clear()
            }
        }
        val opened = Page(errand, screen)
        page = opened
        opened.waits()
        try {
            errand.open(screen, opened)
        } catch (e: RuntimeException) {
            opened.ended(errand.gaveUp(nameOf(e)))
        }
    }

    private fun decide(errand: Errand<S>, end: End.Decided) {
        done += errand
        note(errand, end.name, end.said)
        end.tell()
    }

    private fun again(errand: Errand<S>, end: End.Undecided) {
        val again = tries.getOrPut(errand) { Tries(null) }.again
        val before = again[end.name] ?: 0
        if (before >= end.most) return decide(errand, end.otherwise)
        again[end.name] = before + 1
        note(errand, "${end.name}, once more", end.said)
        pause = Pause(end.waitsForReturn).also { later.after(SETTLES, it) }
    }

    private fun note(errand: Errand<S>, what: String, said: Int?) = record("${errand.kind}: $what${if (said == null) "" else " ($said)"}")

    private inner class Page(val errand: Errand<S>, private var screen: S?) : Opening {
        private var how: Shown? = null
        private var close: () -> Unit = {}

        /** Our screen has gone out of front since the page opened. So the page has appeared, or something else has. */
        private var wasCovered = false
        private var isOver = false

        /** It's over for the desk, but its word still counts. */
        private var isOwed = false
        var isWanted = true
            private set

        override fun mayShow() = !isOver && isWanted && front != null && front === screen

        override fun isWaitedFor() = !isOver && isWanted

        override fun shown(how: Shown, close: () -> Unit) {
            // It can have ended already.
            if (isOver) return close()
            this.how = how
            this.close = close
            waits()
        }

        override fun ended(end: End) {
            if (isOver) return saysAfterwards(end)
            val wasWanted = isWanted
            isLeft()
            when {
                end is End.NotShown -> {}
                end is End.Late -> waitsForItsWord()
                !wasWanted && errand.takenBack() != null -> end.decided()?.let { decide(errand, it) }
                !wasWanted -> {
                    note(errand, "closed, and nobody needs it any more", (end as? End.Decided)?.said)
                    (end as? End.Decided)?.unheard()
                }
                end is End.Decided -> decide(errand, end)
                end is End.Undecided -> again(errand, end)
            }
            next()
        }

        private fun End.decided(): End.Decided? = when (this) {
            is End.Decided -> this
            // Nothing opens again for it, so that's the end.
            is End.Undecided -> otherwise
            End.Late, End.NotShown -> null
        }

        private fun saysAfterwards(end: End) {
            val decided = end.decided() ?: return
            if (!isOwed) return decided.unheard()
            isOwed = false
            decide(errand, decided)
        }

        private fun waitsForItsWord() {
            isOwed = true
            done += errand
            note(errand, "no word yet, and it still counts", null)
        }

        /** The core has taken it back, and nothing of it is there any more. */
        private fun isGoneForGood() {
            isLeft()
            when (val end = errand.takenBack()) {
                null -> note(errand, "gone, and nobody needs it any more", null)
                End.Late -> waitsForItsWord()
                else -> end.decided()?.let { decide(errand, it) }
            }
        }

        /** From now on, whatever Android says of it goes nowhere, unless it's late. And the next page can open. */
        private fun isLeft() {
            isOver = true
            later.cancel(patience)
            if (page === this) page = null
        }

        fun takeBack() {
            isWanted = false
            // Nothing has opened yet, and `mayShow` keeps it that way.
            if (how == null) {
                isLeft()
                return wasTakenBack(errand)
            }
            close()
            waits()
        }

        fun addressCame() {
            if (how != Shown.Tab && how != Shown.Elsewhere) return
            done += errand
            isWanted = false
            waits()
        }

        fun wasLeft() {
            later.cancel(patience)
            if (how != null) wasCovered = true
            waits()
        }

        fun isGone(gone: S) {
            if (gone !== screen) return
            screen = null
            when (how) {
                null -> isLeft()
                Shown.WithScreen -> {
                    close()
                    if (!isOver) note(errand, "closed with its screen", null)
                    isLeft()
                }
                // These go on without it.
                Shown.LivesOn, Shown.Tab, Shown.Elsewhere -> {}
            }
        }

        /** Counts from the beginning again. While our screen isn't in front, nothing is counted. */
        fun waits() {
            later.cancel(patience)
            if (isOver || front == null) return
            later.after(patienceNow() ?: return, patience)
        }

        private fun patienceNow(): Long? = when (how) {
            // Its preparation needs a moment of the key store, or a look for the browser.
            null -> GIVES_UP
            // A person may take as long as they like for their finger, and Android ends that by itself.
            Shown.WithScreen -> if (wasCovered || !isWanted) SETTLES else null
            Shown.LivesOn -> if (isWanted) GIVES_UP else if (wasCovered) SETTLES else MAY_STILL_COME
            Shown.Tab, Shown.Elsewhere -> if (wasCovered) SETTLES else if (isWanted) GIVES_UP else MAY_STILL_COME
        }

        private val patience = Runnable {
            if (isOver || front == null) return@Runnable
            when {
                !isWanted -> {
                    isGoneForGood()
                    next()
                }
                how == Shown.WithScreen -> {
                    close()
                    ended(errand.lost())
                }
                how == Shown.Tab && wasCovered -> ended(errand.left())
                how == Shown.Elsewhere -> {
                    done += errand
                    note(errand, "the person is back, and that decides nothing", null)
                    isLeft()
                    next()
                }
                else -> {
                    close()
                    ended(errand.silent())
                }
            }
        }
    }
}

/** An exception in the record: the name of its class and nothing of its words, which can hold anything. */
internal fun nameOf(e: Exception): String = e.javaClass.name

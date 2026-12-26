package io.cortexkit.alfonso.sheets

import java.util.Collections
import java.util.IdentityHashMap
import java.util.WeakHashMap

/**
 * Follows the core's list of sheets for the desk. [T] is such a sheet, which is only compared by itself: the sheets of two cores can have the
 * same number.
 *
 * Everything here happens on the main thread.
 */
internal class Follower<T : Any, S : Any>(private val desk: Desk<S>, private val make: (T) -> Errand<S>) {
    /** The same errand for the same sheet each time. */
    private var errands = IdentityHashMap<T, Errand<S>>()

    /** Those that the desk has had once. */
    private val known: MutableSet<T> = Collections.newSetFromMap(WeakHashMap())

    fun sheetsAre(sheets: List<T>) {
        val now = sheets.map { it to (errands[it] ?: make(it)) }
        errands = now.toMap(IdentityHashMap())
        known += sheets
        desk.wanted(now.map { (_, errand) -> errand })
    }

    /**
     * The core has asked with this one, for which it always wants an answer. The list only shows how it is now, so a sheet that was taken back
     * at once may never have been there for us. Then its answer is given here.
     *
     * @param now the list at this moment.
     */
    fun wasAsked(sheet: T, now: List<T>) {
        if (sheet in now) return sheetsAre(now)
        if (sheet !in known) desk.wasTakenBack(make(sheet))
    }
}

package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.bytes.BadBytes

// What the pages have in common. Everything is immutable, and is made away from the main thread. The pages themselves are
// generated, see `scripts/mirror.sh`.

/** A row that is known by a key. No two rows of a list have the same one. */
interface Keyed {
    val key: Any
}

/** One step from the rows of a list to the next ones. They are done one after the other. */
sealed interface Change<out R> {
    data class Remove(val key: Any) : Change<Nothing>

    /** Put the row in behind the one with the key [after], or at the beginning. A row that has moved was removed before. */
    data class Put<R>(val after: Any?, val row: R) : Change<R>

    /** The row with the same key has new content and stays where it is. */
    data class Replace<R>(val row: R) : Change<R>
}

/** A list of rows as it comes from the core. The screens get it as [Rows]. */
sealed interface ListChange<out R> {
    /** All rows. They take the place of whatever there was. */
    data class Fresh<R>(val rows: List<R>) : ListChange<R>
    data class Changes<R>(val steps: List<Change<R>>) : ListChange<R>
}

/**
 * All rows of a list in their order, and the way there.
 *
 * Two of them are never compared by their rows, because that would take as long as drawing them.
 *
 * @property steps what leads from the page with the revision [Page.from] to this one, to be done one after the other. Empty when
 *   nothing in this list is new, or when the page has begun anew.
 */
class Rows<out R> internal constructor(private val all: List<R>, val steps: List<Change<R>>) : List<R> by all

/**
 * A page as a screen has to show it. A new object for each change, and nothing in it ever changes.
 *
 * @property core the core that has made it. Its [revision] means nothing for another one.
 * @property revision rises with each batch of the page in one core.
 * @property view which page it is. For the page of a Fonso it says which one.
 * @property from the revision that the steps of all its [Rows] begin with. Null when the page has begun anew, and for a page without
 *   rows.
 */
abstract class Page internal constructor(made: Made) {
    val core: Int = made.core
    val revision: Long = made.batch.revision
    val view: View = made.batch.view
    val from: Long? = made.from

    /**
     * Whether the steps lead from this page to here. A screen that was slow has missed some pages. It then has to compare the
     * lists itself.
     */
    fun leadsOnFrom(shown: Page?) = shown != null && from != null && shown.core == core && shown.revision == from
}

/** How a page was made. The generated pages give it on. */
internal class Made(val core: Int, val batch: Batch, last: Page?, vararg lists: ListChange<*>) {
    /** All lists of a page begin anew together. */
    val from = last?.revision?.takeIf { lists.isNotEmpty() && lists.none { it is ListChange.Fresh } }
}

/** The rows after this change. Those that were given stay as they are, because a screen still shows them. */
internal fun <R> rowsAfter(before: Rows<R>?, change: ListChange<R>): Rows<R> = when (change) {
    is ListChange.Fresh -> Rows(change.rows, emptyList())
    is ListChange.Changes -> Rows(rowsAfter(before ?: throw BadBytes("steps from a page that isn't there"), change.steps), change.steps)
}

private fun <R> rowsAfter(rows: List<R>, steps: List<Change<R>>): List<R> {
    if (steps.isEmpty()) return rows
    val now = ArrayList(rows)
    // The steps go from the beginning to the end, so the next row is nearly always just behind the last one.
    var near = 0

    fun placeOf(key: Any): Int {
        for (at in near until now.size) if ((now[at] as Keyed).key == key) return at.also { near = it }
        for (at in 0 until minOf(near, now.size)) if ((now[at] as Keyed).key == key) return at.also { near = it }
        throw BadBytes("a step names a row that isn't there")
    }
    for (step in steps) {
        when (step) {
            is Change.Remove -> now.removeAt(placeOf(step.key))
            is Change.Put -> now.add(if (step.after == null) 0 else placeOf(step.after) + 1, step.row)
            is Change.Replace -> now[placeOf((step.row as Keyed).key)] = step.row
        }
    }
    return now
}

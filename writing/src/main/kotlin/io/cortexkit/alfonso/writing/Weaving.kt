package io.cortexkit.alfonso.writing

// Two hands can write into one field: the person, and the core, which puts in what was spoken and what was taken back. Everything here
// makes one text of what both have done. The rule above all others: no letter that either of them has written is ever missing.

/** A text with the place of the cursor. */
internal data class Woven(val text: String, val cursor: Int)

/** One change: what stood from [from] up to [to] is [new] now. */
private class Change(val from: Int, val to: Int, val new: String) {
    val grows get() = new.length - (to - from)
}

/** The smallest piece in which both differ. It never begins or ends in the middle of a sign that takes two units. */
private fun change(before: String, now: String): Change {
    val most = minOf(before.length, now.length)
    var same = 0
    while (same < most && before[same] == now[same]) same++
    if (same > 0 && before[same - 1].isHighSurrogate()) same--
    var end = 0
    while (end < most - same && before[before.length - 1 - end] == now[now.length - 1 - end]) end++
    if (end > 0 && before[before.length - end].isLowSurrogate()) end--
    return Change(same, before.length - end, now.substring(same, now.length - end))
}

/**
 * One text of what the person and the core have made of the same words.
 *
 * Where they have changed different places, both changes stand in it. Where they were at the same place and nobody can say what belongs where,
 * the core's text stays as it is, and what the person has typed stands behind it.
 *
 * @param base the words that both began with.
 * @param mine what the person has made of them, with their cursor.
 * @param theirs what the core has made of them.
 * @param their where the core wants the cursor. It counts only as long as the person hasn't typed anything.
 */
internal fun woven(base: String, mine: Woven, theirs: String, their: Int?): Woven {
    if (mine.text == base) return Woven(theirs, (their ?: theirs.length).coerceIn(0, theirs.length))
    if (theirs == base || theirs == mine.text) return mine
    val own = change(base, mine.text)
    val other = change(base, theirs)
    // Both can put something in at the very same place. Then neither is first.
    val isSamePlace = own.from == other.from && own.to == other.to
    val isOwnFirst = !isSamePlace && own.to <= other.from
    val isOtherFirst = !isSamePlace && !isOwnFirst && other.to <= own.from
    if (!isOwnFirst && !isOtherFirst) {
        if (own.new.isBlank()) return Woven(theirs, theirs.length)
        return joined(theirs, Woven(own.new, own.new.length))
    }
    val (first, last) = if (isOwnFirst) own to other else other to own
    val text = base.substring(0, first.from) + first.new + base.substring(first.to, last.from) + last.new + base.substring(last.to)
    // The cursor stays at the letter at which it was.
    val cursor = when {
        isOtherFirst -> if (mine.cursor < other.from) mine.cursor else maxOf(mine.cursor, other.to) + other.grows
        // Behind the person's own change. The core's change may lie before the cursor.
        else -> {
            val before = mine.cursor - own.grows
            if (mine.cursor <= own.from + own.new.length || before <= other.from) mine.cursor else maxOf(before, other.to) + own.grows + other.grows
        }
    }
    return Woven(text, cursor.coerceIn(0, text.length))
}

/** Two texts below each other with an empty line between. The cursor stays where it was in the second one. */
internal fun joined(earlier: String, later: Woven): Woven {
    if (earlier.isBlank()) return later
    if (later.text.isBlank()) return Woven(earlier, earlier.length)
    val above = earlier.trimEnd('\n') + "\n\n"
    return Woven(above + later.text, above.length + later.cursor)
}

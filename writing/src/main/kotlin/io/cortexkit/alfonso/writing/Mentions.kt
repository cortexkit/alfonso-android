package io.cortexkit.alfonso.writing

import androidx.compose.runtime.Immutable
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.HomeRow
import io.cortexkit.alfonso.bridge.NameInRoom
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.NameIn
import io.cortexkit.alfonso.ui.NamesIn
import io.cortexkit.alfonso.ui.things.shown

/**
 * Whom somebody can name with "@": a Fonso, somebody in a room, or all who are in it.
 *
 * @property computer where a Fonso is. In a room nobody needs it.
 */
@Immutable
data class Mentioned(val name: String, val face: FaceOf?, val computer: ComputerName?, val isEverybody: Boolean = false)

/** The name that is being typed: from the "@" up to the cursor. */
internal data class Typing(val from: Int, val to: Int, val letters: String)

/**
 * The name that is being typed at this cursor, or null. The "@" mustn't stand right behind a letter, a digit or "_": there it's a part of a
 * word or of an address such as "me@host". It's the rule of the other apps and of the service that reads the names.
 */
internal fun typingAt(text: CharSequence, cursor: Int): Typing? {
    var from = cursor
    while (from > 0 && text[from - 1].goesOnInName) from--
    val at = from - 1
    if (at < 0 || text[at] != '@' || at > 0 && text[at - 1].isInWord) return null
    return Typing(at, cursor, text.substring(from, cursor))
}

/** Those whose names begin with these letters, in the order of the alphabet, and never so many that they hide the chat. Everybody comes behind them. */
internal fun fitting(all: List<Mentioned>, letters: String): List<Mentioned> {
    val (everybody, some) = all.filter { it.name.startsWith(letters, ignoreCase = true) }.partition { it.isEverybody }
    return some.sortedWith(compareBy(String.CASE_INSENSITIVE_ORDER) { it.name }).distinctBy { it.name.lowercase() }.take(MOST) + everybody
}

private const val MOST = 4

@JvmName("fonsosMentioned")
internal fun List<HomeRow>.mentioned(): List<Mentioned> = mapNotNull { row -> row.name?.takeIf { it.isNotBlank() }?.let { Mentioned(it, row.face.shown(), row.computer) } }

/** Those whom a post in a room can address, by the core. */
internal fun List<NameInRoom>.mentioned(offersAll: Boolean): List<Mentioned> =
    map { Mentioned(it.name, it.face.shown(), null) } + if (offersAll) listOf(Mentioned(EVERYBODY, null, null, isEverybody = true)) else emptyList()

/** The rooms' own word, in every language. */
private const val EVERYBODY = "all"

/** The names in a text that are somebody's. A name counts wherever it stands as a whole word behind an "@", also after a restart of the app. */
internal class NamesOf(private val all: () -> List<Mentioned>) : NamesIn {
    override fun of(text: CharSequence): List<NameIn> {
        var at = text.indexOf('@')
        if (at < 0) return emptyList()
        val names = all()
        val found = ArrayList<NameIn>()
        while (at >= 0) {
            var next = at + 1
            if (at == 0 || !text[at - 1].isInWord) {
                val fits = names.filter { text.startsWith(it.name, at + 1) && (at + 1 + it.name.length == text.length || !text[at + 1 + it.name.length].goesOnInName) }
                fits.maxByOrNull { it.name.length }?.let {
                    next = at + 1 + it.name.length
                    found += NameIn(at, next, it.face)
                }
            }
            at = text.indexOf('@', next)
        }
        return found
    }
}

private val Char.isInWord get() = isLetterOrDigit() || this == '_'
private val Char.goesOnInName get() = isInWord || this == '-' || category == CharCategory.NON_SPACING_MARK

package io.cortexkit.alfonso.exchange

import androidx.compose.runtime.Immutable

/**
 * The words of what another app shares, as the sheet draws them: a link with its title, and the texts.
 *
 * **The core makes the message, and not this class.** But the button "Send" has to be grey in the very moment in which a letter of the
 * note is one too many, and the core is too far away for that. So the rule of `rust/phone-core/src/sharing.rs` stands here once more,
 * and both have to pass the same cases (`shared-words.txt`).
 *
 * @property title as the other app gives it.
 * @property all the texts as the other app gives them.
 */
@Immutable
class SharedWords(val title: String?, val all: List<String>) {
    /** @property title null when there's none that says more than the address. */
    data class Link(val address: String, val title: String?) {
        /**
         * The computer that it leads to, as a browser finds it: what stands in front of an `@` is no part of it, and could be the name of
         * another one.
         */
        val host get() = address.substringAfter("://").takeWhile { it !in "/?#\\" }.substringAfterLast('@')
    }

    /** The first text that is a web address and nothing else. */
    val link: Link?

    /** What stands below it. Nothing is there twice, neither the address nor its title. */
    val texts: List<String>

    init {
        val filled = all.map { it.trimmed() }.filterTo(ArrayList()) { it.isNotEmpty() }
        val address = filled.find(::isWebAddress)
        address?.let(filled::remove)
        val name = title?.trimmed()?.takeIf { it.isNotEmpty() && address != null }
        link = address?.let { Link(it, name.takeIf { name != address }) }
        val seen = listOfNotNull(address, name).toHashSet()
        texts = filled.filter(seen::add)
    }

    val isEmpty get() = link == null && texts.isEmpty()

    /** Everything but the note. */
    private val rest by lazy {
        val line = link?.let { link -> link.title?.let { "[${escaped(it)}](${link.address})" } ?: link.address }
        (listOfNotNull(line) + texts).joinToString("\n\n")
    }
    private val lengthOfRest by lazy { rest.characters }

    /** The words as the Fonso gets them. */
    fun message(note: String) = listOf(note.trimmed(), rest).filter { it.isNotEmpty() }.joinToString("\n\n")

    /** Whether this and the note aren't too long for one message. For each letter of the note: it doesn't look at the texts again. */
    fun fits(note: String): Boolean {
        val length = note.trimmed().characters
        return length + lengthOfRest + (if (length > 0 && lengthOfRest > 0) 2 else 0) <= LONGEST
    }

    /** Without the words, because a text like this one can end up in a log. */
    override fun toString() = "SharedWords(..)"

    private companion object {
        const val LONGEST = 100_000
    }
}

private val String.characters get() = codePointCount(0, length)

private fun isWebAddress(text: String): Boolean {
    val scheme = text.substringBefore("://", "")
    if (!scheme.equals("http", ignoreCase = true) && !scheme.equals("https", ignoreCase = true)) return false
    val rest = text.substringAfter("://")
    return rest.isNotEmpty() && rest[0] !in "/?#" && text.none { it.isSpace || Character.isISOControl(it) }
}

/** Brackets and backslashes in a title would end or break the link's name. */
private fun escaped(title: String) = title.replace(Regex("""[\[\]\\]""")) { "\\" + it.value }

private fun String.trimmed() = trim { it.isSpace }

/** What Unicode calls white space, as Rust has it. Kotlin's own word for it means a few signs more, and one less. */
private val Char.isSpace
    get() = code in 9..13 || code == 0x20 || code == 0x85 || code == 0xa0 || code == 0x1680 || code in 0x2000..0x200a ||
        code == 0x2028 || code == 0x2029 || code == 0x202f || code == 0x205f || code == 0x3000

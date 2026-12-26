package io.cortexkit.alfonso.files

private const val LONGEST_NAME = 120

/** What stands after the last dot counts as an ending only up to this length, with the dot. */
private const val LONGEST_ENDING = 16

/**
 * The name under which a file is shown and sent. It comes from another app, which can write anything into it.
 *
 * @param given what the other app calls it, if anything.
 * @param ending what files of this type usually end with, without the dot.
 */
internal fun shownName(given: String?, type: String, ending: String?): String {
    if (isName(given)) return plain(given!!)
    val word = if (type.startsWith("image/")) "Photo" else "File"
    return if (ending == null) word else "$word.$ending"
}

/** Whether anything is left of the name that the other app gives. Nothing but dots would be a folder. */
internal fun isName(given: String?): Boolean = given != null && plain(given).any { it != '.' }

/** For a photo that has become a file of another type. */
internal fun withEnding(name: String, ending: String): String {
    val end = endingOf(name)
    return shorten(name.dropLast(end.length), ".$ending")
}

/** The ending with its dot, or nothing. */
internal fun endingOf(name: String): String {
    val dot = name.lastIndexOf('.')
    if (dot <= 0) return ""
    val ending = name.substring(dot)
    return if (ending.length in 2..LONGEST_ENDING && ending.none(Char::isWhitespace)) ending else ""
}

/**
 * Without the folders before it, without control characters, and without the nine marks that turn the direction of
 * writing: with them, "gpj.exe" could look like "exe.jpg".
 */
private fun plain(given: String): String {
    val characters = given.codePoints().toArray().filter {
        !Character.isISOControl(it) && it !in 0x202a..0x202e && it !in 0x2066..0x2069 &&
            // Half of a character, which can't be sent as text.
            it !in 0xd800..0xdfff
    }
    val name = characters.joinToString("") { String(Character.toChars(it)) }
        .substringAfterLast('/').substringAfterLast('\\').trim()
    val ending = endingOf(name)
    return shorten(name.dropLast(ending.length), ending)
}

/** Counted in whole characters, so that none is cut in two. */
private fun shorten(name: String, ending: String): String {
    val room = LONGEST_NAME - ending.codePointCount(0, ending.length)
    if (name.codePointCount(0, name.length) <= room) return name + ending
    return name.substring(0, name.offsetByCodePoints(0, room)).trimEnd() + ending
}

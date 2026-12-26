package io.cortexkit.alfonso.exchange

/** Every file system of a phone, a memory card or a computer takes a name of so many bytes. */
private const val MOST_BYTES = 200
private const val LONGEST_ENDING = 12

/** The endings of what a phone installs. */
internal val PACKAGES = setOf("apk", "apks", "apkm", "xapk", "aab", "apex")

/** Names that Windows keeps for devices, also with a number and with any ending. */
private val DEVICES = Regex("(con|prn|aux|nul|com|lpt)[0-9]*", RegexOption.IGNORE_CASE)

/**
 * A name that any file system can bear, for a file that another app gets. It comes from anywhere: it can have folders in it, line
 * breaks, signs that turn the direction of writing, or 300 letters.
 *
 * The files of the core have such a name already (`for_another_app` in `rust/phone-documents`).
 */
internal fun safeName(given: String): String {
    val signs = StringBuilder()
    given.substringAfterLast('/').substringAfterLast('\\').codePoints().forEach { sign ->
        when (Character.getType(sign).toByte()) {
            Character.CONTROL, Character.FORMAT, Character.LINE_SEPARATOR, Character.PARAGRAPH_SEPARATOR, Character.SURROGATE -> {}
            else -> if (sign < 0x80 && sign.toChar() in "<>:\"|?*") signs.append('_') else signs.appendCodePoint(sign)
        }
    }
    val name = signs.trim { it.isWhitespace() || it == '.' }.toString()
    val ending = name.substringAfterLast('.', "").takeIf { it.length in 1..LONGEST_ENDING && it.all(Char::isLetterOrDigit) }
    val stem = (if (ending == null) name else name.dropLast(ending.length + 1)).trimEnd(' ', '.')
    val end = ending?.let { ".$it" }.orEmpty()
    val short = shorten(stem, MOST_BYTES - end.toByteArray().size).trimEnd(' ', '.').ifEmpty { "file" }
    val isDevice = DEVICES.matches(short.substringBefore('.').trimEnd())
    return (if (isDevice) "_" else "") + short + end
}

/** Whole signs only. */
private fun shorten(text: String, bytes: Int): String {
    var left = bytes
    var end = 0
    while (end < text.length) {
        val sign = text.codePointAt(end)
        left -= if (sign < 0x80) 1 else if (sign < 0x800) 2 else if (sign < 0x10000) 3 else 4
        if (left < 0) break
        end += Character.charCount(sign)
    }
    return text.substring(0, end)
}

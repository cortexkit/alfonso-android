package io.cortexkit.alfonso.page

import java.nio.ByteBuffer
import java.nio.CharBuffer
import java.nio.charset.CharacterCodingException

/**
 * Reads the path of a request as the name of one file of the page. The core reads the names in the page's list with
 * the same rule, so that both always mean the same file.
 *
 * What is doubtful is refused. Nothing is decoded twice, nothing is made simpler (`..`), and nothing is respelled: a
 * name reaches a file only when it's written exactly as in the list, character for character.
 */
internal object PagePath {
    /** The name of the file that [path] stands for, or null. [path] is what an address has between its host and `?` or `#`. */
    fun name(path: String): String? {
        if (!path.startsWith("/")) return null
        val parts = path.substring(1).split('/').map { decodeOnce(it) ?: return null }
        return if (parts.all(::isAllowed)) parts.joinToString("/") else null
    }

    /** The opposite: [name] as the path of an address. */
    fun path(name: String): String = name.split('/').joinToString("") { part ->
        "/" + part.toByteArray().joinToString("") { byte ->
            val sign = (byte.toInt() and 0xFF).toChar()
            if (sign in 'A'..'Z' || sign in 'a'..'z' || sign in '0'..'9' || sign in "-._~") "$sign" else "%%%02X".format(byte)
        }
    }

    private fun isAllowed(part: String): Boolean {
        // An empty part comes from "//" or from a slash at the end. A dot at the start hides a file or leads upwards.
        if (part.isEmpty() || part[0] == '.') return false
        // Behind a decoded slash there would be two parts. A backslash is one on Windows, where the page may come from.
        if (part.any { it == '/' || it == '\\' || it.isISOControl() }) return false
        // The letter of a drive on Windows begins a path of its own.
        return !(part.length > 1 && part[1] == ':' && (part[0] in 'A'..'Z' || part[0] in 'a'..'z'))
    }

    private fun decodeOnce(part: String): String? {
        // The encoder and the decoder are strict here. The usual functions put a question mark in the place of what they can't read.
        try {
            val written = Charsets.UTF_8.newEncoder().encode(CharBuffer.wrap(part))
            val bytes = ByteBuffer.allocate(written.remaining())
            while (written.hasRemaining()) {
                val byte = written.get()
                if (byte != '%'.code.toByte()) {
                    bytes.put(byte)
                    continue
                }
                if (written.remaining() < 2) return null
                val high = hex(written.get()) ?: return null
                val low = hex(written.get()) ?: return null
                bytes.put((high * 16 + low).toByte())
            }
            bytes.flip()
            return Charsets.UTF_8.newDecoder().decode(bytes).toString()
        } catch (_: CharacterCodingException) {
            return null
        }
    }

    // Not Char.digitToInt: it also takes digits of other scripts.
    private fun hex(byte: Byte): Int? = when (val sign = byte.toInt().toChar()) {
        in '0'..'9' -> sign - '0'
        in 'a'..'f' -> sign - 'a' + 10
        in 'A'..'F' -> sign - 'A' + 10
        else -> null
    }
}

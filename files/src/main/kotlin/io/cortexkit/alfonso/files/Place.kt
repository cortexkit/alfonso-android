package io.cortexkit.alfonso.files

import java.io.EOFException
import java.io.File
import java.io.IOException
import java.io.RandomAccessFile
import java.nio.ByteBuffer
import java.nio.ByteOrder

// Most pictures are made anew, and then nothing of what stood beside the picture is left. The few that go unchanged, because they
// move or because Android can't read them, may still say where they were taken. This file finds that out.

/** What stands beside a picture is a few kilobytes long. More than this isn't read, and counts as "can't tell". */
private const val LONGEST_NOTE = 16L * 1024 * 1024

/** A file of ordinary length has fewer parts than this. Without a limit, a file made on purpose could keep the phone busy for minutes. */
private const val MOST_PARTS = 200_000

/** The words of XMP, the notes in XML, for a place: as coordinates, or as the name of a city. */
private val PLACES = listOf("GPS", "Location", ":City", ":State", ":Country", "geo:")

/** The file isn't built as its kind has to be, so nobody can tell what else is in it. */
private class CannotTell : IOException()

/**
 * Whether a picture says where it was taken. It's asked for those that aren't made anew.
 *
 * **Also true when that can't be found out,** because its data is damaged or because nobody here knows this kind of picture: a wrong
 * "no" would give away where somebody lives. So it's always true for a JPEG, a PNG or a HEIC: Android reads those, and one that it
 * can't read is damaged.
 */
internal fun saysPlace(picture: File): Boolean = try {
    RandomAccessFile(picture, "r").use { file ->
        val first = ByteArray(minOf(12, file.length()).toInt())
        file.readFully(first)
        when {
            first.has(0, "GIF8") -> inGif(file)
            first.has(0, "RIFF") && first.has(8, "WEBP") -> inWebp(file)
            first.has(0, "II*") || first.has(0, "MM") && first.has(2, 0, '*'.code) -> inExif(file.bytes(0, file.length()))
            // These two kinds have no room for notes.
            first.has(0, "BM") || first.has(0, 0, 0, 1, 0) -> false
            // A drawing (SVG), which is a text.
            isText(first) -> inXmp(file.bytes(0, file.length()))
            else -> throw CannotTell()
        }
    }
} catch (_: IOException) {
    true
}

private fun isText(first: ByteArray) = String(first, Charsets.ISO_8859_1).trimStart { it.isWhitespace() || it in "\u00ef\u00bb\u00bf" }.startsWith("<")

private fun inWebp(file: RandomAccessFile): Boolean {
    // The end is missing, and with it perhaps the notes.
    if (file.number(4, 4, ByteOrder.LITTLE_ENDIAN) + 8 > file.length() + 1) throw CannotTell()
    var at = 12L
    repeat(MOST_PARTS) {
        // An odd length is followed by an empty byte, and some programs leave out the last one.
        if (at >= file.length()) return false
        val name = file.text(at, 4)
        val length = file.number(at + 4, 4, ByteOrder.LITTLE_ENDIAN)
        if (at + 8 + length > file.length()) throw CannotTell()
        if (name == "EXIF" && inExif(file.bytes(at + 8, length).withoutMark())) return true
        if (name == "XMP " && inXmp(file.bytes(at + 8, length))) return true
        at += 8 + length + length % 2
    }
    throw CannotTell()
}

private fun inGif(file: RandomAccessFile): Boolean {
    fun byte(at: Long) = file.number(at, 1, ByteOrder.LITTLE_ENDIAN).toInt()
    fun colors(flags: Int) = if (flags and 0x80 != 0) 3L shl ((flags and 7) + 1) else 0L
    var at = 13 + colors(byte(10))
    /** The length of the short pieces that begin here, with the empty one at their end. */
    fun pieces(from: Long): Long {
        var end = from
        repeat(MOST_PARTS) {
            val length = byte(end)
            end += 1 + length
            if (length == 0) return end - from
        }
        throw CannotTell()
    }
    repeat(MOST_PARTS) {
        // Some programs leave out the last byte, which only says that nothing follows.
        if (at == file.length()) return false
        when (byte(at)) {
            0x3b -> return false
            0x2c -> {
                at += 10 + colors(byte(at + 9))
                at += 1 + pieces(at + 1)
            }
            0x21 -> {
                val label = byte(at + 1)
                val length = pieces(at + 2)
                // 0xff is the note of a program, for example XMP, and 0xfe a remark. XMP isn't cut into pieces but stands there as it
                // is, so the words can be looked for in the bytes.
                if (label != 0xf9 && label != 0x01 && inXmp(file.bytes(at + 2, length))) return true
                at += 2 + length
            }
            else -> throw CannotTell()
        }
    }
    throw CannotTell()
}

/** In a JPEG, "Exif" and two empty bytes stand in front of these notes. Some programs write that into other files, too. */
private fun ByteArray.withoutMark() = if (has(0, "Exif")) copyOfRange(minOf(6, size), size) else this

/** EXIF, which is built like a TIFF: lists of numbered lines. One of them leads to the list for the place. */
private fun inExif(note: ByteArray): Boolean {
    val bytes = ByteBuffer.wrap(note)
    bytes.order(if (note.has(0, "II")) ByteOrder.LITTLE_ENDIAN else if (note.has(0, "MM")) ByteOrder.BIG_ENDIAN else throw CannotTell())
    try {
        var list = bytes.getInt(4)
        repeat(MOST_LISTS) {
            if (list == 0) return false
            for (line in linesOf(bytes, list)) {
                when (bytes.getShort(line).toInt() and 0xffff) {
                    // Every line of that list but its version tells something of the place or the moment.
                    PLACE -> if (linesOf(bytes, bytes.getInt(line + 8)).any { bytes.getShort(it).toInt() != 0 }) return true
                    XMP -> {
                        val (length, from) = bytes.getInt(line + 4) to bytes.getInt(line + 8)
                        if (length !in 0..note.size || from !in 0..note.size - length) throw CannotTell()
                        if (inXmp(note.copyOfRange(from, from + length))) return true
                    }
                    IPTC, PHOTOSHOP -> throw CannotTell()
                }
            }
            list = bytes.getInt(list + 2 + linesOf(bytes, list).count() * LINE)
        }
    } catch (_: IndexOutOfBoundsException) {
        throw CannotTell()
    }
    throw CannotTell()
}

private fun linesOf(bytes: ByteBuffer, list: Int): Sequence<Int> {
    val count = bytes.getShort(list).toInt() and 0xffff
    return (0 until count).asSequence().map { list + 2 + it * LINE }
}

private const val LINE = 12
private const val MOST_LISTS = 1_000
private const val PLACE = 0x8825
private const val XMP = 700
private const val IPTC = 33723
private const val PHOTOSHOP = 34377

/** The empty bytes are taken out, because the letters can have two bytes each. */
private fun inXmp(note: ByteArray): Boolean {
    val text = String(ByteArray(note.size).also { to -> note.filterTo(to) }, Charsets.ISO_8859_1)
    return PLACES.any { text.contains(it, ignoreCase = true) }
}

private fun ByteArray.filterTo(to: ByteArray) {
    var end = 0
    for (byte in this) if (byte != 0.toByte()) to[end++] = byte
}

private fun RandomAccessFile.bytes(at: Long, length: Long): ByteArray {
    if (length !in 0..LONGEST_NOTE) throw CannotTell()
    if (at + length > length()) throw EOFException()
    return ByteArray(length.toInt()).also { seek(at); readFully(it) }
}

private fun RandomAccessFile.text(at: Long, length: Int) = String(bytes(at, length.toLong()), Charsets.ISO_8859_1)

/** A number without a sign, of one, two or four bytes. */
private fun RandomAccessFile.number(at: Long, length: Int, order: ByteOrder): Long {
    val bytes = bytes(at, length.toLong())
    if (order == ByteOrder.LITTLE_ENDIAN) bytes.reverse()
    return bytes.fold(0L) { number, byte -> (number shl 8) or (byte.toLong() and 0xff) }
}

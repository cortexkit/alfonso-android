package io.cortexkit.alfonso.host

import java.math.BigInteger

// Reads the certificates of Android's keys for the tests. The app itself passes them on unread.

/** The bytes break the rules of DER or don't have the expected shape. */
internal class DerException(message: String) : Exception(message)

internal const val UNIVERSAL = 0
internal const val CONTEXT = 2

internal const val TAG_INTEGER = 2
internal const val TAG_OCTET_STRING = 4
internal const val TAG_SEQUENCE = 16
internal const val TAG_SET = 17

/**
 * One element of a DER structure, as a window onto the bytes it was read from.
 *
 * It is strict about where an element ends and how its tag, length and numbers
 * are written, so that a test never passes on a value somebody guessed.
 */
internal class DerElement private constructor(
    private val source: ByteArray,
    private val start: Int,
    private val contentStart: Int,
    private val end: Int,
    val tagClass: Int,
    val constructed: Boolean,
    val tagNumber: Int,
) {
    /** The whole element with its tag and length. */
    val raw: ByteArray get() = source.copyOfRange(start, end)
    val content: ByteArray get() = source.copyOfRange(contentStart, end)

    /** The direct children only. Nothing here recurses, so nested garbage can't exhaust the stack. */
    fun children(): List<DerElement> {
        if (!constructed) throw DerException("tag $tagNumber can't have children")
        val children = mutableListOf<DerElement>()
        var at = contentStart
        while (at < end) {
            // An element takes at least two bytes, so every turn moves forward.
            val child = readAt(source, at, end)
            children += child
            at = child.end
        }
        return children
    }

    fun expect(tag: Int, name: String): DerElement {
        val mustBeConstructed = tag == TAG_SEQUENCE || tag == TAG_SET
        if (tagClass != UNIVERSAL || tagNumber != tag || constructed != mustBeConstructed) {
            throw DerException("expected $name, found class $tagClass tag $tagNumber")
        }
        return this
    }

    fun sequence(): List<DerElement> = expect(TAG_SEQUENCE, "SEQUENCE").children()

    fun set(): List<DerElement> = expect(TAG_SET, "SET").children()

    fun octets(): ByteArray = expect(TAG_OCTET_STRING, "OCTET STRING").content

    fun integer(): BigInteger = expect(TAG_INTEGER, "INTEGER").number()

    private fun number(): BigInteger {
        val content = content
        if (content.isEmpty()) throw DerException("number without content")
        if (content.size > 1) {
            val sign = content[0].toInt()
            val padded = (sign == 0 && content[1] >= 0) || (sign == -1 && content[1] < 0)
            if (padded) throw DerException("number with needless leading bytes")
        }
        return BigInteger(content)
    }

    companion object {
        /** Reads exactly one element. Bytes that are left over are an error. */
        fun read(bytes: ByteArray): DerElement {
            val element = readAt(bytes, 0, bytes.size)
            if (element.end != bytes.size) {
                throw DerException("${bytes.size - element.end} bytes after the end")
            }
            return element
        }

        private fun readAt(source: ByteArray, start: Int, limit: Int): DerElement {
            var at = start
            fun next(): Int {
                if (at >= limit) throw DerException("cut off at byte $at")
                return source[at++].toInt() and 0xff
            }

            val identifier = next()
            var tagNumber = identifier and 0x1f
            if (tagNumber == 0x1f) {
                // Tag numbers from 31 on follow in groups of seven bits. Nearly
                // all tags of the attestation extension are written this way.
                tagNumber = 0
                do {
                    val group = next()
                    if (tagNumber == 0 && group == 0x80) throw DerException("padded tag number")
                    if (tagNumber > (Int.MAX_VALUE shr 7)) throw DerException("tag number too large")
                    tagNumber = (tagNumber shl 7) or (group and 0x7f)
                } while (group and 0x80 != 0)
                if (tagNumber < 0x1f) throw DerException("tag number in the wrong form")
            }

            var length = next()
            if (length >= 0x80) {
                val count = length and 0x7f
                if (count == 0) throw DerException("no fixed length")
                if (count > 4) throw DerException("length with $count bytes")
                var long = 0L
                repeat(count) { long = (long shl 8) or next().toLong() }
                if (long < 0x80 || long shr (8 * (count - 1)) == 0L) {
                    throw DerException("length in the wrong form")
                }
                if (long > limit - at) throw DerException("the length $long goes past the end")
                length = long.toInt()
            }
            if (length > limit - at) throw DerException("the length $length goes past the end")
            return DerElement(
                source = source,
                start = start,
                contentStart = at,
                end = at + length,
                tagClass = identifier shr 6,
                constructed = identifier and 0x20 != 0,
                tagNumber = tagNumber,
            )
        }
    }
}

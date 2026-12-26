package io.cortexkit.alfonso.files

import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import java.security.MessageDigest

/** The most of a file that is ever in the memory. */
internal const val PIECE = 64 * 1024

/** What one run through a file has found out. */
internal class Copied(val size: Long, val sha256: String, val first: ByteArray)

/** The file is larger than what may be sent. */
internal class TooLargeException : IOException()

/** The other app stopped giving the file. */
internal class VanishedException(cause: IOException) : IOException(cause)

/**
 * Copies in pieces, and finds out size, digest and the first bytes in the same run, because reading a file twice
 * takes a cheap phone twice as long.
 *
 * @param beforeEach is called before each piece and can end the copying by throwing.
 */
internal fun copy(from: InputStream, to: OutputStream, mostBytes: Long, beforeEach: () -> Unit): Copied {
    val digest = MessageDigest.getInstance("SHA-256")
    val piece = ByteArray(PIECE)
    val first = ByteArray(FIRST_BYTES)
    var size = 0L
    while (true) {
        beforeEach()
        // Told apart from a failure of our own storage, which can happen in the next line but one.
        val count = try { from.read(piece) } catch (e: IOException) { throw VanishedException(e) }
        if (count < 0) break
        if (size + count > mostBytes) throw TooLargeException()
        to.write(piece, 0, count)
        digest.update(piece, 0, count)
        if (size < FIRST_BYTES) piece.copyInto(first, size.toInt(), 0, minOf(count, FIRST_BYTES - size.toInt()))
        size += count
    }
    return Copied(size, digest.digest().toHex(), first.copyOf(minOf(size, FIRST_BYTES.toLong()).toInt()))
}

internal fun ByteArray.toHex() = joinToString("") { "%02x".format(it) }

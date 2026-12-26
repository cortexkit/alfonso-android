package io.cortexkit.alfonso.exchange

import java.io.FilterOutputStream
import java.io.IOException
import java.io.OutputStream

// A document that the person has chosen in Android's dialog can be an older one that they replace. So writing into it isn't enough: when
// it was longer, its old bytes would stand behind the new ones, and the file would be broken.

/** A document of another app. */
internal interface Document {
    /** With one of Android's words for how: "w", or "wt", which empties it first. */
    fun open(how: String): OpenDocument

    /** Reads it to its end and counts. */
    fun length(): Long

    fun delete()
    fun deleteEmpty()
}

internal interface OpenDocument {
    val out: OutputStream

    /** How long it is now. Null when it isn't a file, but a pipe to its app. */
    val length: Long?
    fun cut(length: Long)

    /** Returns when it's really on the storage. */
    fun flush()
}

/**
 * Makes this document hold the new bytes and nothing else. [Begun.finish] throws when it can't be sure of that. When the document can't even
 * be opened, this throws, and an empty one is gone.
 */
internal fun Document.writeAnew(): Begun {
    val (opened, isEmptied) = try {
        open("wt") to true
    } catch (_: Exception) {
        // Some apps know only "r" and "w", and each of them says so with an exception of its own.
        try {
            open("w") to false
        } catch (e: Exception) {
            try {
                deleteEmpty()
            } catch (_: Exception) {
                // Its place can't delete anything.
            }
            throw e
        }
    }
    return object : Begun {
        private var written = 0L
        private var hasWritten = false

        override val out = object : FilterOutputStream(opened.out) {
            override fun write(byte: Int) = write(byteArrayOf(byte.toByte()), 0, 1)

            /** The one of [FilterOutputStream] would hand on each byte by itself. */
            override fun write(bytes: ByteArray, from: Int, count: Int) {
                hasWritten = true
                opened.out.write(bytes, from, count)
                written += count
            }
        }

        override fun finish() {
            // Not only when it wasn't emptied: an app can take "wt" for "w".
            val before = opened.length
            if (before != null) {
                if (before > written) opened.cut(written)
                if (opened.length != written) throw IOException("other bytes are in it")
                opened.flush()
            }
            opened.out.close()
            if (before == null && !isEmptied && length() != written) throw IOException("older bytes are behind it")
        }

        /** As long as an older document is whole, it stays. */
        override fun delete() = if (isEmptied || hasWritten) this@writeAnew.delete() else deleteEmpty()
    }
}

/**
 * The documents that are being written now, by their addresses. Everybody who writes into one asks here first, so that never two write
 * into the same one, and nobody deletes what another one has just saved.
 *
 * A place on the network can hold a write up for minutes. The person hears then that it has failed, tries again and may choose the same
 * document. Until the first write has really ended, and its file is deleted, the second one is refused.
 */
internal class Writes {
    private val addresses = HashSet<Address>()

    /** Returns false when somebody writes there. Otherwise nobody else may, until [end]. On any thread. */
    @Synchronized
    fun begin(address: Address) = addresses.add(address)

    @Synchronized
    fun end(address: Address) {
        addresses -= address
    }

    companion object {
        /** For the whole app. */
        val ofApp = Writes()
    }
}

/** Does it unless somebody writes there. Then it returns false. */
internal inline fun Writes.alone(address: Address, does: () -> Unit): Boolean {
    if (!begin(address)) return false
    try {
        does()
    } finally {
        end(address)
    }
    return true
}

package io.cortexkit.alfonso.voice

import android.annotation.SuppressLint
import android.system.ErrnoException
import android.system.OsConstants
import java.io.Closeable
import java.io.File
import java.io.IOException
import java.io.RandomAccessFile
import java.nio.ByteBuffer
import java.nio.ByteOrder

/** The longest recording, in milliseconds: ten minutes. */
const val LONGEST = 10 * 60 * 1000L

internal const val SAMPLES_A_SECOND = 16_000
internal const val BYTES_A_SAMPLE = 2
private const val BYTES_A_SECOND = SAMPLES_A_SECOND * BYTES_A_SAMPLE

/** The bytes in front of the sound. The core reckons the length of a recording from the size of its file and relies on this number. */
internal const val HEADER = 44

private const val MOST_BYTES = LONGEST / 1000 * BYTES_A_SECOND

/** So much stays free on the phone's storage. Without any room, the app couldn't even write down that there is a recording. */
private const val SPARE = 16L * 1024 * 1024

/** Where recordings are written. A test has one that is slow or full. */
internal interface Storage {
    /** Makes a new, empty file. */
    fun create(file: File): Place
}

/** An open file. Whatever fails for want of room throws a [Hindrance] with [Why.StorageFull]. */
internal interface Place : Closeable {
    val hasRoom: Boolean
    fun write(at: Long, bytes: ByteArray, count: Int)
    fun cutTo(length: Long)

    /** Returns when all of it would be there after a loss of power, too. */
    fun sync()
}

/**
 * A recording's file. It is a complete WAV after each piece that is added, and also between the two writes of a piece: the header
 * then only names less sound than there is. Nothing waits in the memory, so when the app is ended in the middle, everything that was
 * added is in the file.
 */
internal class WavFile private constructor(private val place: Place) {
    private var bytes = 0L

    val isEmpty get() = bytes == 0L

    /** So many bytes of sound still go in. */
    val left get() = MOST_BYTES - bytes

    val hasRoom get() = place.hasRoom

    /** Adds the first [count] bytes of [sound], which are whole samples. */
    fun add(sound: ByteArray, count: Int) {
        place.write(HEADER + bytes, sound, count)
        bytes += count
        writeHeader()
    }

    /** Nothing here throws: at this point the sound is in the file, and the core reckons with its size and not with its header. */
    fun close(isNeeded: Boolean) {
        if (isNeeded) {
            try {
                // On a full storage, half a piece can have gone in.
                place.cutTo(HEADER + bytes)
                writeHeader()
                place.sync()
            } catch (_: Exception) {
            }
        }
        try {
            place.close()
        } catch (_: IOException) {
        }
    }

    private fun writeHeader() = place.write(0, headerFor(bytes.toInt()), HEADER)

    companion object {
        fun create(storage: Storage, file: File): WavFile {
            val place = storage.create(file)
            val wav = WavFile(place)
            try {
                if (!place.hasRoom) throw Hindrance(Why.StorageFull)
                wav.writeHeader()
            } catch (e: Throwable) {
                wav.close(isNeeded = false)
                file.delete()
                throw e
            }
            return wav
        }
    }
}

private fun headerFor(bytes: Int): ByteArray = ByteBuffer.allocate(HEADER).order(ByteOrder.LITTLE_ENDIAN)
    .put("RIFF".toByteArray()).putInt(HEADER - 8 + bytes).put("WAVE".toByteArray())
    .put("fmt ".toByteArray()).putInt(16)
    .putShort(1) // samples as they are, without any compression
    .putShort(1) // one channel
    .putInt(SAMPLES_A_SECOND).putInt(BYTES_A_SECOND)
    .putShort(BYTES_A_SAMPLE.toShort()).putShort((BYTES_A_SAMPLE * 8).toShort())
    .put("data".toByteArray()).putInt(bytes)
    .array()

/** The phone's own storage. */
internal object Disk : Storage {
    override fun create(file: File): Place = onDisk {
        file.parentFile?.mkdirs()
        // Whatever has this name already is something that somebody has said.
        if (!file.createNewFile()) throw Hindrance(Why.FileExists)
        try {
            OnDisk(file)
        } catch (e: IOException) {
            file.delete()
            throw e
        }
    }
}

private class OnDisk(private val file: File) : Place {
    private val open = RandomAccessFile(file, "rw")

    // Android would rather be asked what it could free. That takes long, and this is asked while somebody speaks.
    @get:SuppressLint("UsableSpace")
    override val hasRoom get() = file.usableSpace >= SPARE

    override fun write(at: Long, bytes: ByteArray, count: Int) = onDisk {
        open.seek(at)
        open.write(bytes, 0, count)
    }

    override fun cutTo(length: Long) = onDisk { open.setLength(length) }
    override fun sync() = open.fd.sync()
    override fun close() = open.close()
}

private inline fun <T> onDisk(work: () -> T): T = try {
    work()
} catch (e: IOException) {
    val errors = generateSequence<Throwable>(e) { it.cause }.filterIsInstance<ErrnoException>()
    throw if (errors.any { it.errno == OsConstants.ENOSPC || it.errno == OsConstants.EDQUOT }) Hindrance(Why.StorageFull) else e
}

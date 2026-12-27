package io.cortexkit.alfonso.exchange

import android.content.Context
import android.net.Uri
import java.io.File
import java.io.InputStream
import java.util.concurrent.Executor
import java.util.concurrent.atomic.AtomicReference
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow

/**
 * Files that the person saves and opens with Android's dialogs, and that must never lie in a folder of the app: the file of the recovery
 * key. [Saving] is the same for a file that is there already.
 *
 * To be asked on the main thread, and each `then` comes on it. The startup cleanup runs before writing any file. After that each file
 * has a thread of its own, so that a place on the network that doesn't answer doesn't hold up other documents.
 */
class FilesInMemory internal constructor(
    private val places: Places,
    private val writes: Writes,
    private val ownThread: Executor,
    private val main: Executor,
    private val notes: RecoveryNotes? = null,
) {
    constructor(context: Context) : this(context.applicationContext, AndroidPlaces(context.applicationContext))

    private constructor(context: Context, places: AndroidPlaces) : this(
        places, Writes.ofApp, { Thread(it, "exchange-memory").start() }, context.mainExecutor,
        RecoveryNotes({ File(context.noBackupFilesDir, "recovery-writes") }, places),
    )

    val leftBehind: StateFlow<List<LeftBehind>> = notes?.leftBehind ?: MutableStateFlow(emptyList())

    init {
        notes?.start(ownThread)
    }

    /** The recovery page calls this when the person leaves after seeing the files that could not be deleted. */
    fun areKnown() {
        notes?.forget(writes, ownThread, retry = false)
    }

    /** A file that is being written. */
    interface Writing {
        /**
         * Nobody waits any more. A file that is finished after this is deleted, as far as its place allows it.
         *
         * @return false when the file is there already. It stays, and `then` is about to say so.
         */
        fun giveUp(): Boolean
    }

    /**
     * Writes a whole file to the address that the dialog has given.
     *
     * @param bytes aren't copied. They have to stay as they are until [then], or until [Writing.giveUp] has returned true.
     * @param then true only when all of it is on the storage and nothing else is in the file. Otherwise what was begun is deleted.
     */
    fun save(address: Uri, bytes: ByteArray, then: (Boolean) -> Unit) = save(address.address(), bytes, then)

    internal fun save(address: Address, bytes: ByteArray, then: (Boolean) -> Unit): Writing {
        val writing = OneWriting()
        if (writes.begin(address)) {
            ownThread.execute {
                val isSaved = try {
                    val note = notes?.begin(address, bytes.size)
                    val saved = write(address, bytes, writing)
                    notes?.finish(note)
                    if (saved) notes?.forget(writes, ownThread, retry = true)
                    saved
                } finally {
                    writes.end(address)
                }
                main.execute { then(isSaved) }
            }
        } else {
            // Another write to the same document still hangs. Its file is none of this one's business.
            writing.giveUp()
            main.execute { then(false) }
        }
        return writing
    }

    private fun write(address: Address, bytes: ByteArray, writing: OneWriting): Boolean {
        // Not only an IOException below: these places are other apps, and they throw what they like.
        val begun = try {
            places.at(address)
        } catch (_: Exception) {
            return false
        }
        val isSaved = try {
            // The bytes may be gone already when nobody waits any more.
            if (writing.isWaitedFor) {
                begun.out.write(bytes)
                begun.finish()
            }
            writing.isDone()
        } catch (_: Exception) {
            false
        }
        if (!isSaved) begun.end()
        return isSaved
    }

    /**
     * Reads the file that the person has chosen, up to one byte more than [most]. By that one, whoever gets it knows that it's too long.
     *
     * @param then null when it can't be read. **Whoever gets the bytes has to overwrite them.**
     */
    fun read(address: Uri, most: Long, then: (ByteArray?) -> Unit) = read(address.address(), most, then)

    internal fun read(address: Address, most: Long, then: (ByteArray?) -> Unit) = ownThread.execute {
        val bytes = try {
            places.open(address).use { readUpTo(it, most) }
        } catch (_: Exception) {
            null
        }
        main.execute { then(bytes) }
    }

    /** The dialog has given this address, and nothing is written there. The empty file that it has made goes. */
    fun forget(address: Uri) = forget(address.address())

    internal fun forget(address: Address) = ownThread.execute {
        writes.alone(address) {
            try {
                places.deleteEmpty(address)
            } catch (_: Exception) {
                // It's gone already, or its place can't delete anything.
            }
        }
    }
}

/** Either it's done first, or it's given up first. Both are said on different threads. */
private class OneWriting : FilesInMemory.Writing {
    private enum class Is { Waited, Done, GivenUp }

    private val now = AtomicReference(Is.Waited)
    val isWaitedFor get() = now.get() == Is.Waited

    fun isDone() = now.compareAndSet(Is.Waited, Is.Done)
    override fun giveUp() = now.compareAndSet(Is.Waited, Is.GivenUp) || now.get() == Is.GivenUp
}

/** The place for all of it is made at once. One that grows would leave its smaller copies in memory. */
internal fun readUpTo(from: InputStream, most: Long): ByteArray {
    val all = ByteArray((most.coerceIn(0, MOST_OF_A_FILE) + 1).toInt())
    var count = 0
    var result: ByteArray? = null
    try {
        while (count < all.size) {
            val more = from.read(all, count, all.size - count)
            if (more < 0) break
            count += more
        }
        return (if (count == all.size) all else all.copyOf(count)).also { result = it }
    } finally {
        if (result !== all) all.fill(0)
    }
}

package io.cortexkit.alfonso.exchange

import java.io.DataInputStream
import java.io.DataOutputStream
import java.io.File
import java.io.FileOutputStream
import java.nio.file.Files
import java.nio.file.StandardCopyOption
import java.security.MessageDigest
import java.util.Base64
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executor
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow

/** An incomplete recovery file that its provider wouldn't let the app delete. */
data class LeftBehind(val name: String?)

internal interface RecoveryDocuments {
    fun address(text: String): Address?
    fun hold(address: Address)
    fun release(address: Address)

    /** Null if the document is gone; throws if the provider can't say. */
    fun info(address: Address): RecoveryInfo?

    /** True if the document is gone or was deleted. */
    fun delete(address: Address): Boolean
}

internal data class RecoveryInfo(val name: String?, val length: Long?)

/** Only the address and expected length are recorded; the recovery bytes belong in the chosen document alone. */
internal class RecoveryNotes(
    private val folder: () -> File,
    private val documents: RecoveryDocuments,
    private val now: () -> Long = System::currentTimeMillis,
) {
    internal data class Note(val address: Address, val length: Long, val file: File)
    private class Refusal(val note: Note, val name: LeftBehind, var shown: Boolean = true)

    private val ready = CountDownLatch(1)
    private val refused = LinkedHashMap<Address, Refusal>()
    private val leftBehindNow = MutableStateFlow<List<LeftBehind>>(emptyList())
    val leftBehind: StateFlow<List<LeftBehind>> get() = leftBehindNow

    fun start(worker: Executor) = worker.execute {
        try {
            val before = attempt { folder().listFiles().orEmpty() }.orEmpty()
            val notDeleted = before.mapNotNull { file ->
                val note = read(file) ?: return@mapNotNull null
                val left = if (now() - file.lastModified() >= SEVEN_DAYS) null else removePartial(note)
                if (left == null) {
                    finish(note)
                    null
                } else Refusal(note, left)
            }
            synchronized(refused) {
                notDeleted.forEach { refused[it.note.address] = it }
                publish()
            }
        } finally {
            ready.countDown()
        }
    }

    fun begin(address: Address, length: Int): Note? {
        // A save may be requested during startup, but the cleanup must be done before it touches the document.
        ready.await()
        val old = synchronized(refused) { refused.remove(address).also { if (it != null) publish() } }
        val note = write(address, length.toLong())
        if (note == null) {
            finish(old?.note)
        } else {
            // Some document providers offer only a grant for this process. That need not stop a save.
            attempt { documents.hold(note.address) }
        }
        return note
    }

    fun finish(note: Note?) {
        if (note != null && attempt { note.file.delete() || !note.file.exists() } == true) {
            attempt { documents.release(note.address) }
        }
    }

    fun forget(writes: Writes, worker: Executor, retry: Boolean) {
        val noLongerShown = synchronized(refused) {
            refused.values.filter { it.shown }.onEach { it.shown = false }.also { publish() }
        }
        for (old in noLongerShown) worker.execute {
            val address = old.note.address
            // A new save to this address retires the old note itself. A retry must never delete that save.
            writes.alone(address) {
                val note = synchronized(refused) { refused.remove(address)?.note } ?: return@alone
                try {
                    if (retry) removePartial(note)
                } finally {
                    finish(note)
                }
            }
        }
    }

    private fun publish() {
        leftBehindNow.value = refused.values.filter { it.shown }.map { it.name }
    }

    private fun removePartial(note: Note): LeftBehind? {
        val info = try {
            documents.info(note.address) ?: return null
        } catch (_: Exception) {
            RecoveryInfo(null, null)
        }
        // The write may have finished just before the process ended, leaving only the note behind.
        if (info.length == note.length || attempt { documents.delete(note.address) } == true) return null
        return LeftBehind(info.name)
    }

    private fun read(file: File): Note? {
        val note = attempt {
            if (!file.name.endsWith(SUFFIX)) return@attempt null
            DataInputStream(file.inputStream().buffered()).use { input ->
                val length = input.readLong()
                val text = input.readUTF()
                if (length < 0 || input.read() != -1 || file.name != nameFor(text)) return@use null
                documents.address(text)?.let { Note(it, length, file) }
            }
        }
        if (note == null) attempt { file.delete() }
        return note
    }

    private fun write(address: Address, length: Long): Note? = attempt {
        if (documents.address(address.text) != address) return@attempt null
        val directory = folder()
        directory.mkdirs()
        val file = File(directory, nameFor(address.text))
        val temporary = File.createTempFile("write-", ".tmp", directory)
        try {
            FileOutputStream(temporary).use { stream ->
                val data = DataOutputStream(stream)
                data.writeLong(length)
                data.writeUTF(address.text)
                stream.fd.sync()
            }
            // Replace an earlier note for the same document without leaving a gap in its record.
            Files.move(temporary.toPath(), file.toPath(), StandardCopyOption.ATOMIC_MOVE, StandardCopyOption.REPLACE_EXISTING)
            Note(address, length, file)
        } finally {
            attempt { temporary.delete() }
        }
    }

    private companion object {
        const val SEVEN_DAYS = 7 * 24 * 60 * 60 * 1_000L
        const val SUFFIX = ".pending"

        // The name is stable for replacement but mustn't contain the provider's path or document name.
        fun nameFor(address: String): String {
            val digest = MessageDigest.getInstance("SHA-256").digest(address.toByteArray())
            return Base64.getUrlEncoder().withoutPadding().encodeToString(digest) + SUFFIX
        }

        inline fun <T> attempt(work: () -> T): T? = try {
            work()
        } catch (_: Exception) {
            null
        }
    }
}

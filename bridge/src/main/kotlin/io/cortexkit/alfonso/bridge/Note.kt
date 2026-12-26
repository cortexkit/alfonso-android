package io.cortexkit.alfonso.bridge

import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.io.DataInputStream
import java.io.DataOutputStream
import java.io.File
import java.io.IOException

/**
 * Where the person is, as the screens tell it. It has to outlast the process: Android doesn't keep the state of the
 * screen, because the manifest says `stateNotNeeded`.
 *
 * @property page and [place] mean something only to the screens.
 * @property words the words in the fields that are open.
 */
data class ScreenNote(val page: String, val place: String, val words: List<FieldWords>)

/**
 * The words in a field that weren't sent yet. After a start, the newer of these and of the draft counts.
 *
 * @property edition the edition of the draft over which they were written, see [InField.edition]. With a lower one than the draft's they
 *   count for nothing. Null when another version of the app has written this.
 * @property isSaved the core had just these as the draft. If there's no draft any more, they were sent.
 * @property sent the words of messages for which the core had no answer yet.
 */
data class FieldWords(
    val computer: ComputerKey, val field: Field, val text: String, val at: Long,
    val edition: Long? = null, val isSaved: Boolean = false, val sent: List<SentWords> = emptyList(),
) {
    /** Without the words. */
    override fun toString() = "FieldWords($field, ${text.length} characters, at $at)"
}

/**
 * The words of a message that was sent and that the core hasn't answered.
 *
 * @property command its number. What becomes of it in the next process, [Core.Before.ends] says. Null in the moment before it has one.
 * @property isSaved the core had them as the draft before.
 */
data class SentWords(val command: Long?, val text: String, val isSaved: Boolean) {
    /** Without the words. */
    override fun toString() = "SentWords($command, ${text.length} characters)"
}

/** A command without a reply. Its bytes are null when it holds a secret: then only its id is written down. */
internal class NotedCommand(val id: Long, val bytes: ByteArray?)

/**
 * What the next process has to know.
 *
 * @property words are always read. Everything else is only read by the version of the app that has written it: the
 *   screens and the bytes of the commands may be others in the next one.
 * @property writtenAt when it was written, as [Core.timeOfDay]. Null in one of another version of the app.
 * @property endsItself the app ends itself right after it, because the core hangs.
 * @property restartedAt when the app last ended itself, as [Phone.steady] and [Phone.starts]. It stays in notes that were
 *   written for another reason, because the app must not end itself twice within ten minutes.
 */
internal class Note(
    val words: List<FieldWords>,
    val appVersion: String,
    val page: String,
    val place: String,
    val writtenAt: Long?,
    val endsItself: Boolean,
    val restartedAt: Moment?,
    val commands: List<NotedCommand>,
) {
    /** A moment that is still known after the end of the process. */
    data class Moment(val steady: Long, val starts: Int)
}

/** The one small file for the [Note]. It is written whole under another name first, so there is never half of one. */
internal class NoteFile(private val folder: File, private val appVersion: String) {
    private val file = File(folder, "note")
    private val next = File(folder, "note.next")

    /**
     * What a process has written outlasts its own end, so nothing waits for the storage here. When the phone itself loses
     * its power, the note may be gone.
     */
    @Throws(IOException::class)
    fun write(note: Note) {
        folder.mkdirs()
        next.writeBytes(bytes(note))
        if (!next.renameTo(file)) throw IOException("the note can't take its name")
    }

    /** Null when there is none or when it can't be read. With another version of the app, only the words are in it. */
    fun read(): Note? = try {
        if (file.exists()) read(file.readBytes()) else null
    } catch (_: IOException) {
        null
    }

    fun delete() {
        file.delete()
    }

    private fun bytes(note: Note): ByteArray {
        val bytes = ByteArrayOutputStream()
        DataOutputStream(bytes).apply {
            // Every version of the app reads this much, so it never changes. More goes to the end.
            writeInt(MARK)
            writeInt(note.words.size)
            for (one in note.words) {
                text(one.computer.text)
                when (val field = one.field) {
                    is Field.Fonso -> writeByte(0).also { text(field.fonso.text) }
                    is Field.Room -> writeByte(1).also { text(field.room.text) }
                }
                // Another version of the app can't do the commands again. So for it, what was sent without an answer is still in the field.
                text((one.sent.map { it.text } + one.text).filter { it.isNotBlank() }.joinToString("\n\n"))
                writeLong(one.at)
            }
            text(note.appVersion)
            // From here on, only the same version reads it.
            text(note.page)
            text(note.place)
            writeLong(note.writtenAt ?: 0)
            writeBoolean(note.endsItself)
            writeBoolean(note.restartedAt != null)
            note.restartedAt?.let {
                writeLong(it.steady)
                writeInt(it.starts)
            }
            writeInt(note.commands.size)
            for (command in note.commands) {
                writeLong(command.id)
                writeInt(command.bytes?.size ?: -1)
                command.bytes?.let(::write)
            }
            for (one in note.words) {
                text(one.text)
                writeLong(one.edition ?: NO_EDITION)
                writeBoolean(one.isSaved)
                writeInt(one.sent.size)
                for (sent in one.sent) {
                    writeLong(sent.command ?: 0)
                    text(sent.text)
                    writeBoolean(sent.isSaved)
                }
            }
            writeInt(MARK)
        }
        return bytes.toByteArray()
    }

    private fun read(bytes: ByteArray): Note? = DataInputStream(ByteArrayInputStream(bytes)).run {
        if (readInt() != MARK) return null
        val words = List(count()) {
            val computer = ComputerKey(text())
            val field = when (val kind = readByte().toInt()) {
                0 -> Field.Fonso(FonsoId(text()))
                1 -> Field.Room(RoomId(text()))
                else -> throw IOException("a field of kind $kind")
            }
            FieldWords(computer, field, text(), readLong())
        }
        val onlyWords = Note(words, "", "", "", writtenAt = null, endsItself = false, restartedAt = null, emptyList())
        try {
            val version = text()
            if (version != appVersion) return onlyWords
            val short = Note(
                words, version, page = text(), place = text(), writtenAt = readLong(), endsItself = readBoolean(),
                restartedAt = if (readBoolean()) Note.Moment(readLong(), readInt()) else null,
                commands = List(count()) { NotedCommand(readLong(), block()) },
            )
            val whole = words.map { one ->
                val text = text()
                val edition = readLong().takeUnless { it == NO_EDITION }
                one.copy(text = text, edition = edition, isSaved = readBoolean(), sent = List(count()) { SentWords(readLong().takeUnless { it == 0L }, text(), readBoolean()) })
            }
            val note = short.run { Note(whole, appVersion, page, place, writtenAt, endsItself, restartedAt, commands) }
            if (readInt() == MARK) note else onlyWords
        } catch (_: IOException) {
            onlyWords
        }
    }

    // Java's own `writeUTF` takes no more than 64 KB, and a person can write more than that.
    private fun DataOutputStream.text(text: String) {
        val bytes = text.toByteArray()
        writeInt(bytes.size)
        write(bytes)
    }

    private fun DataInputStream.text() = String(block() ?: throw IOException("no text"))

    /** Never more than there is, whatever a damaged file says. */
    private fun DataInputStream.count() = readInt().also { if (it !in 0..available()) throw IOException("a list of $it") }

    private fun DataInputStream.block(): ByteArray? {
        val size = readInt()
        if (size == -1) return null
        if (size !in 0..available()) throw IOException("a block of $size bytes")
        return ByteArray(size).also(::readFully)
    }

    private companion object {
        const val MARK = 0x464F4E31
        const val NO_EDITION = -1L
    }
}

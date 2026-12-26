package io.cortexkit.alfonso.bridge

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.util.Base64

class NoteTest {
    @get:Rule val folder = TemporaryFolder()
    private val words = listOf(
        FieldWords(ComputerKey("key"), Field.Fonso(FonsoId("a")), "Grüße 🦊", 7),
        FieldWords(ComputerKey("key"), Field.Room(RoomId("b")), "long ".repeat(30_000), -1, 3, isSaved = true, listOf(SentWords(8, "sent", true), SentWords(null, "Grüße", false))),
    )
    private val note = Note(
        words, "1.2", "fonso", "row 7", writtenAt = 99, endsItself = true, Note.Moment(12, 3),
        listOf(NotedCommand(5, byteArrayOf(1, 2)), NotedCommand(-6, null)),
    )

    private fun assertWhole(read: Note?) {
        read!!
        assertEquals(note.words, read.words)
        assertEquals(listOf(note.page, note.place, note.restartedAt), listOf(read.page, read.place, read.restartedAt))
        assertEquals(note.writtenAt to note.endsItself, read.writtenAt to read.endsItself)
        assertEquals(note.commands.map { it.id }, read.commands.map { it.id })
        assertArrayEquals(note.commands[0].bytes, read.commands[0].bytes)
        assertNull("a secret is only named", read.commands[1].bytes)
    }

    @Test
    fun `the note comes back as it was`() {
        val file = NoteFile(folder.root, "1.2")
        assertNull(file.read())
        file.write(note)
        assertWhole(file.read())
        file.delete()
        assertNull(file.read())
    }

    @Test
    fun `of another version only the words are read`() {
        NoteFile(folder.root, "1.2").write(note)
        val read = NoteFile(folder.root, "1.3").read()!!
        // What belongs to them is only for the same version. The commands are gone, so what was sent without an answer stands in the field again.
        val all = "sent\n\nGrüße\n\n" + words[1].text
        assertEquals(listOf(words[0], words[1].copy(text = all, edition = null, isSaved = false, sent = emptyList())), read.words)
        assertEquals(0, read.commands.size)
        assertEquals("", read.page)
        assertNull(read.restartedAt)
        assertEquals(null to false, read.writtenAt to read.endsItself)
    }

    /** The process can end at every byte that it writes. */
    @Test
    fun `a write that breaks off leaves the old note, and never half of one`() {
        val file = NoteFile(folder.root, "1.2")
        val old = Note(emptyList(), "1.2", "home", "", 5, false, null, emptyList())
        val next = folder.root.resolve("note.next")
        val finished = folder.root.resolve("note")
        file.write(note)
        val whole = finished.readBytes()
        file.write(old)
        for (end in whole.indices step 997) {
            next.writeBytes(whole.copyOf(end))
            assertEquals("home", file.read()?.page)
        }
        // The other files that a broken off write can leave don't disturb the next one.
        file.write(note)
        assertWhole(file.read())
        // Before the new one has its name, and after it.
        next.writeBytes(whole)
        assertWhole(file.read())
    }

    /** That needs a phone that lost its power in the wrong moment. All the same nothing may break the start of the app. */
    @Test
    fun `a damaged file is no note, or one with nothing but words`() {
        val file = NoteFile(folder.root, "1.2")
        val small = Note(words.take(1), "1.2", "fonso", "row 7", 99, true, Note.Moment(12, 3), note.commands)
        file.write(small)
        val finished = folder.root.resolve("note")
        val whole = finished.readBytes()
        for (end in whole.indices) {
            finished.writeBytes(whole.copyOf(end))
            assertEquals("cut off after $end", 0, file.read()?.commands?.size ?: 0)
        }
        for (at in whole.indices) {
            finished.writeBytes(whole.copyOf().also { it[at] = (it[at] + 0x40).toByte() })
            file.read()
        }
    }

    /**
     * The words that an older version of the app has saved are read by every later one. So these bytes stay as they are, and
     * when this test fails, the part of the note that holds them has to become as it was.
     */
    @Test
    fun `the words of the first version can still be read`() {
        val bytes = "Rk9OMQAAAAEAAAADa2V5AAAAAAFhAAAADEdyw7zDn2Ug8J+migAAAAAAAAAHAAAAAzEuMg=="
        folder.root.resolve("note").writeBytes(Base64.getDecoder().decode(bytes))
        val read = NoteFile(folder.root, "9").read()
        assertNotNull(read)
        assertEquals(words.take(1), read?.words)
    }

    @Test
    fun `nobody sees the words in a log`() {
        assertEquals("FieldWords(Fonso(fonso=FonsoId(text=a)), 8 characters, at 7)", words[0].toString())
    }
}

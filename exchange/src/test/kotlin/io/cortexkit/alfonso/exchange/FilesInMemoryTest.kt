package io.cortexkit.alfonso.exchange

import java.io.ByteArrayOutputStream
import java.io.File
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import java.util.concurrent.CompletableFuture
import java.util.concurrent.ThreadLocalRandom
import java.util.concurrent.atomic.AtomicReference
import kotlin.random.Random
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class FilesInMemoryTest {
    @get:Rule val folder = TemporaryFolder()
    private val places = PlayedPlaces()
    private val threads = Turns()
    private val main = Turns()
    private val files = FilesInMemory(places, Writes(), threads, main)
    private val said = ArrayList<Any?>()
    private val key = ByteArray(3_000) { 7 }
    private val notesFolder by lazy { folder.newFolder() }
    private val documents = PlayedRecoveryDocuments()

    private inner class PlayedRecoveryDocuments : RecoveryDocuments {
        val held = mutableSetOf<Address>()
        val refused = mutableSetOf<Address>()
        val deleted = ArrayList<Address>()
        var offersPermission = true
        var reportsLength = true

        override fun address(text: String) = text.removePrefix("content://com.example.gallery/").let(::from).takeIf { it.text == text }
        override fun hold(address: Address) {
            if (!offersPermission) throw SecurityException()
            held += address
        }
        override fun release(address: Address) {
            held -= address
        }
        override fun info(address: Address) = if (address.text in places.seen) {
            RecoveryInfo(address.text.substringAfterLast('/'), places.seen[address.text]?.size?.toLong()?.takeIf { reportsLength })
        } else null

        override fun delete(address: Address): Boolean {
            deleted += address
            if (address in refused) return false
            places.seen.remove(address.text)
            return true
        }
    }

    private fun notes(directory: File = notesFolder, now: () -> Long = System::currentTimeMillis) = RecoveryNotes({ directory }, documents, now)

    private fun restart(provider: Places = places, notes: RecoveryNotes = notes()) = FilesInMemory(provider, Writes(), threads, main, notes)

    private fun leftFromLastProcess(address: Address, bytes: ByteArray = byteArrayOf(7)): File {
        val old = notes()
        old.start { it.run() }
        val note = checkNotNull(old.begin(address, key.size))
        places.seen[address.text] = bytes
        return note.file
    }

    private fun runs() {
        threads.run()
        main.run()
    }

    @Test
    fun `it's saved when every byte is written, and otherwise nothing is left`() {
        files.save(from("key"), key, said::add)
        assertEquals("not on the main thread", emptyList<Any?>(), places.seen.keys.toList())
        runs()
        assertArrayEquals(key, places.seen[from("key").text])
        for ((room, failsAt) in listOf(0 to null, 2_999 to null, Int.MAX_VALUE to "begin", Int.MAX_VALUE to "finish")) {
            places.room = room
            places.failsAt = failsAt
            files.save(from("other"), key, said::add)
            runs()
            assertEquals("$room, $failsAt", setOf(from("key").text), places.seen.keys)
        }
        assertEquals(listOf<Any?>(true, false, false, false, false), said)
    }

    /** The person hears that it has failed, tries again and chooses the same document. */
    @Test
    fun `while a write to a document hangs, a second one fails at once and touches nothing`() {
        val first = files.save(from("key"), key, said::add)
        assertTrue(first.giveUp())
        places.seen[from("key").text] = ByteArray(0)
        files.save(from("key"), key) { said += "second $it" }
        main.run()
        assertEquals("it doesn't wait for the first one", listOf<Any?>("second false"), said)
        assertEquals(0, places.seen[from("key").text]?.size)
    }

    @Test
    fun restartingDoesNotLeaveAPartialRecoveryFileLookingSaved() {
        val address = from("backup.ckrecovery")
        val stopped = AssertionError("process ended")
        val provider = object : Places by places {
            override fun at(address: Address): Begun {
                assertEquals("the note is there before opening the document", 1, notesFolder.listFiles()!!.size)
                assertTrue("the permission is taken before opening the document", address in documents.held)
                val begun = places.at(address)
                return object : Begun by begun {
                    override val out = object : OutputStream() {
                        override fun write(byte: Int) {
                            places.seen[address.text] = byteArrayOf(byte.toByte())
                            throw stopped
                        }
                    }
                }
            }
        }
        restart(provider).save(address, key, said::add)
        assertTrue(stopped === assertThrows(AssertionError::class.java) { threads.run() })
        assertEquals(1, places.seen.getValue(address.text)?.size)
        assertTrue(said.isEmpty())

        restart()
        runs()
        assertNull("an incomplete recovery file remains visible after restart", places.seen[address.text])
        assertTrue(notesFolder.listFiles()!!.isEmpty())
        assertTrue(documents.held.isEmpty())
    }

    @Test
    fun `successful failed and abandoned saves remove their notes and release permission`() {
        val files = restart()
        files.save(from("good"), key, said::add)
        runs()
        assertTrue(notesFolder.listFiles()!!.isEmpty())
        assertTrue(documents.held.isEmpty())

        places.room = 1
        files.save(from("failed"), key, said::add)
        runs()
        assertTrue(notesFolder.listFiles()!!.isEmpty())
        assertTrue(documents.held.isEmpty())

        assertTrue(files.save(from("abandoned"), key, said::add).giveUp())
        runs()
        assertTrue(notesFolder.listFiles()!!.isEmpty())
        assertTrue(documents.held.isEmpty())
        assertEquals(listOf<Any?>(true, false, false), said)
    }

    @Test
    fun `missing persistent permission or storage for a note doesn't stop a save`() {
        documents.offersPermission = false
        val address = from("key")
        restart().save(address, key, said::add)
        runs()
        restart(notes = notes(folder.newFile())).save(address, key, said::add)
        runs()
        assertArrayEquals(key, places.seen[address.text])
        assertEquals(listOf<Any?>(true, true), said)
    }

    @Test
    fun `a refused deletion leaves a name, a note and permission to try again next start`() {
        val address = from("left")
        val note = leftFromLastProcess(address)
        documents.refused += address
        val files = restart()
        runs()
        assertEquals(listOf(LeftBehind("left")), files.leftBehind.value)
        assertTrue(note.exists())
        assertTrue(address in documents.held)

        documents.refused.clear()
        val next = restart()
        runs()
        assertNull(places.seen[address.text])
        assertTrue(next.leftBehind.value.isEmpty())
        assertFalse(note.exists())
        assertTrue(documents.held.isEmpty())
    }

    @Test
    fun `saving over a refused document replaces its note and another start keeps the file`() {
        val address = from("try again")
        val note = leftFromLastProcess(address)
        documents.refused += address
        val files = restart()
        runs()
        assertEquals(listOf(LeftBehind("try again")), files.leftBehind.value)
        files.save(address, key, said::add)
        runs()
        assertEquals(listOf<Any?>(true), said)
        assertTrue(files.leftBehind.value.isEmpty())
        assertFalse(note.exists())
        documents.refused.clear()
        restart()
        runs()
        assertArrayEquals(key, places.seen[address.text])
        assertEquals(listOf(address), documents.deleted)
    }

    @Test
    fun `a note left after the last byte does not delete a complete document of known length`() {
        val complete = from("complete")
        val note = leftFromLastProcess(complete, key)
        restart()
        runs()
        assertArrayEquals(key, places.seen[complete.text])
        assertFalse(note.exists())
        assertTrue(documents.deleted.isEmpty())
        assertTrue(documents.held.isEmpty())

        documents.reportsLength = false
        leftFromLastProcess(complete, key)
        restart()
        runs()
        assertNull(places.seen[complete.text])
    }

    @Test
    fun `a note older than seven days and an unreadable note are discarded`() {
        val address = from("old")
        val note = leftFromLastProcess(address)
        File(notesFolder, "unreadable.pending").writeBytes(byteArrayOf(1, 2))
        val next = restart(notes = notes(now = { note.lastModified() + 8 * 24 * 60 * 60 * 1_000L }))
        runs()
        assertTrue(next.leftBehind.value.isEmpty())
        assertTrue(notesFolder.listFiles()!!.isEmpty())
        assertEquals(1, places.seen[address.text]?.size)
        assertTrue(documents.deleted.isEmpty())
        assertTrue(documents.held.isEmpty())
    }

    @Test
    fun `acknowledging the name leaves the refused document to the person`() {
        val address = from("left")
        val note = leftFromLastProcess(address)
        documents.refused += address
        val files = restart()
        runs()
        files.areKnown()
        runs()
        assertTrue(files.leftBehind.value.isEmpty())
        assertFalse(note.exists())
        assertTrue(documents.held.isEmpty())
        assertEquals(1, places.seen[address.text]?.size)
        assertEquals(listOf(address), documents.deleted)
    }

    @Test
    fun `a successful save elsewhere retries deletion of an earlier refusal`() {
        val address = from("left")
        val note = leftFromLastProcess(address)
        documents.refused += address
        val files = restart()
        runs()
        documents.refused.clear()
        files.save(from("good"), key, said::add)
        runs()
        assertEquals(listOf<Any?>(true), said)
        assertTrue(files.leftBehind.value.isEmpty())
        assertEquals(listOf(address, address), documents.deleted)
        assertNull(places.seen[address.text])
        assertFalse(note.exists())
    }

    @Test
    fun `two writes in progress have separate notes and startup only deletes the earlier document`() {
        val first = from("one")
        val second = from("two")
        leftFromLastProcess(first)
        val provider = object : Places by places {
            override fun at(address: Address): Begun {
                assertEquals(listOf(first), documents.deleted)
                if (address == first) {
                    assertEquals(1, notesFolder.listFiles()!!.size)
                    threads.run()
                    assertEquals(1, notesFolder.listFiles()!!.size)
                } else {
                    assertEquals(2, notesFolder.listFiles()!!.size)
                    assertEquals(setOf(first, second), documents.held)
                }
                return places.at(address)
            }
        }
        val files = restart(provider)
        files.save(first, key, said::add)
        files.save(second, key, said::add)
        runs()
        assertArrayEquals(key, places.seen[first.text])
        assertArrayEquals(key, places.seen[second.text])
        assertEquals(listOf<Any?>(true, true), said)
        assertTrue(notesFolder.listFiles()!!.isEmpty())
        assertTrue(documents.held.isEmpty())
    }

    @Test
    fun `one that is finished after it was given up deletes its file, and never that of a later one`() {
        // A place that takes all bytes and then doesn't come back.
        lateinit var first: FilesInMemory.Writing
        var hangs = true
        val slow = object : Places by places {
            override fun at(address: Address): Begun {
                val begun = places.at(address)
                return object : Begun by begun {
                    override fun finish() {
                        if (hangs) assertTrue(first.giveUp())
                        begun.finish()
                    }
                }
            }
        }
        val files = FilesInMemory(slow, Writes(), threads, main)
        first = files.save(from("key"), key, said::add)
        runs()
        assertEquals(listOf<Any?>(false), said)
        assertEquals("the late one is gone", emptySet<String>(), places.seen.keys)

        hangs = false
        files.save(from("key"), key, said::add)
        runs()
        assertEquals(listOf<Any?>(false, true), said)
        assertArrayEquals(key, places.seen[from("key").text])
    }

    @Test
    fun `giving up a file that is there already doesn't take it away`() {
        val writing = files.save(from("key"), key, said::add)
        threads.run()
        assertFalse(writing.giveUp())
        runs()
        assertEquals(listOf<Any?>(true), said)
        assertArrayEquals(key, places.seen[from("key").text])
    }

    /** With real threads. The person tries again with the same document until it's saved, and gives each one up after a while or not. */
    @Test
    fun `whatever is said about a document is true in the end`() {
        var saved = 0
        var notSaved = 0
        var refused = 0
        repeat(300) { seed ->
            val random = Random(seed)
            val document = AtomicReference<ByteArray?>()
            val slow = object : Places by places {
                override fun at(address: Address): Begun {
                    val (writes, returns, deletes) = List(3) { ThreadLocalRandom.current().nextLong(3) }
                    return object : Begun {
                        override val out = ByteArrayOutputStream()
                        override fun finish() {
                            Thread.sleep(writes)
                            document.set(out.toByteArray())
                            Thread.sleep(returns)
                        }
                        override fun delete() {
                            Thread.sleep(deletes)
                            document.set(null)
                        }
                    }
                }
            }
            val started = ArrayList<Thread>()
            val files = FilesInMemory(slow, Writes(), { work -> started += Thread(work).apply { start() } }, { it.run() })
            val savedIn = (0 until 8).firstOrNull { round ->
                val before = started.size
                val isSaved = CompletableFuture<Boolean>()
                val writing = files.save(from("key"), ByteArray(10) { round.toByte() }, isSaved::complete)
                if (started.size == before) refused++
                Thread.sleep(random.nextLong(4))
                if (random.nextInt(4) != 0) !writing.giveUp() && isSaved.get() else isSaved.get()
            }
            started.forEach(Thread::join)
            if (savedIn != null) saved++ else notSaved++
            assertArrayEquals("seed $seed", savedIn?.let { round -> ByteArray(10) { round.toByte() } }, document.get())
        }
        assertTrue("$saved, $notSaved, $refused", saved > 50 && refused > 50)
    }

    @Test
    fun `at most one byte more than allowed is read, and what can't be read is nothing`() {
        places.seen[from("exact").text] = ByteArray(9) { 1 }
        places.seen[from("long").text] = ByteArray(200_000) { 2 }
        places.seen[from("empty").text] = ByteArray(0)
        val read = ArrayList<ByteArray?>()
        for (name in listOf("exact", "long", "empty", "gone")) files.read(from(name), most = 9, read::add)
        runs()
        assertArrayEquals(ByteArray(9) { 1 }, read[0])
        assertArrayEquals(ByteArray(10) { 2 }, read[1])
        assertEquals(0, read[2]?.size)
        assertNull(read[3])
    }

    /** Keeps the arrays into which it was read. */
    private class Watched(private val bytes: ByteArray, private val breaks: Boolean = false) : InputStream() {
        val into = HashSet<ByteArray>()
        private var at = 0
        override fun read() = throw UnsupportedOperationException()
        override fun read(to: ByteArray, from: Int, most: Int): Int {
            into += to
            if (at == bytes.size) return if (breaks) throw IOException() else -1
            to[from] = bytes[at++]
            return 1
        }
    }

    @Test
    fun `no copy of a file that was read stays in memory`() {
        val whole = Watched(ByteArray(5) { 3 })
        val read = readUpTo(whole, 9)
        assertArrayEquals(ByteArray(5) { 3 }, read)
        assertTrue(whole.into.none { it === read })
        assertTrue(whole.into.all { array -> array.all { it == 0.toByte() } })

        val broken = Watched(ByteArray(5) { 3 }, breaks = true)
        assertTrue(runCatching { readUpTo(broken, 9) }.isFailure)
        assertTrue(broken.into.single().all { it == 0.toByte() })

        val tooLong = Watched(ByteArray(50) { 3 })
        assertTrue("then there's only the one", tooLong.into.isEmpty() && readUpTo(tooLong, 9) === tooLong.into.single())
    }
}

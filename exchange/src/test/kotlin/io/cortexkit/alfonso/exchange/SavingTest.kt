package io.cortexkit.alfonso.exchange

import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.FileNotFoundException
import java.io.IOException
import java.io.OutputStream
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

internal class Full : IOException()

/** The gallery and a folder of another app, which take only so many bytes. */
internal class PlayedPlaces(var room: Int = Int.MAX_VALUE, var failsAt: String? = null) : Places {
    /** What others can see. Null stands for one that isn't finished. */
    val seen = LinkedHashMap<String, ByteArray?>()

    private fun begin(name: String): Begun {
        if (failsAt == "begin") throw SecurityException()
        seen[name] = null
        val bytes = ByteArrayOutputStream()
        return object : Begun {
            override val out = object : OutputStream() {
                override fun write(byte: Int) {
                    if (bytes.size() == room) throw Full()
                    bytes.write(byte)
                }
            }

            override fun finish() {
                if (failsAt == "finish") throw IOException()
                seen[name] = bytes.toByteArray()
            }

            override fun delete() {
                seen.remove(name)
                if (failsAt == "finish") throw UnsupportedOperationException()
            }
        }
    }

    override fun inGallery(name: String, type: String) = begin("$type $name")
    override fun at(address: Address) = begin(address.text)
    override fun open(address: Address) = seen[address.text]?.let(::ByteArrayInputStream) ?: throw FileNotFoundException()
    override fun deleteEmpty(address: Address) {
        if (seen[address.text]?.size == 0) seen.remove(address.text)
    }

    override fun isStorageFull(e: Throwable) = e is Full
}

class SavingTest {
    @get:Rule
    val folder = TemporaryFolder()

    private val writes = Writes()
    private val worker = Turns()
    private val main = Turns()
    private val bytes = ByteArray(200_000) { it.toByte() }

    private fun saves(places: Places, file: File = folder.newFile().apply { writeBytes(bytes) }, begin: Saving.(File, (Saved) -> Unit) -> Unit): Saved {
        val results = ArrayList<Saved>()
        Saving(places, writes, worker, main).begin(file, results::add)
        assertEquals("the main thread doesn't write", emptyList<Saved>(), results)
        worker.run()
        assertEquals("and hears of it at its own time", emptyList<Saved>(), results)
        main.run()
        return results.single()
    }

    @Test
    fun `it's saved when every byte is written`() {
        val places = PlayedPlaces()
        assertEquals(Saved.Done, saves(places) { file, then -> intoGallery(file, "a/fox?.jpg", "image/jpeg", then) })
        assertEquals(Saved.Done, saves(places) { file, then -> at(from("letter"), file, then) })
        assertEquals(listOf("image/jpeg fox_.jpg", from("letter").text), places.seen.keys.toList())
        places.seen.values.forEach { assertArrayEquals(bytes, it) }
    }

    @Test
    fun `whatever goes wrong, nothing is said to be saved and nothing is left`() {
        for ((room, failsAt, why) in listOf(
            Triple(0, null, NotSaved.StorageFull), Triple(199_999, null, NotSaved.StorageFull),
            Triple(Int.MAX_VALUE, "begin", NotSaved.Failed), Triple(Int.MAX_VALUE, "finish", NotSaved.Failed),
        )) {
            val places = PlayedPlaces(room, failsAt)
            assertEquals("$room, $failsAt", Saved.Not(why), saves(places) { file, then -> intoGallery(file, "fox.jpg", "image/jpeg", then) })
            assertTrue("$room, $failsAt", places.seen.isEmpty())
        }
    }

    /** The recovery key's file can be written there, by [FilesInMemory]. */
    @Test
    fun `a document that somebody else is writing isn't touched`() {
        val places = PlayedPlaces().apply { seen[from("letter").text] = ByteArray(0) }
        assertTrue(writes.begin(from("letter")))
        val results = ArrayList<Saved>()
        Saving(places, writes, worker, main).apply {
            at(from("letter"), folder.newFile(), results::add)
            forget(from("letter"))
        }
        worker.run()
        main.run()
        assertEquals(listOf<Saved>(Saved.Not(NotSaved.Failed)), results)
        assertEquals(0, places.seen[from("letter").text]?.size)
        writes.end(from("letter"))
        assertEquals(Saved.Done, saves(places) { file, then -> at(from("letter"), file, then) })
        assertEquals("the next one has its turn", Saved.Done, saves(places) { file, then -> at(from("letter"), file, then) })
    }

    /** Android can delete a document at any time. The dialog has made an empty file by then. */
    @Test
    fun `without the document, the empty file goes, too`() {
        val places = PlayedPlaces()
        assertEquals(Saved.Not(NotSaved.FileGone), saves(places, File(folder.root, "gone")) { file, then -> at(from("letter"), file, then) })
        assertTrue(places.seen.isEmpty())
    }

    @Test
    fun `an address that nobody waits for any more loses its file only when it's empty`() {
        val places = PlayedPlaces()
        places.seen[from("new").text] = ByteArray(0)
        places.seen[from("old").text] = bytes
        val saving = Saving(places, writes, worker, main)
        saving.forget(from("new"))
        saving.forget(from("old"))
        worker.run()
        assertEquals(setOf(from("old").text), places.seen.keys)
    }

    @Test
    fun `what a gallery shows`() {
        for (type in listOf("image/jpeg", "image/gif", "video/mp4", "video/webm")) assertTrue(type, isShownInGalleries(type))
        for (type in listOf("image/svg+xml", "application/pdf", "audio/mpeg", "text/plain")) assertFalse(type, isShownInGalleries(type))
    }
}

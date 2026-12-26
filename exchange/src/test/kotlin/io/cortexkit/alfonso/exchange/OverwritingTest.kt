package io.cortexkit.alfonso.exchange

import java.io.FileNotFoundException
import java.io.FileOutputStream
import java.io.File
import java.io.IOException
import java.io.RandomAccessFile
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** A real file behind an app that keeps to Android's rules as far as the test says. */
private class PlayedDocument(
    val file: File,
    val knowsEmptying: Boolean = true,
    val takesItForWriting: Boolean = false,
    val isPipe: Boolean = false,
    val canCut: Boolean = true,
    val opens: Boolean = true,
) : Document {
    override fun open(how: String): OpenDocument {
        if (!opens || how == "wt" && !knowsEmptying) throw FileNotFoundException(how)
        if (how == "wt" && !takesItForWriting) RandomAccessFile(file, "rw").use { it.setLength(0) }
        // The way in which "w" works on Android: from the beginning, and nothing is cut.
        val opened = RandomAccessFile(file, "rw")
        return object : OpenDocument {
            override val out = FileOutputStream(opened.fd)
            override val length get() = if (isPipe) null else opened.length()
            override fun cut(length: Long) = if (canCut) opened.setLength(length) else throw IOException()
            override fun flush() = opened.fd.sync()
        }
    }

    override fun length() = file.length()
    override fun delete() {
        file.delete()
    }
    override fun deleteEmpty() {
        if (file.length() == 0L) file.delete()
    }
}

class OverwritingTest {
    @get:Rule
    val folder = TemporaryFolder()

    private val old = ByteArray(5_000) { 1 }
    private val new = ByteArray(3_000) { 2 }
    private fun older(bytes: ByteArray = old) = folder.newFile().apply { writeBytes(bytes) }

    private fun writes(document: Document, bytes: ByteArray = new): Boolean {
        val begun = document.writeAnew()
        return try {
            begun.out.write(bytes)
            begun.finish()
            true
        } catch (_: IOException) {
            begun.end()
            false
        }
    }

    @Test
    fun `an older and longer document has only the new bytes afterwards`() {
        for (document in listOf(
            PlayedDocument(older()),
            PlayedDocument(older(), knowsEmptying = false),
            PlayedDocument(older(), takesItForWriting = true),
            PlayedDocument(older(), isPipe = true),
        )) {
            assertTrue(writes(document))
            assertArrayEquals(new, document.file.readBytes())
        }
    }

    @Test
    fun `whoever can't get rid of the old bytes has saved nothing`() {
        for (document in listOf(
            PlayedDocument(older(), knowsEmptying = false, canCut = false),
            PlayedDocument(older(), knowsEmptying = false, isPipe = true),
        )) {
            assertFalse(writes(document))
            assertFalse("a broken file must not look like a saved one", document.file.exists())
        }
    }

    @Test
    fun `an app that can't cut is good enough when nothing has to be cut`() {
        for (isPipe in listOf(true, false)) for (before in listOf(ByteArray(0), ByteArray(3_000), ByteArray(10))) {
            val document = PlayedDocument(older(before), knowsEmptying = false, isPipe = isPipe, canCut = false)
            assertTrue(writes(document))
            assertArrayEquals(new, document.file.readBytes())
        }
    }

    @Test
    fun `an older document stays as long as nothing of it is lost`() {
        val closed = PlayedDocument(older(), opens = false)
        assertThrows(IOException::class.java) { closed.writeAnew() }
        assertArrayEquals(old, closed.file.readBytes())

        val untouched = PlayedDocument(older(), knowsEmptying = false)
        untouched.writeAnew().end()
        assertArrayEquals(old, untouched.file.readBytes())
    }

    @Test
    fun `the empty file of Android's dialog goes when it can't be opened, or when nothing is written`() {
        val closed = PlayedDocument(older(ByteArray(0)), opens = false)
        assertThrows(IOException::class.java) { closed.writeAnew() }
        assertFalse(closed.file.exists())
        for (knowsEmptying in listOf(true, false)) {
            val new = PlayedDocument(older(ByteArray(0)), knowsEmptying)
            new.writeAnew().end()
            assertFalse(new.file.exists())
        }
    }
}

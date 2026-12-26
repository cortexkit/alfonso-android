package io.cortexkit.alfonso.exchange

import java.io.File
import java.util.zip.ZipEntry
import java.util.zip.ZipOutputStream
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

private const val DAY = 24 * 60 * 60 * 1000L

class GivingOutTest {
    @get:Rule
    val root = TemporaryFolder()

    private lateinit var out: File
    private lateinit var copies: File
    private lateinit var documents: File
    private lateinit var secret: File
    private lateinit var files: HandedOut
    private var time = 1_800_000_000_000

    @Before
    fun `the folders of the app`() {
        out = File(root.root, "cache/out")
        copies = root.newFolder("cache", "handed")
        documents = root.newFolder("cache", "documents")
        secret = File(root.newFolder("core"), "store").apply { writeText("keys") }
        files = HandedOut(out, copies, listOf(documents)) { time }
    }

    private fun document(name: String = "0f3a", text: String = "words") = File(documents, name).apply { writeText(text) }

    @Test
    fun `another app finds the file under exactly its address`() {
        val handed = files.file(document(), "Fox?\n.pdf", "application/pdf")!!
        assertEquals("Fox_.pdf", handed.file.name)
        // The app was ended meanwhile, and Android has started it for this question.
        val later = HandedOut(out, copies, listOf(documents)) { time }
        val found = later.find(handed.number, "Fox_.pdf")!!
        assertEquals("words" to "application/pdf", found.file.readText() to found.type)
        for ((number, name) in listOf(
            handed.number to "fox_.pdf", handed.number to "..", handed.number to "", handed.number to "about", handed.number to "../about",
            handed.number.dropLast(1) + "g" to "Fox_.pdf", "." to "Fox_.pdf", ".." to "store", "" to "Fox_.pdf", "../../core" to "store",
            "$time-${"0".repeat(32)}" to "Fox_.pdf",
        )) assertNull("$number/$name", later.find(number, name))
    }

    /** A video can have 256 MB. */
    @Test
    fun `the copy of the core isn't copied a second time`() {
        val copy = File(copies, "$time-0/fox.mp4").apply { parentFile!!.mkdirs(); writeText("a video") }
        val handed = files.file(copy, "another name", "video/mp4")!!
        assertEquals(copy.canonicalFile, handed.file.canonicalFile)
        assertNotNull(files.find(handed.number, "fox.mp4"))
        assertEquals("only what is known about it", listOf("about", "file"), File(out, handed.number).list()!!.sorted())
        assertEquals(emptyList<String>(), File(out, "${handed.number}/file").list()!!.toList())
        copy.delete()
        assertNull("the core has deleted it", files.find(handed.number, "fox.mp4"))
    }

    @Test
    fun `no other file of the app gets out, whoever asks`() {
        assertNull(files.file(secret, "store", "text/plain"))
        assertNull(files.file(File(documents, "../../core/store"), "store", "text/plain"))
        assertNull(files.file(File(documents, "gone"), "gone", "text/plain"))
        assertNull(files.file(documents, "folder", "text/plain"))
        assertEquals("nothing is left of it", emptyList<String>(), out.list().orEmpty().toList())
        // Not even when what is known about a handed one was changed.
        val handed = files.file(document(), "a.txt", "text/plain")!!
        File(out, "${handed.number}/about").writeText("${secret.path}\ntext/plain")
        assertNull(files.find(handed.number, "store"))
        File(out, "${handed.number}/about").writeText("damaged")
        assertNull(files.find(handed.number, "a.txt"))
    }

    @Test
    fun `a long text becomes a file`() {
        val handed = files.text("many words", "reply.txt")!!
        assertEquals("many words", handed.file.readText())
        assertEquals("text/plain", handed.type)
        assertTrue(isShort("a".repeat(10), 10) && isShort("\u00e9".repeat(5), 10) && isShort("\u20ac".repeat(3), 9))
        assertFalse(isShort("a".repeat(11), 10) || isShort("\u00e9".repeat(6), 11) || isShort("\u20ac".repeat(3), 8))
    }

    @Test
    fun `each one goes after a day, and all of them at signing out`() {
        val first = files.file(document(), "a.txt", "text/plain")!!
        time += DAY
        val second = files.file(document(), "a.txt", "text/plain")!!
        assertNotNull("one day is allowed", files.find(first.number, "a.txt"))
        time += 1
        files.clearOld()
        assertNull(files.find(first.number, "a.txt"))
        assertNotNull(files.find(second.number, "a.txt"))
        // The clock was set back by a year.
        time -= 365 * DAY
        File(out, "something else").writeText("")
        files.clearOld()
        assertEquals(emptyList<String>(), out.list()!!.toList())
        files.text("words", "a.txt")
        files.clear()
        assertFalse(out.exists())
    }

    @Test
    fun `names that a file system can't bear`() {
        for ((given, safe) in listOf(
            "report.pdf" to "report.pdf",
            "../../core/store" to "store",
            "C:\\Users\\ada\\fox.jpg" to "fox.jpg",
            "a<b>c:d\"e|f?g*h.txt" to "a_b_c_d_e_f_g_h.txt",
            "two\nlines\u0000.txt" to "twolines.txt",
            "\u202Egpj.exe" to "gpj.exe",
            "half \uD83E.txt" to "half.txt",
            " .hidden. " to "hidden",
            "..." to "file", "" to "file", "/" to "file", "a/" to "file",
            ".jpg" to "jpg",
            "con" to "_con", "NUL.txt" to "_NUL.txt", "com7.tar.gz" to "_com7.tar.gz", "contract.pdf" to "contract.pdf",
            "\u00c7al\u0131\u015fma \uD83E\uDD8A.md" to "\u00c7al\u0131\u015fma \uD83E\uDD8A.md",
            "a.this is no ending" to "a.this is no ending",
        )) assertEquals(given, safe, safeName(given))
        for (letter in listOf("a", "\u00e9", "\u20ac", "\uD83E\uDD8A")) {
            val name = safeName(letter.repeat(300) + ".markdown")
            assertTrue(name, name.toByteArray().size in 190..200 && name.endsWith("$letter.markdown"))
        }
    }

    @Test
    fun `an app package is known by what is in it`() {
        fun archive(name: String, vararg entries: String) = root.newFile(name).also { file ->
            ZipOutputStream(file.outputStream()).use { zip -> entries.forEach { zip.putNextEntry(ZipEntry(it)); zip.write(1) } }
        }
        assertTrue(installs(archive("holiday photos.zip", "classes.dex", "AndroidManifest.xml")))
        assertTrue(installs(archive("fox.jpg", "base/manifest/AndroidManifest.xml")))
        assertTrue(installs(archive("several.zip", "readme.txt", "parts/Base.APK")))
        assertFalse(installs(archive("letter.docx", "word/document.xml", "docs/AndroidManifest.xml")))
        assertTrue("by its name alone", installs(root.newFile("a.ApK").apply { writeText("words") }))
        assertFalse(installs(root.newFile("a.txt").apply { writeText("AndroidManifest.xml") }))
        val whole = archive("whole.zip", "words.txt").readBytes()
        assertTrue("nobody can look into it", installs(root.newFile("cut.zip").apply { writeBytes(whole.copyOf(whole.size / 2)) }))
        assertFalse(installs(root.newFile("empty")))
    }

    @Test
    fun `only the web and mail are opened`() {
        for (link in listOf("https://example.org", "http://example.org/a?b#c", "https://localhost:8080/", "mailto:ada@example.org", "mailto:?subject=Fox")) {
            assertEquals(link, addressToOpen(link))
        }
        assertEquals("Android doesn't know the letters in capitals", "https://Example.org/A", addressToOpen("HTTPS://Example.org/A"))
        assertEquals("mailto:ada@example.org?subject=Fox&body=a", addressToOpen("mailto:ada@example.org?subject=Fox&attach=/sdcard/fox.jpg&body=a&attachment=b"))
        assertEquals("mailto:ada@example.org", addressToOpen("mailto:ada@example.org?ATTACH=/sdcard/fox.jpg"))
        for (link in listOf(
            "intent:#Intent;action=android.intent.action.DIAL;end", "intent://example.org#Intent;scheme=https;end", "javascript:alert(1)", "file:///sdcard/a",
            "content://media/1", "tel:123", "sms:123", "market://details?id=a", "about:blank", "data:text/html,a", "example.org", "", ":", "https:", "https://",
            "https:example.org", "https:///a", "https://?a", "https:\\\\example.org", "https://\\example.org", " https://example.org", "https://example.org\n",
            "https://example.org/a b", "java\nscript:alert(1)", "mailto:", "mailto:?attach=/sdcard/a",
        )) assertNull(link, addressToOpen(link))
    }
}

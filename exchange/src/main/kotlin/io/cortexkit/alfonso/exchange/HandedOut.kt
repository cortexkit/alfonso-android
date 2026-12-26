package io.cortexkit.alfonso.exchange

import java.io.File
import java.io.IOException
import java.util.zip.ZipFile
import kotlin.random.Random

/** One file that another app may read. */
internal class Handed(val number: String, val file: File, val type: String)

/** Why another app doesn't get a file. */
enum class NotHanded {
    /** It would install an app. It can be shared, and never opened: a Fonso that was talked into something could show such a button. */
    IsAPackage,

    /** The file isn't there any more, or the phone couldn't write a copy of it. */
    NotMade,
}

/**
 * The files that other apps may read, each under a number that nobody can guess. A file is registered here when the person shares it, and
 * [HandedOutFiles] finds nothing else. All of it lies in folders, because the other app may ask when this one has long been ended, and
 * Android then starts it anew only for that.
 *
 * Everything here reads or writes files, so none of it belongs on the main thread.
 *
 * @param folder belongs to this class alone. In it, each file has a folder with its number.
 * @param copies where the core puts its own copies for other apps. Those are handed out as they are, and the core deletes them.
 * @param sources the folders of which a file may be copied. A path comes to a page from the core, and another one would be a mistake.
 */
internal class HandedOut(private val folder: File, private val copies: File, private val sources: List<File>, private val timeOfDay: () -> Long) {
    /** Makes a file ready for another app, under this name. */
    fun file(file: File, name: String, type: String): Handed? = hand(type) { into ->
        when {
            file.isIn(copies) -> file
            sources.any(file::isIn) -> file.copyTo(File(into, safeName(name)))
            else -> throw IOException("not a file for others")
        }
    }

    /** The same for a text that is too long to go as one. */
    fun text(text: String, name: String): Handed? = hand("text/plain") { into -> File(into, safeName(name)).also { it.writeText(text) } }

    private fun hand(type: String, make: (into: File) -> File): Handed? {
        clearOld()
        // The moment stands in front, for the day on which it has to go.
        val number = "${timeOfDay()}-${Random.nextBytes(16).joinToString("") { "%02x".format(it) }}"
        val itsFolder = File(folder, number)
        return try {
            val into = File(itsFolder, CONTENT)
            if (!into.mkdirs()) throw IOException()
            val file = make(into)
            if (!file.isFile) throw IOException()
            File(itsFolder, ABOUT).writeText("${file.canonicalPath}\n$type")
            Handed(number, file, type)
        } catch (_: IOException) {
            itsFolder.deleteRecursively()
            null
        }
    }

    /** What another app gets for this address, or null. Its two parts come from outside. */
    fun find(number: String, name: String): Handed? {
        if (!NUMBER.matches(number)) return null
        val (path, type) = try {
            File(File(folder, number), ABOUT).readText().split('\n').takeIf { it.size == 2 } ?: return null
        } catch (_: IOException) {
            return null
        }
        val file = File(path)
        val isOne = file.name == name && file.isFile && (file.isIn(copies) || file.isIn(File(File(folder, number), CONTENT)))
        return if (isOne) Handed(number, file, type) else null
    }

    /** Whatever is older than a day. One from the far future, too: the clock was set back, and it would stay for ever. */
    fun clearOld() {
        val now = timeOfDay()
        folder.listFiles()?.forEach { its ->
            val made = its.name.substringBefore('-').toLongOrNull()
            if (made == null || made !in now - DAY..now + DAY) its.deleteRecursively()
        }
    }

    fun clear() {
        folder.deleteRecursively()
    }

    private companion object {
        const val DAY = 24 * 60 * 60 * 1000L
        const val CONTENT = "file"
        const val ABOUT = "about"
        val NUMBER = Regex("[0-9]{1,19}-[0-9a-f]{32}")
    }
}

/** With all links and dots followed, so that no path only looks as if it were in the folder. */
private fun File.isIn(folder: File) = canonicalFile.startsWith(folder.canonicalFile) && canonicalFile != folder.canonicalFile

/**
 * Whether opening this file would install an app, whatever it's called. An app package is an archive with a certain entry in it. One
 * that can't be read counts as one, because Android's installer may be less strict.
 *
 * The core has looked already (`Offers.mayBeOpened`). This is the last look before the button does something.
 */
internal fun installs(file: File): Boolean {
    if (file.extension.lowercase() in PACKAGES) return true
    return try {
        val first = file.inputStream().use { input -> ByteArray(4).also { input.read(it) } }
        // Android only takes a package that begins like every archive.
        if (String(first, Charsets.ISO_8859_1) != "PK\u0003\u0004") return false
        ZipFile(file).use { zip ->
            zip.entries().asSequence().any {
                it.name == "AndroidManifest.xml" || it.name == "base/manifest/AndroidManifest.xml" || it.name.substringAfterLast('.', "").lowercase() in PACKAGES
            }
        }
    } catch (_: IOException) {
        true
    } catch (_: IllegalArgumentException) {
        // A name in it that isn't text.
        true
    }
}

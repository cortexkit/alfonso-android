package io.cortexkit.alfonso.words

import java.io.File

/** Sentences for a person to read. The tests put them into `written/` in the build folder of this module. */
object Written {
    private val folder = File(System.getProperty("alfonso.written")!!)

    fun file(name: String, lines: List<String>) {
        folder.mkdirs()
        folder.resolve("$name.txt").writeText(lines.joinToString("\n", postfix = "\n"))
    }
}

package io.cortexkit.alfonso.bridge.bytes

import org.junit.Assume.assumeTrue
import org.junit.Test
import java.io.File

/**
 * Measures how long Kotlin needs to read the largest pages. `ALFONSO_PAGES` names the folder with their bytes, which a measurement in
 * rust/phone-bytes writes. Java on a build server is much faster than Android on a cheap phone, so only the pages can be compared with
 * each other.
 */
class MeasureTest {
    @Test
    fun `how long the largest pages take`() {
        val folder = System.getenv("ALFONSO_PAGES")?.let(::File)
        assumeTrue("nothing to measure", folder != null)
        val reader = Reader()
        val pages = folder!!.listFiles().orEmpty().sorted()
        for (round in 1..2) for (page in pages) {
            val bytes = page.readBytes()
            // The later pages of a run say only what is new since the one before, so that has to be read first.
            val before = pages.filter { "run," in it.name && "run," in page.name && it < page }.map { it.readBytes() }
            val times = LongArray(3_000) {
                before.forEach(reader::next)
                val began = System.nanoTime()
                reader.next(bytes)
                System.nanoTime() - began
            }.apply { sort() }
            // In the first round Java still compiles.
            if (round == 2) println("KOTLIN ${page.name.drop(2)}: half under ${times[1_500] / 1_000} µs, 95 of 100 under ${times[2_850] / 1_000} µs")
        }
    }
}

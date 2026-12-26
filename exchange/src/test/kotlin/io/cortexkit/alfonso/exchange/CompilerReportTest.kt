package io.cortexkit.alfonso.exchange

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Compose skips a part of the sheet when it gets the same again. For that every type that one takes has to say truthfully whether it has changed. */
class CompilerReportTest {
    private val report = File(System.getProperty("alfonso.report")!!)

    @Test
    fun `every part can be skipped`() {
        val functions = File(report, "exchange-composables.txt").readText().split(Regex("(?m)^(?=(\\S.*)?\\bfun )")).filter { "fun " in it }
        assertTrue("the report has only ${functions.size} parts", functions.size > 8)
        val wrong = functions.mapNotNull { function ->
            val name = function.substringAfter("fun ").substringBefore("(")
            val changing = function.lines().filter { it.trimStart().startsWith("unstable") }
            // One that gives a value back can't be skipped, because its caller needs the value.
            val isPart = function.startsWith("restartable")
            if (!isPart || changing.isEmpty() && "skippable" in function.substringBefore("fun ")) null else "$name ${changing.joinToString { it.trim() }}"
        }
        assertEquals("", wrong.joinToString("\n"))
    }
}

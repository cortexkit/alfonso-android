package io.cortexkit.alfonso.money

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class CompilerReportTest {
    @Test
    fun `the same page can be skipped`() {
        val report = File(System.getProperty("alfonso.report"), "money-composables.txt").readText()
        val entries = report.split(Regex("(?m)^(?=(\\S.*)?\\bfun )")).filter { it.startsWith("restartable") }
        assertTrue("screen functions are absent from the report", entries.size >= 12)
        val unskippable = entries.filter { entry ->
            "skippable" !in entry.substringBefore("fun ") || entry.lines().any { it.trimStart().startsWith("unstable") }
        }
        assertEquals("", unskippable.joinToString("\n"))
    }
}

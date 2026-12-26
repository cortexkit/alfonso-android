package io.cortexkit.alfonso.hiring

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class CompilerReportTest {
    @Test
    fun `unchanged hiring pages can be skipped`() {
        val directory = File(System.getProperty("alfonso.report")!!)
        val report = File(directory, "hiring-composables.txt").readText()
        val functions = report.split(Regex("(?m)^(?=(\\S.*)?\\bfun )")).map(String::trimStart).filter { "fun " in it }
        val parts = functions.filter { it.startsWith("restartable") }
        assertTrue("The report must include hiring pages and rows: ${functions.map { it.lineSequence().first() }}", parts.size >= 8)
        val wrong = parts.filter { part -> "skippable" !in part.substringBefore("fun ") || part.lines().any { it.trimStart().startsWith("unstable") } }
        assertEquals("", wrong.joinToString("\n"))
    }
}

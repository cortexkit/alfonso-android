package io.cortexkit.alfonso.permissions

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The same as in `ui/`: each function here is skipped when it gets the same again, as far as the compiler can say it. */
class CompilerReportTest {
    private val report = File(System.getProperty("alfonso.report")!!)

    @Test
    fun `every piece can be skipped`() {
        val functions = File(report, "permissions-composables.txt").readText().split(Regex("(?m)^(?=(\\S.*)?\\bfun )")).filter { "fun " in it }
        assertTrue("the report has only ${functions.size} parts", functions.size > 15)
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

package io.cortexkit.alfonso.sheets

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.io.File
import java.util.concurrent.TimeUnit

/**
 * A computer believes "it was the person" because of a promise of this app. So no module can say it, except through a signature that
 * Android's key store has given. Here the Kotlin compiler itself says so about code that tries.
 */
class NobodySaysVerifiedTest {
    @get:Rule val folder = TemporaryFolder()

    private val start = """
        import io.cortexkit.alfonso.bridge.*
        import io.cortexkit.alfonso.bridge.approval.*
        import io.cortexkit.alfonso.host.Answer as PhoneAnswer
    """.trimIndent().lines()

    /** What a module like this one may do. */
    private val allowed = listOf(
        "fun a(sheet: Sheet.CheckPerson) = sheet.open { it?.let(sheet::confirmed) }",
        "fun b(sheet: PersonSheet) = sheet.notPossible(NoCheck.Other)",
        "fun c(sheet: PromptSheet) = sheet.cancelled()",
    )

    private val forbidden = listOf(
        "fun d() = PhoneAnswer.PersonVerified()",
        "fun e(sheet: PersonSheet) = sheet.key",
        "fun f() = PromptKey({}, {}, {})",
        "fun g(command: Kind.Answer) = command",
        "fun h(answer: io.cortexkit.alfonso.bridge.Answer) = answer",
        "fun i(answer: PhoneAnswer) = answer.forCheck()",
        "class J : PersonSheet() { override val number = 1L }",
    )

    @Test
    fun `no other module can make a verified`() {
        val (works, said) = compile(allowed)
        assertTrue("the rest of this test would show nothing: $said", works)

        val (alsoWorks, errors) = compile(allowed + forbidden)
        assertTrue(!alsoWorks)
        val wrong = Regex("""Try\.kt:(\d+):\d+: error: (.*)""").findAll(errors).map { it.groupValues[1].toInt() - start.size - 1 to it.groupValues[2] }.toList()
        assertEquals(errors, forbidden, wrong.map { (allowed + forbidden)[it.first] }.distinct())
        // The last one is no question of what it may see: nobody else can add a kind of sheet at all.
        val forAnotherReason = forbidden.dropLast(1).filterNot { line ->
            wrong.any { (at, reason) -> (allowed + forbidden)[at] == line && "internal" in reason }
        }
        assertEquals(errors, emptyList<String>(), forAnotherReason)
    }

    private fun compile(lines: List<String>): Pair<Boolean, String> {
        val file = File(folder.root, "Try.kt").apply { writeText((start + lines).joinToString("\n")) }
        val said = File(folder.root, "said.txt")
        val process = ProcessBuilder(
            File(System.getProperty("java.home"), "bin/java").path, "-cp", System.getProperty("alfonso.compiler"),
            "org.jetbrains.kotlin.cli.jvm.K2JVMCompiler", "-no-stdlib", "-no-reflect", "-cp", System.getProperty("java.class.path"),
            "-d", File(folder.root, "out").path, file.path,
        ).redirectErrorStream(true).redirectOutput(said).start()
        assertTrue("the compiler hangs", process.waitFor(3, TimeUnit.MINUTES))
        return (process.exitValue() == 0) to said.readText()
    }
}

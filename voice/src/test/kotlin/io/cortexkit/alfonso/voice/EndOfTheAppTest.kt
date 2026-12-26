package io.cortexkit.alfonso.voice

import java.io.File
import java.util.concurrent.TimeUnit
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** Ends a real process in the middle of a recording. What only stood in its memory is gone then. */
class EndOfTheAppTest {
    @get:Rule val folder = TemporaryFolder()

    @Test
    fun theFileOfAnEndedProcessCanBeReadUpToTheLastTenthOfASecond() {
        // The first two are the header of the empty file and the first sound without its header.
        for (writes in listOf(1, 2, 3, 40, 41)) {
            val file = File(folder.root, "ended-$writes")
            val said = File(folder.root, "said-$writes")
            val places = listOf(EndedProcess::class.java, Recorder::class.java, Unit::class.java, org.junit.Assert::class.java)
                .map { File(it.protectionDomain!!.codeSource.location.toURI()).path }.distinct()
            val process = ProcessBuilder(
                File(System.getProperty("java.home"), "bin/java").path, "-cp", places.joinToString(File.pathSeparator),
                EndedProcess::class.java.name, file.path, said.path, "$writes",
            ).redirectErrorStream(true).redirectOutput(File(folder.root, "output-$writes")).start()
            assertTrue(process.waitFor(60, TimeUnit.SECONDS))

            assertEquals(File(folder.root, "output-$writes").readText(), 9, process.exitValue())
            for (there in listOf(samplesIn(file), samplesNamedIn(file))) {
                val missing = said.readText().toLong() - there
                assertTrue("$missing samples are missing after $writes writes", missing in 0..1_600)
            }
        }
    }
}

/** Records, and ends without any cleaning up after some writes, as when Android ends an app. */
internal object EndedProcess {
    @JvmStatic
    fun main(args: Array<String>) {
        val phone = MadeUpPhone(File(args[0]))
        var writes = 0
        phone.storage.afterWrite = {
            if (++writes == args[2].toInt()) {
                File(args[1]).writeText("${phone.microphone.said.get()}")
                Runtime.getRuntime().halt(9)
            }
        }
        phone.recorder.start(phone.file, Heard())
        phone.goOn()
    }
}

package io.cortexkit.alfonso.words

import java.nio.file.Files
import java.nio.file.Path
import org.junit.Assert.assertEquals
import org.junit.Test

/** Finds where the app turns its own resource text into a filling, without setting up a page for the test. */
class OwnFillingsTest {
    @Test
    fun `only known app word fillings remain outside independent sentence parts`() {
        val xml = Path.of(System.getProperty("alfonso.sentences"))
        val sources = xml.parent.parent.parent.resolve("kotlin")
        val found = Files.walk(sources).use { paths ->
            paths.filter { it.toString().endsWith(".kt") }.sorted().toList()
                .flatMap { violations(it.fileName.toString(), Files.readString(it), Finished.all) }.sorted()
        }
        val (debt, forbidden) = found.partition { it.startsWith("lowercase fragment |") || it.startsWith("app words |") }
        assertEquals("Use a name helper instead of inserting a stand-in from the resources", emptyList<String>(), forbidden)
        val expected = checkNotNull(javaClass.getResourceAsStream("/own-fillings.txt"))
            .bufferedReader().useLines { lines -> lines.filter { it.isNotBlank() && !it.startsWith('#') }.sorted().toList() }
        // Compare both ways, including occurrences of the same expression. Remove entries when their use is fixed.
        val old = expected.groupingBy { it }.eachCount()
        val new = debt.groupingBy { it }.eachCount()
        val report = (old.keys + new.keys).sorted().flatMap { key ->
            val difference = new.getOrDefault(key, 0) - old.getOrDefault(key, 0)
            List(kotlin.math.abs(difference)) { if (difference > 0) "+ $key" else "- $key" }
        }.joinToString("\n")
        assertEquals("Remove stale entries; write a complete sentence for new app words.\n$report", "", report)
    }

    @Test
    fun `a whole sentence colon and middle dots do not join the grammar across a filling`() {
        val forms = mapOf<Pair<String, String?>, String>(
            ("reason" to null) to "disk full", ("normal" to null) to "Couldn't use %1\$s", ("annotated" to null) to "Stopped: %1\$s",
            ("parts" to null) to "%1\$s · %2\$s", ("name_alone" to null) to "%1\$s", ("person" to null) to "Unnamed Fonso",
        )
        fun check(text: String) = violations("Example.kt", text, forms)
        assertEquals(emptyList<String>(), check("say(R.string.annotated, words(R.string.reason))"))
        assertEquals(emptyList<String>(), check("say(R.string.parts, words(R.string.reason), Filling.Words(sentence))"))
        assertEquals(emptyList<String>(), check("say(R.string.name_alone, Filling.Words(sentence))"))
        assertEquals(emptyList<String>(), check("say(R.string.reason) // A lowercase label on its own"))
        assertEquals(1, check("say(R.string.normal, words(R.string.reason))").size)
        assertEquals(1, check("val part = words(R.string.reason); say(R.string.normal, part)").size)
        assertEquals(1, check("say(R.string.person)").size)
        assertEquals(1, check("say(R.string.normal, computer.first())").size)
        assertEquals(emptyList<String>(), check("val first = list.first()"))
        assertEquals(emptyList<String>(), check("fun Moment.words(clock: Clock) = say(R.string.reason)"))
    }

    private fun violations(file: String, source: String, forms: Map<Pair<String, String?>, String>): List<String> {
        val patterns = forms.entries.groupBy({ it.key.first }, { it.value })
        val unnamed = patterns.filterValues { versions -> versions.all { it.startsWith("Unnamed ") } }.keys
        val tokens = kotlinTokens(source)
        val result = mutableListOf<String>()
        val open = mutableListOf<Call>()
        for ((at, token) in tokens.withIndex()) {
            when (token) {
                "(", "[", "{" -> open.add(Call(token, if (token == "(") at - 1 else -1, at + 1))
                ")", "]", "}" -> {
                    val call = open.removeLastOrNull() ?: continue
                    if (call.opening == "(" && makesWords(tokens, call.name)) {
                        val scope = open.lastOrNull { it.name >= 0 && tokens[it.name] in consumers }
                        val pattern = scope?.let { resource(tokens, it.start) }
                        val filling = resource(tokens, call.start)
                        val written = if (pattern == null) null else patterns[pattern]
                        // A lowercase caption on its own is not a fragment: only insertions with shared grammar are counted here.
                        val slot = scope?.slot
                        if (written == null || slot == null || !written.all { independent(it, slot) }) {
                            val expression = tokens.subList(call.name, at + 1).joinToString("")
                            val kind = if (filling != null && patterns[filling]?.any { it.firstOrNull()?.isLowerCase() == true } == true) "lowercase fragment" else "app words"
                            result += "$kind | $file | ${pattern ?: "no direct sentence"} | $expression"
                        }
                    }
                }
                "," -> open.lastOrNull()?.let { ++it.slot }
            }
            if (token == "R" && resource(tokens, at) in unnamed && file != "Sentence.kt") {
                result += "name resource outside its factory | $file | ${resource(tokens, at)}"
            }
            if (file != "Names.kt" && tokens.getOrNull(at + 1) == "(" && tokens.subList(maxOf(0, at - 2), at + 1) == listOf("Filling", ".", "Name") &&
                tokens.subList(at + 2, minOf(at + 7, tokens.size)) == listOf("Filling", ".", "Name", ".", "Unnamed")) {
                result += "unnamed value outside its factory | $file"
            }
            val noArguments = tokens.getOrNull(at + 1) == "(" && tokens.getOrNull(at + 2) == ")"
            val calledOnValue = tokens.getOrNull(at - 1) == "."
            val firstInSentence = token == "first" && open.any { it.name >= 0 && tokens[it.name] in consumers }
            if (token in oldFonso || (token == "inside" || firstInSentence) && calledOnValue && noArguments) {
                result += "retired name helper | $file | $token"
            }
        }
        return result
    }

    private data class Call(val opening: String, val name: Int, val start: Int, var slot: Int = 0)

    private fun makesWords(tokens: List<String>, at: Int): Boolean = at >= 0 && (
        tokens[at] == "words" && tokens.getOrNull(at - 1) !in setOf("fun", ".") ||
            tokens[at] == "Words" && tokens.getOrNull(at - 1) == "." && tokens.getOrNull(at - 2) == "Filling"
        )

    private fun resource(tokens: List<String>, at: Int): String? = tokens.getOrNull(at + 4)?.takeIf {
        tokens[at] == "R" && tokens[at + 1] == "." && tokens[at + 2] in setOf("string", "plurals") && tokens[at + 3] == "."
    }

    private fun independent(pattern: String, slot: Int): Boolean {
        val place = "%$slot\$s"
        val sections = pattern.split('·')
        val occurrences = pattern.windowed(place.length).count { it == place }
        return occurrences > 0 && occurrences == sections.count { section ->
            section.trim() == place || section.substringAfter(':', "").trim() == place
        }
    }

    private fun kotlinTokens(source: String): List<String> = lexical.findAll(source).mapNotNull { match ->
        match.value.takeUnless { it.startsWith("//") || it.startsWith("/*") }
    }.toList()

    private companion object {
        val oldFonso = setOf("theFonso", "theFonsoFirst", "aFonso", "aFonsoFirst")
        val consumers = setOf("say", "count", "words")
        val lexical = Regex("//[^\n]*|/\\*[\\s\\S]*?\\*/|\"\"\"[\\s\\S]*?\"\"\"|\"(?:\\\\.|[^\"\\\\])*\"|'(?:\\\\.|[^'\\\\])*'|[A-Za-z_][A-Za-z_0-9]*|[^\\s]")
    }
}

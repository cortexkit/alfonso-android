package io.cortexkit.alfonso.page

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

private const val HOST = "0123456789abcdef0123456789abcdef.invalid"

/**
 * The cases that the core has to pass, too (rust/phone-documents/fixtures/page-paths.json; the file here is a copy).
 * They go through the whole answer to a request, and not only through the reading of its path.
 */
class PagePathCasesTest {
    @Suppress("UNCHECKED_CAST")
    private val all = SmallJson(javaClass.getResource("/page-paths.json")!!.readText()).read() as Map<String, List<Map<String, Any?>>>

    @Test
    @Suppress("UNCHECKED_CAST")
    fun eachRequestMeansTheSameFileAsInTheCore() {
        val cases = all.getValue("cases")
        assertEquals("every case is read", 109, cases.size)
        for (case in cases) {
            val files = (case["files"] as Map<String, Int>).map { (path, number) -> PageFile(number.toLong(), path, "text/css") }
            val rules = PageRules(files, files.first().number, network = true, fully = false, WebViewKind(keptApart = true, version = 140), HOST)
            val answer = rules.answer("GET", "http://$HOST${case["request"]}")
            assertEquals("${case["request"]}: ${case["why"]}", (case["number"] as Int?)?.toLong(), (answer as? Answer.OfThePage)?.number)
            if (case["number"] == null) assertEquals("the empty answer, and never the web", Answer.NotThere, answer)
        }
    }

    /** Such a path never gets here, because the core refuses its whole page. If it did, no request could mean it. */
    @Test
    fun noRequestReachesAPathThatAListMustNotHave() {
        val refused = all.getValue("refused")
        assertEquals("every case is read", 21, refused.size)
        for (case in refused) assertNull("${case["path"]}: ${case["why"]}", PagePath.name(PagePath.path(case["path"] as String)))
    }
}

/** Reads what the file above needs. Android's own reader isn't there in tests without a phone. */
private class SmallJson(private val text: String) {
    private var at = 0

    fun read(): Any? {
        space()
        return when (text[at]) {
            '{' -> buildMap { list('}') { val name = read() as String; space(); expect(':'); put(name, read()) } }
            '[' -> buildList { list(']') { add(read()) } }
            '"' -> words()
            'n' -> null.also { at += 4 }
            else -> Regex("-?\\d+").matchAt(text, at)!!.value.also { at += it.length }.toInt()
        }
    }

    private fun list(end: Char, one: () -> Unit) {
        at++
        space()
        while (text[at] != end) {
            one()
            space()
            if (text[at] == ',') at++
            space()
        }
        at++
    }

    private fun words() = buildString {
        expect('"')
        while (text[at] != '"') {
            val sign = text[at++]
            append(
                if (sign != '\\') sign else when (val next = text[at++]) {
                    'n' -> '\n'
                    't' -> '\t'
                    'r' -> '\r'
                    'b' -> '\b'
                    'f' -> '\u000C'
                    'u' -> text.substring(at, at + 4).toInt(16).toChar().also { at += 4 }
                    else -> next
                },
            )
        }
        at++
    }

    private fun space() {
        while (text[at].isWhitespace()) at++
    }

    private fun expect(sign: Char) = check(text[at++] == sign) { "expected $sign at ${at - 1}" }
}

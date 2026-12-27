package io.cortexkit.alfonso.words

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue

/** Collects sentences in a readable form for a person, checks each one and remembers which forms were said. */
class FourthSupport {
    val lines = mutableListOf<String>()
    private val forms = HashSet<Pair<String, String?>>()

    fun show(label: String, sentence: Sentence?): String {
        val text = sentence?.let(::sayChecked) ?: "(no words)"
        lines += "$label: $text"
        return text
    }

    fun showEach(label: String, sentences: List<Sentence>) {
        sentences.forEachIndexed { index, sentence -> show("$label [$index]", sentence) }
        if (sentences.isEmpty()) lines += "$label: (none)"
    }

    fun showLine(label: String, line: Line?) {
        forLine(line)
        lines += "$label: ${Finished.text(line) ?: "(no words)"}"
    }

    fun showLines(label: String, lines: List<Line>) {
        lines.forEach { forLine(it) }
        val joined = lines.joinToString(" | ") { Finished.text(it).orEmpty() }
        val out = if (lines.isEmpty()) "(none)" else joined
        this.lines += "$label: $out"
    }

    fun showTimed(label: String, sampleNow: Long, block: (Long) -> Timed?) {
        var now = sampleNow
        repeat(3) {
            val timed = block(now) ?: return@repeat
            val text = show(label, timed.words)
            val changesAt = timed.changesAt ?: return
            assertTrue("change is over already: $text", changesAt > now)
            assertEquals(
                "it changes earlier than $changesAt: $text",
                sayChecked(block(changesAt - 1)!!.words),
                sayChecked(timed.words),
            )
            assertNotEquals(
                "nothing changes at $changesAt: $text",
                sayChecked(timed.words),
                sayChecked(block(changesAt)!!.words),
            )
            now = changesAt
        }
    }

    fun countPlural(label: String, count: Long, sentence: Sentence): String = show("$label (count=$count)", sentence)

    fun write(name: String, vararg mustHavePrefixes: String) {
        assertTrue("too few lines for $name", lines.size > 30)
        for (prefix in mustHavePrefixes) {
            val needed = Finished.all.keys.filter { it.first.startsWith(prefix) }.toSet()
            val missing = needed - forms
            assertTrue("forms never said for prefix $prefix: $missing", missing.isEmpty())
        }
        Written.file(name, lines)
    }

    private fun forLine(line: Line?) {
        if (line is Line.Ours) sayChecked(line.sentence) else Finished.text(line)
    }

    private fun sayChecked(sentence: Sentence): String {
        takeForms(sentence)
        return Finished.text(sentence)
    }

    private fun takeForms(sentence: Sentence) {
        val quantity = sentence.count?.let { if (it.toInt() == 1) "one" else "other" }
        forms += Finished.keyOf(sentence) to quantity
        sentence.with.forEach(::takeForms)
    }

    private fun takeForms(filling: Filling) {
        when (filling) {
            is Filling.Words -> takeForms(filling.sentence)
            is Filling.Language -> takeForms(filling.fallback)
            is Filling.Pieces -> filling.pieces.forEach(::takeForms)
            is Filling.Listed -> filling.items.forEach(::takeForms)
            is Filling.Span -> takeForms(filling.sentence)
            is Filling.Relative -> takeForms(filling.fallback)
            else -> Unit
        }
    }
}

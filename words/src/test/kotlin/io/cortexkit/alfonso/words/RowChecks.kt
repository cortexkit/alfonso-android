package io.cortexkit.alfonso.words

import kotlin.random.Random
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue

/** What has to be right about each sentence, whichever page has it: the tests that go through everything that the core can give share it. */
abstract class RowChecks(seed: Int) {
    protected val random = Random(seed)
    protected val seen = HashSet<String>()

    /** Everything that isn't as it should be, one for each sentence: whoever changes something sees all of it at once. */
    protected val wrong = LinkedHashMap<String, String>()

    private inline fun looking(at: String, block: () -> Unit) = try {
        block()
    } catch (found: AssertionError) {
        // The line of the test that has asked for the sentence: a sentence that is only a name stands on many pages.
        val by = found.stackTrace.firstOrNull { it.fileName != "RowChecks.kt" && it.fileName != "Finished.kt" && it.className.startsWith("io.cortexkit") }
        wrong.putIfAbsent(at, "$at: ${found.message} (${by?.fileName}:${by?.lineNumber})")
        Unit
    }

    protected fun ours(sentence: Sentence?) = looking(sentence?.let(Finished::keyOf).orEmpty()) {
        if (sentence == null) return@looking
        val text = Finished.text(sentence)
        takeKeys(sentence)
        assertFalse("a small letter at the beginning: $text", SMALL_BEGINNING.containsMatchIn(text))
        assertFalse("a capital letter in the middle: $text", CAPITAL_INSIDE.containsMatchIn(text))
    }

    /** One that always stands behind something else, so it can begin with a small letter. */
    protected fun behind(sentence: Sentence?) = looking(sentence?.let(Finished::keyOf).orEmpty()) {
        if (sentence == null) return@looking
        Finished.text(sentence)
        takeKeys(sentence)
    }

    private fun takeKeys(sentence: Sentence) {
        seen += Finished.keyOf(sentence)
        said(sentence)
        sentence.with.forEach(::takeKeys)
    }

    private fun takeKeys(filling: Filling) {
        if (filling is Filling.Name) filling.unnamed?.let { takeKeys(say(it.resource)) }
        if (filling is Filling.Words) takeKeys(filling.sentence)
        if (filling is Filling.Pieces) filling.pieces.forEach(::takeKeys)
        if (filling is Filling.Listed) filling.items.forEach(::takeKeys)
        if (filling is Filling.Span) takeKeys(filling.sentence)
        if (filling is Filling.Relative) takeKeys(filling.fallback)
    }

    /** Hears of each sentence and of each one inside of it. */
    protected open fun said(sentence: Sentence) {}

    protected fun ours(line: Line?) {
        if (line is Line.Ours) ours(line.sentence)
    }

    protected fun ours(heading: Heading?) {
        ours(heading?.title)
        ours(heading?.text)
    }

    /** Asks at a moment near one of the row, and then at the moment that was named for the change. */
    protected fun ours(timed: (Long) -> Timed?) {
        var now = moment()
        repeat(4) {
            val said = timed(now) ?: return
            ours(said.words)
            val changesAt = said.changesAt ?: return
            looking("the moment of ${Finished.keyOf(said.words)}") {
                assertTrue("a change that is over already", changesAt > now)
                assertEquals("it changes earlier than it says", said.words, timed(changesAt - 1)?.words)
                assertFalse("nothing changes at the moment it names: ${Finished.write(said.words)}", said.words == timed(changesAt)?.words)
            }
            now = changesAt
        }
    }

    /** As with a sentence that has a time in it. Here the title or the text can change. */
    protected fun headed(heading: (Long) -> Heading?) {
        var now = moment()
        repeat(4) {
            val said = heading(now) ?: return
            ours(said)
            val changesAt = said.changesAt ?: return
            val before = heading(changesAt - 1)
            val after = heading(changesAt)
            looking("the moment of ${Finished.keyOf(said.title)}") {
                assertTrue("a change that is over already", changesAt > now)
                assertEquals("it changes earlier than it says", said.title to said.text, before?.title to before?.text)
                assertFalse("nothing changes at the moment it names: ${Finished.text(said)}", said.title == after?.title && said.text == after.text)
            }
            now = changesAt
        }
    }

    protected fun moment() = when (random.nextInt(4)) {
        0 -> 0L
        1 -> random.nextLong()
        else -> 1_798_000_000_000 + random.nextLong(100_000_000_000)
    }

    private companion object {
        /** What stands in place of a name has a form of its own for the beginning of a sentence. */
        val SMALL_BEGINNING = Regex(
            "^(the computer|the Fonso|the room|a Fonso|this Fonso|another Fonso|another computer|another service|its program|its Fonso|a template|" +
                "a computer that|a device that|one of)\\b",
        )
        val CAPITAL_INSIDE = Regex(
            "[a-z,] (The computer|The Fonso|Another Fonso|A Fonso|Another computer|Another service|Its program|One of|You|A computer that|A device that)\\b",
        )
    }
}

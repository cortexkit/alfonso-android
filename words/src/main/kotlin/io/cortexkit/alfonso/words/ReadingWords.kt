package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.words.Tone
import io.cortexkit.alfonso.bridge.words.Undrawn
import java.math.BigDecimal

/** What the app says between the words that a Fonso has written, and what TalkBack says where the eye takes something from a sign or a color. */
object ReadingWords {
    /** Below a piece of code of which only the beginning is there. */
    fun allLines(of: Long): Sentence = say(R.string.written_all_lines, Filling.Amount(BigDecimal(of)))

    /** Below a table of which only the beginning is there. */
    fun allRows(of: Long): Sentence = say(R.string.written_all_rows, Filling.Amount(BigDecimal(of)))

    /** In place of something that this version can't draw. */
    fun notDrawn(what: Undrawn): Sentence = when (what) {
        Undrawn.Picture -> say(R.string.written_no_picture)
        Undrawn.Pictures -> say(R.string.written_no_pictures)
        Undrawn.Map -> say(R.string.written_no_map)
        Undrawn.Chart -> say(R.string.written_no_chart)
    }

    /** What a color means. Null for words that have no color. */
    fun tone(tone: Tone): Sentence? = when (tone) {
        Tone.Neutral -> null
        Tone.Info -> say(R.string.written_says_info)
        Tone.Success -> say(R.string.written_says_success)
        Tone.Warning -> say(R.string.written_says_warning)
        Tone.Danger -> say(R.string.written_says_danger)
        Tone.Muted -> say(R.string.written_says_muted)
    }

    /** The box before an item of a list. */
    fun task(isDone: Boolean): Sentence = say(if (isDone) R.string.written_says_done else R.string.written_says_not_done)

    /** What TalkBack says before a line of a file: "Line 8". */
    fun line(number: Long): Sentence = StepWords.lines(number, number)

    /** The same for one that is new since an earlier version, and for one that is gone since. */
    fun lineIsNew(number: Long?): Sentence = if (number == null) say(R.string.written_line_is_new) else say(R.string.written_line_new, number(number))
    fun lineIsGone(number: Long?): Sentence = if (number == null) say(R.string.written_line_is_gone) else say(R.string.written_line_gone, number(number))

    /** Behind a line of which so many bytes aren't here. Null when all of it is. */
    fun cut(missing: Long): Sentence? = StepWords.cut(missing)
    fun lines(count: Long): Sentence = count(R.plurals.step_lines, count)

    /** The name of an action: opens the link with these words. Null when it has none that can be seen. */
    fun open(words: String): Sentence? = quoted(words)?.let { say(R.string.written_open_named, it) }
}

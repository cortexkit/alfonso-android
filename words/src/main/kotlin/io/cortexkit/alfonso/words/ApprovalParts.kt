package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.approvalwords.Moment
import io.cortexkit.alfonso.bridge.approvalwords.Part
import io.cortexkit.alfonso.bridge.approvalwords.Sentence as SharedSentence
import io.cortexkit.alfonso.bridge.approvalwords.Whose

/** Finds the Fonso's portrait by id without treating the id as display text. */
fun SharedSentence.namedFonso(): String? = parts.firstNotNullOfOrNull { ((it as? Part.Name)?.of as? Whose.Fonso)?.id }

/** One part per input, with spaces, punctuation and amounts exactly as the language table wrote them. */
fun SharedSentence.applicationSentence(moment: (Moment) -> Sentence? = { null }): Sentence =
    say(R.string.name_alone, Filling.Pieces(parts.mapNotNull { part ->
        when (part) {
            is Part.Words -> Filling.Exact(part.text)
            is Part.Name -> part.text.isolatedOr { Filling.Name(it) }
            is Part.Quoted -> part.text.isolatedOr { Filling.Quoted(it) }
            is Part.Plain -> Filling.Plain(part.text)
            is Part.Number -> Filling.LocalNumber(part.number.toULong())
            is Part.Money -> Filling.Exact(part.text)
            is Part.Moment -> moment(part.moment)?.let(Filling::Words)
        }
    }))

private inline fun String.isolatedOr(write: (String) -> Filling): Filling =
    if (startsWith('\u2068') && endsWith('\u2069')) Filling.Exact(this) else write(this)

/** Returns the text and the next refresh time in the same clock domain as the moment. */
fun Moment.words(clock: Clock, now: Long): Timed = when (this) {
    is Moment.Left -> Spans.countdown(until, now, seconds = true) ?: say(R.string.countdown_seconds, number(0)).always()
    is Moment.At -> clock.moment(at, now)
}

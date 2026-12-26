package io.cortexkit.alfonso.ui

// Quotes in a field for a message. A quote is nothing but text, lines with ">" in front, as Markdown has it. Only its look is a card, and all
// that is needed to know where the cards are is in here, without anything of Compose.

/** Lines with ">" in front, from [start] up to [end]. The line breaks around them don't belong to it. */
data class QuoteIn(val start: Int, val end: Int)

/** The quotes in a text, the first one first. It's asked after each letter, so a text without ">" costs next to nothing. */
fun quotesIn(text: CharSequence): List<QuoteIn> {
    if (!text.contains('>')) return emptyList()
    val found = ArrayList<QuoteIn>()
    var line = 0
    while (line < text.length) {
        val start = line
        var end = text.endOfLine(line)
        line = end + 1
        if (text[start] != '>') continue
        while (line < text.length && text[line] == '>') {
            end = text.endOfLine(line)
            line = end + 1
        }
        // Somebody who has typed only the sign hasn't quoted anything yet.
        if ((start until end).any { text[it] != '>' && !text[it].isWhitespace() }) found += QuoteIn(start, end)
    }
    return found
}

private fun CharSequence.endOfLine(from: Int) = indexOf('\n', from).let { if (it < 0) length else it }

/** The words of a quote, without the signs in front. */
fun passageOf(text: CharSequence, quote: QuoteIn): String =
    text.substring(quote.start, quote.end).split('\n').joinToString("\n") { it.removePrefix(">").removePrefix(" ") }

/** What has to stand behind the first [from] characters of a text, so that a quote is at its end and an empty line for the answer below it. */
data class Quoting(val from: Int, val rest: String)

/** Puts a passage behind a text. Null when nothing of the passage can be seen, and when the same one stands there already. */
fun quoting(text: CharSequence, passage: String): Quoting? {
    val words = passage.replace("\r\n", "\n").trim()
    if (words.isEmpty()) return null
    val signs = words.codePointCount(0, words.length)
    val block = (if (signs <= LONGEST) words else words.substring(0, words.offsetByCodePoints(0, LONGEST)) + "…").split('\n').joinToString("\n") { if (it.isBlank()) ">" else "> $it" }
    val there = quotesIn(text)
    if (there.any { text.substring(it.start, it.end) == block }) return null
    var end = text.length
    while (end > 0 && text[end - 1] == '\n') end--
    val between = when {
        end == 0 -> ""
        // The quote before this one keeps an empty line for its own answer.
        there.lastOrNull()?.end == end -> "\n\n\n\n"
        else -> "\n\n"
    }
    return Quoting(end, "$between$block\n\n")
}

private const val LONGEST = 2_000

/**
 * A quote as the field shows it.
 *
 * @property from up to [to] nothing of the text is seen. That's the quote, and of the empty lines around it one line break each, because the card
 *   brings its own distance.
 */
internal data class QuoteCard(val start: Int, val end: Int, val from: Int, val to: Int) {
    val quote get() = QuoteIn(start, end)

    /** What goes when it's taken away: with it one of the empty lines. */
    fun goesUpTo(length: Int) = minOf(to + 1, length)
}

/** @param typing the cursor, while the person is typing a quote there themselves. That one isn't a card before they have left it. */
internal fun cardsIn(text: CharSequence, typing: Int?): List<QuoteCard> {
    val cards = ArrayList<QuoteCard>()
    for (quote in quotesIn(text)) {
        val (start, end) = quote
        if (typing != null && typing in start..end) continue
        // A line break between two things has to be seen, or they would stand in one line.
        val hasEmptyAbove = start >= 2 && text[start - 1] == '\n' && text[start - 2] == '\n' && start - 2 >= (cards.lastOrNull()?.to ?: 0)
        val hasEmptyBelow = end + 1 < text.length && text[end + 1] == '\n'
        cards += QuoteCard(start, end, if (hasEmptyAbove) start - 1 else start, if (hasEmptyBelow) end + 1 else end)
    }
    return cards
}

/** So many characters stand in the place of each card. */
internal const val IN_PLACE = 3

/** Where a place in the text is among what the field shows. */
internal fun List<QuoteCard>.shown(at: Int): Int {
    var moved = at
    for (card in this) {
        if (at < card.to) return if (at > card.from) moved - (at - card.from) else moved
        moved -= card.to - card.from - IN_PLACE
    }
    return moved
}

/** The next place for the cursor that isn't at a card. In front of a card that begins the text it can stand, or nobody could write anything there. */
internal fun List<QuoteCard>.beside(at: Int, isForward: Boolean, length: Int): Int {
    var place = at
    while (true) {
        val card = find { place in it.from..it.to } ?: return place
        if (place == 0) return 0
        place = if (isForward) if (card.to >= length) return length else card.to + 1 else if (card.from == 0) return 0 else card.from - 1
    }
}

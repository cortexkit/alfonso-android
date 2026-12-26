package io.cortexkit.alfonso.written

import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.ListItem
import io.cortexkit.alfonso.bridge.words.Numbered
import io.cortexkit.alfonso.bridge.words.Style
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.bridge.words.Tone
import io.cortexkit.alfonso.bridge.words.Written

// The words as text. It's the same as `phone-words/src/plain.rs` in Rust, and a test holds the two together with all recorded replies.

/** All texts of a block, in the order in which one reads. The place of a text in this list is its number in a `Spot`. */
internal fun Block.texts(): List<StyledText> = ArrayList<StyledText>().also { into(it) }

private fun Block.into(out: MutableList<StyledText>) {
    when (this) {
        is Block.Paragraph -> out += text
        is Block.Heading -> out += text
        is Block.Code -> out += text
        is Block.List -> for (item in items) for (block in item.blocks) block.into(out)
        is Block.Quote -> for (block in blocks) block.into(out)
        is Block.Table -> {
            out += head
            for (row in rows) out += row.cells
        }
        Block.Rule -> {}
        is Block.Callout -> {
            title?.let { out += it }
            for (block in blocks) block.into(out)
        }
        is Block.LinkCard -> {
            out += title
            about?.let { out += it }
        }
        is Block.NotDrawn -> words?.let { out += it }
        is Block.Other -> out += texts
    }
}

/** So many letters in all of its texts. */
internal fun Block.length(): Int = texts().sumOf { it.text.length }

/**
 * A part of a text as somebody would say it: a badge is what stands on it.
 *
 * @param tone what is said behind the words of a badge, or null.
 */
internal fun StyledText.part(from: Int = 0, until: Int = text.length, tone: (Tone) -> String? = { null }): String {
    val end = minOf(until, text.length)
    if (from >= end) return ""
    val badges = styles.mapNotNull { one -> (one.style as? Style.Badge)?.let { one.letters.from.toInt() to it } }.toMap()
    if (badges.isEmpty() && OBJECT !in text) return text.substring(from, end)
    val out = StringBuilder(end - from)
    for (at in from until end) {
        val badge = badges[at]
        when {
            badge != null -> {
                out.append(badge.words)
                tone(badge.tone)?.let { out.append(", ").append(it) }
            }
            text[at] != OBJECT -> out.append(text[at])
        }
    }
    return out.toString()
}

/** @property apart what parts it from the text before. @property mark its bullet or number, with the blanks before it. @property more the address of a card. */
private class Line(var apart: String, var mark: String, val text: StyledText, var more: String? = null)

private fun lines(blocks: List<Block>, deep: Int, out: MutableList<Line>) {
    for ((nth, block) in blocks.withIndex()) {
        val apart = when {
            out.isEmpty() -> ""
            nth == 0 || deep > 0 -> "\n"
            else -> "\n\n"
        }
        lines(block, apart, deep, out)
    }
}

private fun lines(block: Block, apart: String, deep: Int, out: MutableList<Line>) {
    val blanks = "  ".repeat(deep)
    fun put(text: StyledText, apart: String) {
        out += Line(apart, blanks, text)
    }
    when (block) {
        is Block.Paragraph -> put(block.text, apart)
        is Block.Heading -> put(block.text, apart)
        is Block.Code -> put(block.text, apart)
        is Block.List -> for ((nth, item) in block.items.withIndex()) {
            val before = out.size
            lines(item.blocks, deep + 1, out)
            out.getOrNull(before)?.let {
                it.apart = if (nth == 0) apart else "\n"
                it.mark = blanks + mark(block.start, nth, item)
            }
        }
        is Block.Quote -> {
            val before = out.size
            lines(block.blocks, deep, out)
            out.getOrNull(before)?.apart = apart
        }
        is Block.Callout -> {
            val before = out.size
            block.title?.let { put(it, apart) }
            lines(block.blocks, deep, out)
            out.getOrNull(before)?.apart = apart
        }
        is Block.Table -> for ((nth, cells) in (listOf(block.head) + block.rows.map { it.cells }).withIndex()) {
            for ((place, cell) in cells.withIndex()) out += Line(if (place > 0) "\t" else if (nth > 0) "\n" else apart, "", cell)
        }
        is Block.LinkCard -> {
            put(block.title, apart)
            block.about?.let { put(it, "\n") }
            out.last().more = block.address
        }
        is Block.NotDrawn -> block.words?.let { put(it, apart) }
        is Block.Other -> for ((nth, text) in block.texts.withIndex()) put(text, if (nth == 0) apart else "\n")
        Block.Rule -> {}
    }
}

private fun mark(start: Long?, nth: Int, item: ListItem) = when {
    item.task == true -> "\u2611 "
    item.task == false -> "\u2610 "
    start != null -> "${start + nth}. "
    else -> "\u2022 "
}

/** All words of a text as they're seen, for a place that has room only for a few lines of them. */
fun plainWords(words: Written): String = plain(words.blocks.map { it.block })

/** All words of these blocks, for copying them whole: lists with their signs, the cells of a table with tabs between them. */
internal fun plain(blocks: List<Block>): String {
    val all = ArrayList<Line>()
    lines(blocks, 0, all)
    return buildString {
        for (line in all) {
            append(line.apart).append(line.mark).append(line.text.part())
            line.more?.let { append('\n').append(it) }
        }
    }
}

/** The words between two places. The first piece has no bullet, because its beginning can be anywhere in its line. */
internal fun marked(blocks: List<Numbered>, from: Spot, to: Spot): String {
    val out = StringBuilder()
    var isFirst = true
    for (its in blocks) {
        if (its.number < from.block || its.number > to.block) continue
        val all = ArrayList<Line>()
        lines(its.block, "\n\n", 0, all)
        for ((nth, line) in all.withIndex()) {
            val isFrom = its.number == from.block && nth == from.text
            val isTo = its.number == to.block && nth == to.text
            if (its.number == from.block && nth < from.text || its.number == to.block && nth > to.text) continue
            val start = if (isFrom) from.letter else 0
            val end = if (isTo) to.letter else Int.MAX_VALUE
            if (start >= end) continue
            if (!isFirst) out.append(line.apart).append(line.mark)
            isFirst = false
            out.append(line.text.part(start, end))
        }
    }
    return out.toString()
}

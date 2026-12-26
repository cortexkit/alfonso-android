package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.bytes.BadBytes
import io.cortexkit.alfonso.bridge.words.Adds
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.Change
import io.cortexkit.alfonso.bridge.words.Numbered
import io.cortexkit.alfonso.bridge.words.Styled
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.bridge.words.Written

/**
 * The words of a reply after these steps. What a step means is said in Rust, by `phone_words::apply`. This does the same, away from the
 * main thread, and a test compares its results with those of Rust.
 *
 * **A block in which nothing is new is the same object as before,** so a screen finds what to draw without comparing words.
 */
internal fun writtenAfter(before: Written, changes: List<Change>): Written {
    if (changes.isEmpty()) return before
    val blocks = ArrayList(before.blocks)
    var of = before.of

    // Nearly always it's the last one.
    fun placeOf(number: Long): Int =
        if (blocks.lastOrNull()?.number == number) blocks.lastIndex else blocks.binarySearchBy(number) { it.number }.also { if (it < 0) leadsNowhere() }

    fun at(number: Long, way: List<Long>, does: AtTheEnd) {
        val place = placeOf(number)
        blocks[place] = Numbered(number, blocks[place].block.after(way, does))
    }
    for (change in changes) {
        when (change) {
            is Change.Cut -> blocks.subList(placeOf(change.from), blocks.size).clear()
            is Change.Put -> {
                if (blocks.isNotEmpty() && blocks.last().number >= change.block.number) leadsNowhere()
                blocks += change.block
            }
            is Change.Replace -> blocks[placeOf(change.block.number)] = change.block
            is Change.Words -> at(change.block, change.within, AtTheEnd { it.withText { text -> text.goesOn(change) } })
            is Change.Styles -> at(change.block, change.within, AtTheEnd { it.withText { text -> text.copy(styles = change.styles) } })
            is Change.Adds -> at(change.block, change.within, AtTheEnd({ it.goesOn(change) }) { it.goesOn(change) })
            is Change.Long -> at(
                change.block, change.within,
                AtTheEnd {
                    when (it) {
                        is Block.Code -> it.copy(of = change.of)
                        is Block.Table -> it.copy(of = change.of)
                        else -> leadsNowhere()
                    }
                },
            )
            is Change.More -> of = change.of
        }
    }
    return Written(blocks, of)
}

private fun leadsNowhere(): Nothing = throw BadBytes("a step in some words that leads nowhere")

/** What happens at the end of a way through a block: to the block there, or to the blocks of an item. */
private class AtTheEnd(val toBlock: (Block) -> Block, val toBlocks: (List<Block>) -> List<Block>) {
    constructor(toBlock: (Block) -> Block) : this(toBlock, { leadsNowhere() })
}

private fun Block.after(way: List<Long>, does: AtTheEnd): Block = when {
    way.isEmpty() -> does.toBlock(this)
    this is Block.List -> copy(items = items.with(way.first()) { it.copy(blocks = it.blocks.after(way.drop(1), does)) })
    this is Block.Quote -> Block.Quote(blocks.after(way, does))
    this is Block.Callout -> copy(blocks = blocks.after(way, does))
    else -> leadsNowhere()
}

/** The block with these styles over the text at the end of the way. The same block when the way leads to no text: colors are nothing that a page can fail of. */
internal fun Block.withStyles(way: List<Long>, styles: List<Styled>): Block =
    try {
        after(way, AtTheEnd { it.withText { text -> text.copy(styles = styles) } })
    } catch (_: BadBytes) {
        this
    }

private fun List<Block>.after(way: List<Long>, does: AtTheEnd): List<Block> =
    if (way.isEmpty()) does.toBlocks(this) else with(way.first()) { it.after(way.drop(1), does) }

private fun <T> List<T>.with(place: Long, change: (T) -> T): List<T> {
    if (place >= size) leadsNowhere()
    return ArrayList(this).also { it[place.toInt()] = change(it[place.toInt()]) }
}

private fun Block.withText(change: (StyledText) -> StyledText): Block = when (this) {
    is Block.Paragraph -> Block.Paragraph(change(text))
    is Block.Heading -> copy(text = change(text))
    is Block.Code -> copy(text = change(text))
    else -> leadsNowhere()
}

private fun StyledText.goesOn(step: Change.Words): StyledText {
    if (step.from > text.length) leadsNowhere()
    val from = step.from.toInt()
    // A character outside of the first 65,536 takes two units of UTF-16, and a step never begins between them.
    if (from in 1 until text.length && text[from - 1].isHighSurrogate() && text[from].isLowSurrogate()) leadsNowhere()
    val over = styles.filter { it.letters.until < step.from } + step.styles
    return StyledText(text.substring(0, from) + step.words, over.sortedWith(OUTER_FIRST))
}

private val OUTER_FIRST = compareBy<Styled> { it.letters.from }.thenByDescending { it.letters.until }

private fun Block.goesOn(step: Change.Adds): Block {
    val adds = step.adds
    return when {
        this is Block.Quote && adds is Adds.Blocks -> Block.Quote(blocks.goesOn(step.keeps, adds.blocks))
        this is Block.Callout && adds is Adds.Blocks -> copy(blocks = blocks.goesOn(step.keeps, adds.blocks))
        this is Block.List && adds is Adds.Items -> copy(items = items.goesOn(step.keeps, adds.items))
        this is Block.Table && adds is Adds.Rows -> copy(rows = rows.goesOn(step.keeps, adds.rows))
        else -> leadsNowhere()
    }
}

private fun List<Block>.goesOn(step: Change.Adds): List<Block> = goesOn(step.keeps, (step.adds as? Adds.Blocks ?: leadsNowhere()).blocks)

private fun <T> List<T>.goesOn(keeps: Long, new: List<T>): List<T> {
    if (keeps > size) leadsNowhere()
    return subList(0, keeps.toInt()) + new
}

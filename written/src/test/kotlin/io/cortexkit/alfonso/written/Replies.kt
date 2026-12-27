package io.cortexkit.alfonso.written

import io.cortexkit.alfonso.bridge.Span
import io.cortexkit.alfonso.bridge.words.Align
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.Ink
import io.cortexkit.alfonso.bridge.words.ListItem
import io.cortexkit.alfonso.bridge.words.Misled
import io.cortexkit.alfonso.bridge.words.Named
import io.cortexkit.alfonso.bridge.words.Numbered
import io.cortexkit.alfonso.bridge.words.Style
import io.cortexkit.alfonso.bridge.words.Styled
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.bridge.words.TableRow
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.bridge.words.Tone
import io.cortexkit.alfonso.bridge.words.Undrawn
import io.cortexkit.alfonso.bridge.words.Written
import org.json.JSONArray
import org.json.JSONObject

/**
 * The recorded replies as the reader in Rust has made them. `rust/phone-words/tests/behaviour/for_kotlin.rs` writes the file, and a test there compares it.
 *
 * @property plain all of its words as Rust gives them for copying.
 * @property marked what Rust copies between two places.
 * @property growing the same text from its first to its last word. A block in which nothing is new is the same object as before, as the bridge has it.
 */
internal class Reply(val name: String, val words: Written, val plain: String, val marked: List<Triple<Spot, Spot, String>>, val growing: List<Written>)

internal object Replies {
    val all: List<Reply> by lazy {
        val text = checkNotNull(javaClass.getResourceAsStream("/replies.json")).use { it.readBytes().decodeToString() }
        JSONArray(text).each { reply(it as JSONObject) }
    }

    operator fun get(name: String): Reply = all.first { it.name == name }

    private fun <T> JSONArray.each(does: (Any) -> T): List<T> = List(length()) { does(get(it)) }
    private fun JSONArray.list(at: Int) = getJSONArray(at)
    private fun JSONArray.number(at: Int): Long? = if (isNull(at)) null else getLong(at)

    private fun reply(its: JSONObject): Reply {
        fun spot(at: JSONArray) = Spot(at.getLong(0), at.getInt(1), at.getInt(2))
        val growing = its.optJSONObject("growing")?.let { growing ->
            val blocks = growing.getJSONArray("blocks").each { numbered(it as JSONArray) }
            growing.getJSONArray("states").each { state -> Written((state as JSONArray).each { blocks[it as Int] }, null) }
        }
        return Reply(
            its.getString("name"), Written(its.getJSONArray("blocks").each { numbered(it as JSONArray) }, if (its.isNull("of")) null else its.getLong("of")), its.getString("plain"),
            its.getJSONArray("marked").each { one -> (one as JSONArray).let { Triple(spot(it.list(0)), spot(it.list(1)), it.getString(2)) } }, growing.orEmpty(),
        )
    }

    private fun numbered(its: JSONArray) = Numbered(its.getLong(0), block(its.list(1)))
    private fun blocks(its: JSONArray) = its.each { block(it as JSONArray) }
    private fun texts(its: JSONArray) = its.each { text(it as JSONArray) }
    private fun textOrNull(its: JSONArray, at: Int) = if (its.isNull(at)) null else text(its.list(at))

    private fun block(its: JSONArray): Block = when (val kind = its.getString(0)) {
        "Paragraph" -> Block.Paragraph(text(its.list(1)))
        "Heading" -> Block.Heading(its.getLong(1), text(its.list(2)))
        "Code" -> Block.Code(its.getString(1), text(its.list(2)), its.number(3))
        "List" -> Block.List(its.number(1), its.list(2).each { one -> (one as JSONArray).let { ListItem(if (it.isNull(0)) null else it.getBoolean(0), blocks(it.list(1))) } })
        "Quote" -> Block.Quote(blocks(its.list(1)))
        "Table" -> Block.Table(its.list(1).each { Align.valueOf(it as String) }, texts(its.list(2)), its.list(3).each { TableRow(texts(it as JSONArray)) }, its.number(4))
        "Rule" -> Block.Rule
        "Callout" -> Block.Callout(Tone.valueOf(its.getString(1)), textOrNull(its, 2), blocks(its.list(3)))
        "LinkCard" -> Block.LinkCard(its.getString(1), its.getString(2), text(its.list(3)), textOrNull(its, 4), misledOrNull(its, 5))
        "NotDrawn" -> Block.NotDrawn(Undrawn.valueOf(its.getString(1)), textOrNull(its, 2))
        "Other" -> Block.Other(texts(its.list(1)))
        else -> error(kind)
    }

    private fun text(its: JSONArray) = StyledText(its.getString(0), its.list(1).each { one -> (one as JSONArray).let { Styled(Span(it.getLong(0), it.getLong(1)), style(it)) } })

    private fun style(its: JSONArray): Style = when (val kind = its.getString(2)) {
        "Strong" -> Style.Strong
        "Emphasis" -> Style.Emphasis
        "Strikethrough" -> Style.Strikethrough
        "Code" -> Style.Code
        "Link" -> Style.Link(target(its.list(3)), its.getBoolean(4))
        "Mention" -> Style.Mention(Named.Fonso(its.getString(3)))
        "You" -> Style.Mention(Named.You)
        "Everybody" -> Style.Mention(Named.Everybody)
        "Badge" -> Style.Badge(its.getString(3), Tone.valueOf(its.getString(4)))
        "Toned" -> Style.Toned(Tone.valueOf(its.getString(3)))
        "ToolOutput" -> Style.ToolOutput
        "Source" -> Style.Source
        "Ink" -> Style.Ink(Ink.valueOf(its.getString(3)))
        else -> error(kind)
    }

    private fun target(its: JSONArray): Target = when (its.getString(0)) {
        "Web" -> Target.Web(its.getString(1), misledOrNull(its, 2))
        "File" -> Target.File(its.getString(1), its.number(2))
        "Artifact" -> Target.Artifact(its.getString(1), null)
        "Question" -> Target.Question(its.getString(1))
        else -> Target.Nothing
    }

    private fun misledOrNull(its: JSONArray, at: Int): Misled? =
        if (its.isNull(at)) null else its.list(at).let { Misled(it.getString(0), it.getString(1), it.getString(2)) }
}

// Texts that a test makes itself, for what no reply has.

internal fun styled(text: String, vararg styles: Pair<IntRange, Style>) =
    StyledText(text, styles.map { (at, style) -> Styled(Span(at.first.toLong(), at.last + 1L), style) })

/** The same words with this style over each place at which [words] stand. */
internal fun StyledText.with(words: String, style: Style): StyledText {
    val at = text.indexOf(words)
    check(at >= 0) { words }
    val all = styles + Styled(Span(at.toLong(), (at + words.length).toLong()), style)
    return copy(styles = all.sortedWith(compareBy<Styled> { it.letters.from }.thenByDescending { it.letters.until }))
}

internal fun said(text: String) = Block.Paragraph(StyledText(text, emptyList()))
internal fun written(vararg blocks: Block) = Written(blocks.mapIndexed { at, block -> Numbered(at + 1L, block) }, null)

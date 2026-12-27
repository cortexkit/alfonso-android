// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InWordsAdds as FlatInWordsAdds
import io.cortexkit.alfonso.bridge.flat.InWordsAddsVariant as FlatInWordsAddsVariant
import io.cortexkit.alfonso.bridge.flat.InWordsBlock as FlatInWordsBlock
import io.cortexkit.alfonso.bridge.flat.InWordsBlockVariant as FlatInWordsBlockVariant
import io.cortexkit.alfonso.bridge.flat.InWordsChange as FlatInWordsChange
import io.cortexkit.alfonso.bridge.flat.InWordsChangeVariant as FlatInWordsChangeVariant
import io.cortexkit.alfonso.bridge.flat.InWordsListItem as FlatInWordsListItem
import io.cortexkit.alfonso.bridge.flat.InWordsMisled as FlatInWordsMisled
import io.cortexkit.alfonso.bridge.flat.InWordsNamed as FlatInWordsNamed
import io.cortexkit.alfonso.bridge.flat.InWordsNamedVariant as FlatInWordsNamedVariant
import io.cortexkit.alfonso.bridge.flat.InWordsNumbered as FlatInWordsNumbered
import io.cortexkit.alfonso.bridge.flat.InWordsStyle as FlatInWordsStyle
import io.cortexkit.alfonso.bridge.flat.InWordsStyleVariant as FlatInWordsStyleVariant
import io.cortexkit.alfonso.bridge.flat.InWordsStyled as FlatInWordsStyled
import io.cortexkit.alfonso.bridge.flat.InWordsStyledText as FlatInWordsStyledText
import io.cortexkit.alfonso.bridge.flat.InWordsTableRow as FlatInWordsTableRow
import io.cortexkit.alfonso.bridge.flat.InWordsTarget as FlatInWordsTarget
import io.cortexkit.alfonso.bridge.flat.InWordsTargetVariant as FlatInWordsTargetVariant
import io.cortexkit.alfonso.bridge.flat.InWordsWritten as FlatInWordsWritten
import io.cortexkit.alfonso.bridge.words.Adds as AddsOfWords
import io.cortexkit.alfonso.bridge.words.Block as BlockOfWords
import io.cortexkit.alfonso.bridge.words.Change as ChangeOfWords
import io.cortexkit.alfonso.bridge.words.ListItem as ListItemOfWords
import io.cortexkit.alfonso.bridge.words.Misled as MisledOfWords
import io.cortexkit.alfonso.bridge.words.Named as NamedOfWords
import io.cortexkit.alfonso.bridge.words.Numbered as NumberedOfWords
import io.cortexkit.alfonso.bridge.words.Style as StyleOfWords
import io.cortexkit.alfonso.bridge.words.Styled as StyledOfWords
import io.cortexkit.alfonso.bridge.words.StyledText as StyledTextOfWords
import io.cortexkit.alfonso.bridge.words.TableRow as TableRowOfWords
import io.cortexkit.alfonso.bridge.words.Target as TargetOfWords
import io.cortexkit.alfonso.bridge.words.Written as WrittenOfWords

/** Each function puts one value into the buffer and returns its place there. */
internal class WordsDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inWordsStyledText(from: StyledTextOfWords): Int {
        val text = text(from.text)
        val styles = places(from.styles) { inWordsStyled(it) }
        FlatInWordsStyledText.startInWordsStyledText(to)
        FlatInWordsStyledText.addText(to, text)
        FlatInWordsStyledText.addStyles(to, styles)
        return FlatInWordsStyledText.endInWordsStyledText(to)
    }

    fun inWordsStyled(from: StyledOfWords): Int {
        val letters = all.std.span(from.letters)
        val style = inWordsStyle(from.style)
        FlatInWordsStyled.startInWordsStyled(to)
        FlatInWordsStyled.addLetters(to, letters)
        FlatInWordsStyled.addStyle(to, style)
        return FlatInWordsStyled.endInWordsStyled(to)
    }

    fun inWordsStyle(from: StyleOfWords): Int = when (from) {
        StyleOfWords.Strong -> {
            FlatInWordsStyle.startInWordsStyle(to)
            FlatInWordsStyle.addVariant(to, FlatInWordsStyleVariant.Strong)
            FlatInWordsStyle.endInWordsStyle(to)
        }
        StyleOfWords.Emphasis -> {
            FlatInWordsStyle.startInWordsStyle(to)
            FlatInWordsStyle.addVariant(to, FlatInWordsStyleVariant.Emphasis)
            FlatInWordsStyle.endInWordsStyle(to)
        }
        StyleOfWords.Strikethrough -> {
            FlatInWordsStyle.startInWordsStyle(to)
            FlatInWordsStyle.addVariant(to, FlatInWordsStyleVariant.Strikethrough)
            FlatInWordsStyle.endInWordsStyle(to)
        }
        StyleOfWords.Code -> {
            FlatInWordsStyle.startInWordsStyle(to)
            FlatInWordsStyle.addVariant(to, FlatInWordsStyleVariant.Code)
            FlatInWordsStyle.endInWordsStyle(to)
        }
        is StyleOfWords.Link -> {
            val target = inWordsTarget(from.target)
            FlatInWordsStyle.startInWordsStyle(to)
            FlatInWordsStyle.addVariant(to, FlatInWordsStyleVariant.Link)
            FlatInWordsStyle.addTarget(to, target)
            FlatInWordsStyle.addBare(to, from.bare)
            FlatInWordsStyle.endInWordsStyle(to)
        }
        is StyleOfWords.Mention -> {
            val named = inWordsNamed(from.named)
            FlatInWordsStyle.startInWordsStyle(to)
            FlatInWordsStyle.addVariant(to, FlatInWordsStyleVariant.Mention)
            FlatInWordsStyle.addNamed(to, named)
            FlatInWordsStyle.endInWordsStyle(to)
        }
        is StyleOfWords.Badge -> {
            val words = text(from.words)
            FlatInWordsStyle.startInWordsStyle(to)
            FlatInWordsStyle.addVariant(to, FlatInWordsStyleVariant.Badge)
            FlatInWordsStyle.addWords(to, words)
            FlatInWordsStyle.addTone(to, from.tone.ordinal)
            FlatInWordsStyle.endInWordsStyle(to)
        }
        is StyleOfWords.Toned -> {
            FlatInWordsStyle.startInWordsStyle(to)
            FlatInWordsStyle.addVariant(to, FlatInWordsStyleVariant.Toned)
            FlatInWordsStyle.addTone(to, from.tone.ordinal)
            FlatInWordsStyle.endInWordsStyle(to)
        }
        StyleOfWords.ToolOutput -> {
            FlatInWordsStyle.startInWordsStyle(to)
            FlatInWordsStyle.addVariant(to, FlatInWordsStyleVariant.ToolOutput)
            FlatInWordsStyle.endInWordsStyle(to)
        }
        StyleOfWords.Source -> {
            FlatInWordsStyle.startInWordsStyle(to)
            FlatInWordsStyle.addVariant(to, FlatInWordsStyleVariant.Source)
            FlatInWordsStyle.endInWordsStyle(to)
        }
        is StyleOfWords.Ink -> {
            FlatInWordsStyle.startInWordsStyle(to)
            FlatInWordsStyle.addVariant(to, FlatInWordsStyleVariant.Ink)
            FlatInWordsStyle.addInk(to, from.ink.ordinal)
            FlatInWordsStyle.endInWordsStyle(to)
        }
    }

    fun inWordsTarget(from: TargetOfWords): Int = when (from) {
        is TargetOfWords.Web -> {
            val address = text(from.address)
            val misled = from.misled?.let { inWordsMisled(it) } ?: 0
            FlatInWordsTarget.startInWordsTarget(to)
            FlatInWordsTarget.addVariant(to, FlatInWordsTargetVariant.Web)
            FlatInWordsTarget.addAddress(to, address)
            FlatInWordsTarget.addMisled(to, misled)
            FlatInWordsTarget.endInWordsTarget(to)
        }
        is TargetOfWords.File -> {
            val path = text(from.path)
            FlatInWordsTarget.startInWordsTarget(to)
            FlatInWordsTarget.addVariant(to, FlatInWordsTargetVariant.File)
            FlatInWordsTarget.addPath(to, path)
            from.line?.let { present { FlatInWordsTarget.addLine(to, it) } }
            FlatInWordsTarget.endInWordsTarget(to)
        }
        is TargetOfWords.Artifact -> {
            val id = text(from.id)
            val words = from.words?.let { text(it) } ?: 0
            FlatInWordsTarget.startInWordsTarget(to)
            FlatInWordsTarget.addVariant(to, FlatInWordsTargetVariant.Artifact)
            FlatInWordsTarget.addId(to, id)
            FlatInWordsTarget.addWords(to, words)
            FlatInWordsTarget.endInWordsTarget(to)
        }
        is TargetOfWords.Question -> {
            val id = text(from.id)
            FlatInWordsTarget.startInWordsTarget(to)
            FlatInWordsTarget.addVariant(to, FlatInWordsTargetVariant.Question)
            FlatInWordsTarget.addId(to, id)
            FlatInWordsTarget.endInWordsTarget(to)
        }
        TargetOfWords.Nothing -> {
            FlatInWordsTarget.startInWordsTarget(to)
            FlatInWordsTarget.addVariant(to, FlatInWordsTargetVariant.Nothing)
            FlatInWordsTarget.endInWordsTarget(to)
        }
    }

    fun inWordsMisled(from: MisledOfWords): Int {
        val says = text(from.says)
        val leads = text(from.leads)
        val address = text(from.address)
        FlatInWordsMisled.startInWordsMisled(to)
        FlatInWordsMisled.addSays(to, says)
        FlatInWordsMisled.addLeads(to, leads)
        FlatInWordsMisled.addAddress(to, address)
        return FlatInWordsMisled.endInWordsMisled(to)
    }

    fun inWordsNamed(from: NamedOfWords): Int = when (from) {
        is NamedOfWords.Fonso -> {
            val id = text(from.id)
            FlatInWordsNamed.startInWordsNamed(to)
            FlatInWordsNamed.addVariant(to, FlatInWordsNamedVariant.Fonso)
            FlatInWordsNamed.addId(to, id)
            FlatInWordsNamed.endInWordsNamed(to)
        }
        NamedOfWords.You -> {
            FlatInWordsNamed.startInWordsNamed(to)
            FlatInWordsNamed.addVariant(to, FlatInWordsNamedVariant.You)
            FlatInWordsNamed.endInWordsNamed(to)
        }
        NamedOfWords.Everybody -> {
            FlatInWordsNamed.startInWordsNamed(to)
            FlatInWordsNamed.addVariant(to, FlatInWordsNamedVariant.Everybody)
            FlatInWordsNamed.endInWordsNamed(to)
        }
    }

    fun inWordsWritten(from: WrittenOfWords): Int {
        val blocks = places(from.blocks) { inWordsNumbered(it) }
        FlatInWordsWritten.startInWordsWritten(to)
        FlatInWordsWritten.addBlocks(to, blocks)
        from.of?.let { present { FlatInWordsWritten.addOf(to, it) } }
        return FlatInWordsWritten.endInWordsWritten(to)
    }

    fun inWordsNumbered(from: NumberedOfWords): Int {
        val block = inWordsBlock(from.block)
        FlatInWordsNumbered.startInWordsNumbered(to)
        FlatInWordsNumbered.addNumber(to, from.number)
        FlatInWordsNumbered.addBlock(to, block)
        return FlatInWordsNumbered.endInWordsNumbered(to)
    }

    fun inWordsBlock(from: BlockOfWords): Int = when (from) {
        is BlockOfWords.Paragraph -> {
            val text = inWordsStyledText(from.text)
            FlatInWordsBlock.startInWordsBlock(to)
            FlatInWordsBlock.addVariant(to, FlatInWordsBlockVariant.Paragraph)
            FlatInWordsBlock.addText(to, text)
            FlatInWordsBlock.endInWordsBlock(to)
        }
        is BlockOfWords.Heading -> {
            val text = inWordsStyledText(from.text)
            FlatInWordsBlock.startInWordsBlock(to)
            FlatInWordsBlock.addVariant(to, FlatInWordsBlockVariant.Heading)
            FlatInWordsBlock.addLevel(to, from.level)
            FlatInWordsBlock.addText(to, text)
            FlatInWordsBlock.endInWordsBlock(to)
        }
        is BlockOfWords.Code -> {
            val language = text(from.language)
            val text = inWordsStyledText(from.text)
            FlatInWordsBlock.startInWordsBlock(to)
            FlatInWordsBlock.addVariant(to, FlatInWordsBlockVariant.Code)
            FlatInWordsBlock.addLanguage(to, language)
            FlatInWordsBlock.addText(to, text)
            from.of?.let { present { FlatInWordsBlock.addOf(to, it) } }
            FlatInWordsBlock.endInWordsBlock(to)
        }
        is BlockOfWords.List -> {
            val items = places(from.items) { inWordsListItem(it) }
            FlatInWordsBlock.startInWordsBlock(to)
            FlatInWordsBlock.addVariant(to, FlatInWordsBlockVariant.List)
            from.start?.let { present { FlatInWordsBlock.addStart(to, it) } }
            FlatInWordsBlock.addItems(to, items)
            FlatInWordsBlock.endInWordsBlock(to)
        }
        is BlockOfWords.Quote -> {
            val blocks = places(from.blocks) { inWordsBlock(it) }
            FlatInWordsBlock.startInWordsBlock(to)
            FlatInWordsBlock.addVariant(to, FlatInWordsBlockVariant.Quote)
            FlatInWordsBlock.addBlocks(to, blocks)
            FlatInWordsBlock.endInWordsBlock(to)
        }
        is BlockOfWords.Table -> {
            val columns = ordinals(from.columns) { it.ordinal }
            val head = places(from.head) { inWordsStyledText(it) }
            val rows = places(from.rows) { inWordsTableRow(it) }
            FlatInWordsBlock.startInWordsBlock(to)
            FlatInWordsBlock.addVariant(to, FlatInWordsBlockVariant.Table)
            FlatInWordsBlock.addColumns(to, columns)
            FlatInWordsBlock.addHead(to, head)
            FlatInWordsBlock.addRows(to, rows)
            from.of?.let { present { FlatInWordsBlock.addOf(to, it) } }
            FlatInWordsBlock.endInWordsBlock(to)
        }
        BlockOfWords.Rule -> {
            FlatInWordsBlock.startInWordsBlock(to)
            FlatInWordsBlock.addVariant(to, FlatInWordsBlockVariant.Rule)
            FlatInWordsBlock.endInWordsBlock(to)
        }
        is BlockOfWords.Callout -> {
            val title = from.title?.let { inWordsStyledText(it) } ?: 0
            val blocks = places(from.blocks) { inWordsBlock(it) }
            FlatInWordsBlock.startInWordsBlock(to)
            FlatInWordsBlock.addVariant(to, FlatInWordsBlockVariant.Callout)
            FlatInWordsBlock.addTone(to, from.tone.ordinal)
            FlatInWordsBlock.addTitle(to, title)
            FlatInWordsBlock.addBlocks(to, blocks)
            FlatInWordsBlock.endInWordsBlock(to)
        }
        is BlockOfWords.LinkCard -> {
            val address = text(from.address)
            val host = text(from.host)
            val linkCardTitle = inWordsStyledText(from.title)
            val about = from.about?.let { inWordsStyledText(it) } ?: 0
            val misled = from.misled?.let { inWordsMisled(it) } ?: 0
            FlatInWordsBlock.startInWordsBlock(to)
            FlatInWordsBlock.addVariant(to, FlatInWordsBlockVariant.LinkCard)
            FlatInWordsBlock.addAddress(to, address)
            FlatInWordsBlock.addHost(to, host)
            FlatInWordsBlock.addLinkCardTitle(to, linkCardTitle)
            FlatInWordsBlock.addAbout(to, about)
            FlatInWordsBlock.addMisled(to, misled)
            FlatInWordsBlock.endInWordsBlock(to)
        }
        is BlockOfWords.NotDrawn -> {
            val words = from.words?.let { inWordsStyledText(it) } ?: 0
            FlatInWordsBlock.startInWordsBlock(to)
            FlatInWordsBlock.addVariant(to, FlatInWordsBlockVariant.NotDrawn)
            FlatInWordsBlock.addWhat(to, from.what.ordinal)
            FlatInWordsBlock.addWords(to, words)
            FlatInWordsBlock.endInWordsBlock(to)
        }
        is BlockOfWords.Other -> {
            val texts = places(from.texts) { inWordsStyledText(it) }
            FlatInWordsBlock.startInWordsBlock(to)
            FlatInWordsBlock.addVariant(to, FlatInWordsBlockVariant.Other)
            FlatInWordsBlock.addTexts(to, texts)
            FlatInWordsBlock.endInWordsBlock(to)
        }
    }

    fun inWordsListItem(from: ListItemOfWords): Int {
        val blocks = places(from.blocks) { inWordsBlock(it) }
        FlatInWordsListItem.startInWordsListItem(to)
        from.task?.let { present { FlatInWordsListItem.addTask(to, it) } }
        FlatInWordsListItem.addBlocks(to, blocks)
        return FlatInWordsListItem.endInWordsListItem(to)
    }

    fun inWordsTableRow(from: TableRowOfWords): Int {
        val cells = places(from.cells) { inWordsStyledText(it) }
        FlatInWordsTableRow.startInWordsTableRow(to)
        FlatInWordsTableRow.addCells(to, cells)
        return FlatInWordsTableRow.endInWordsTableRow(to)
    }

    fun inWordsChange(from: ChangeOfWords): Int = when (from) {
        is ChangeOfWords.Cut -> {
            FlatInWordsChange.startInWordsChange(to)
            FlatInWordsChange.addVariant(to, FlatInWordsChangeVariant.Cut)
            FlatInWordsChange.addFrom(to, from.from)
            FlatInWordsChange.endInWordsChange(to)
        }
        is ChangeOfWords.Put -> {
            val block = inWordsNumbered(from.block)
            FlatInWordsChange.startInWordsChange(to)
            FlatInWordsChange.addVariant(to, FlatInWordsChangeVariant.Put)
            FlatInWordsChange.addBlock(to, block)
            FlatInWordsChange.endInWordsChange(to)
        }
        is ChangeOfWords.Replace -> {
            val block = inWordsNumbered(from.block)
            FlatInWordsChange.startInWordsChange(to)
            FlatInWordsChange.addVariant(to, FlatInWordsChangeVariant.Replace)
            FlatInWordsChange.addBlock(to, block)
            FlatInWordsChange.endInWordsChange(to)
        }
        is ChangeOfWords.Words -> {
            val within = smallNumbers(from.within)
            val words = text(from.words)
            val styles = places(from.styles) { inWordsStyled(it) }
            FlatInWordsChange.startInWordsChange(to)
            FlatInWordsChange.addVariant(to, FlatInWordsChangeVariant.Words)
            FlatInWordsChange.addWordsBlock(to, from.block)
            FlatInWordsChange.addWithin(to, within)
            FlatInWordsChange.addFrom(to, from.from)
            FlatInWordsChange.addWords(to, words)
            FlatInWordsChange.addStyles(to, styles)
            FlatInWordsChange.endInWordsChange(to)
        }
        is ChangeOfWords.Styles -> {
            val within = smallNumbers(from.within)
            val styles = places(from.styles) { inWordsStyled(it) }
            FlatInWordsChange.startInWordsChange(to)
            FlatInWordsChange.addVariant(to, FlatInWordsChangeVariant.Styles)
            FlatInWordsChange.addStylesBlock(to, from.block)
            FlatInWordsChange.addWithin(to, within)
            FlatInWordsChange.addStyles(to, styles)
            FlatInWordsChange.endInWordsChange(to)
        }
        is ChangeOfWords.Adds -> {
            val within = smallNumbers(from.within)
            val adds = inWordsAdds(from.adds)
            FlatInWordsChange.startInWordsChange(to)
            FlatInWordsChange.addVariant(to, FlatInWordsChangeVariant.Adds)
            FlatInWordsChange.addAddsBlock(to, from.block)
            FlatInWordsChange.addWithin(to, within)
            FlatInWordsChange.addKeeps(to, from.keeps)
            FlatInWordsChange.addAdds(to, adds)
            FlatInWordsChange.endInWordsChange(to)
        }
        is ChangeOfWords.Long -> {
            val within = smallNumbers(from.within)
            FlatInWordsChange.startInWordsChange(to)
            FlatInWordsChange.addVariant(to, FlatInWordsChangeVariant.Long)
            FlatInWordsChange.addLongBlock(to, from.block)
            FlatInWordsChange.addWithin(to, within)
            from.of?.let { present { FlatInWordsChange.addOf(to, it) } }
            FlatInWordsChange.endInWordsChange(to)
        }
        is ChangeOfWords.More -> {
            FlatInWordsChange.startInWordsChange(to)
            FlatInWordsChange.addVariant(to, FlatInWordsChangeVariant.More)
            from.of?.let { present { FlatInWordsChange.addOf(to, it) } }
            FlatInWordsChange.endInWordsChange(to)
        }
    }

    fun inWordsAdds(from: AddsOfWords): Int = when (from) {
        is AddsOfWords.Blocks -> {
            val blocks = places(from.blocks) { inWordsBlock(it) }
            FlatInWordsAdds.startInWordsAdds(to)
            FlatInWordsAdds.addVariant(to, FlatInWordsAddsVariant.Blocks)
            FlatInWordsAdds.addBlocks(to, blocks)
            FlatInWordsAdds.endInWordsAdds(to)
        }
        is AddsOfWords.Items -> {
            val items = places(from.items) { inWordsListItem(it) }
            FlatInWordsAdds.startInWordsAdds(to)
            FlatInWordsAdds.addVariant(to, FlatInWordsAddsVariant.Items)
            FlatInWordsAdds.addItems(to, items)
            FlatInWordsAdds.endInWordsAdds(to)
        }
        is AddsOfWords.Rows -> {
            val rows = places(from.rows) { inWordsTableRow(it) }
            FlatInWordsAdds.startInWordsAdds(to)
            FlatInWordsAdds.addVariant(to, FlatInWordsAddsVariant.Rows)
            FlatInWordsAdds.addRows(to, rows)
            FlatInWordsAdds.endInWordsAdds(to)
        }
    }
}

// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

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
import io.cortexkit.alfonso.bridge.flat.Span as FlatSpan
import io.cortexkit.alfonso.bridge.words.Adds as AddsOfWords
import io.cortexkit.alfonso.bridge.words.Align as AlignOfWords
import io.cortexkit.alfonso.bridge.words.Block as BlockOfWords
import io.cortexkit.alfonso.bridge.words.Change as ChangeOfWords
import io.cortexkit.alfonso.bridge.words.Ink as InkOfWords
import io.cortexkit.alfonso.bridge.words.ListItem as ListItemOfWords
import io.cortexkit.alfonso.bridge.words.Misled as MisledOfWords
import io.cortexkit.alfonso.bridge.words.Named as NamedOfWords
import io.cortexkit.alfonso.bridge.words.Numbered as NumberedOfWords
import io.cortexkit.alfonso.bridge.words.Style as StyleOfWords
import io.cortexkit.alfonso.bridge.words.Styled as StyledOfWords
import io.cortexkit.alfonso.bridge.words.StyledText as StyledTextOfWords
import io.cortexkit.alfonso.bridge.words.TableRow as TableRowOfWords
import io.cortexkit.alfonso.bridge.words.Target as TargetOfWords
import io.cortexkit.alfonso.bridge.words.Tone as ToneOfWords
import io.cortexkit.alfonso.bridge.words.Undrawn as UndrawnOfWords
import io.cortexkit.alfonso.bridge.words.Written as WrittenOfWords

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class WordsReader(private val all: DownReader) {
    private val inWordsAddsRowsRows = FlatInWordsTableRow()
    private val inWordsBlockCalloutTitle = FlatInWordsStyledText()
    private val inWordsBlockCodeText = FlatInWordsStyledText()
    private val inWordsBlockHeadingText = FlatInWordsStyledText()
    private val inWordsBlockLinkCardAbout = FlatInWordsStyledText()
    private val inWordsBlockLinkCardLinkCardTitle = FlatInWordsStyledText()
    private val inWordsBlockLinkCardMisled = FlatInWordsMisled()
    private val inWordsBlockNotDrawnWords = FlatInWordsStyledText()
    private val inWordsBlockOtherTexts = FlatInWordsStyledText()
    private val inWordsBlockParagraphText = FlatInWordsStyledText()
    private val inWordsBlockTableHead = FlatInWordsStyledText()
    private val inWordsBlockTableRows = FlatInWordsTableRow()
    private val inWordsChangeAddsAdds = FlatInWordsAdds()
    private val inWordsChangePutBlock = FlatInWordsNumbered()
    private val inWordsChangeReplaceBlock = FlatInWordsNumbered()
    private val inWordsChangeStylesStyles = FlatInWordsStyled()
    private val inWordsChangeWordsStyles = FlatInWordsStyled()
    private val inWordsStyleLinkTarget = FlatInWordsTarget()
    private val inWordsStyleMentionNamed = FlatInWordsNamed()
    private val inWordsStyledLetters = FlatSpan()
    private val inWordsStyledStyle = FlatInWordsStyle()
    private val inWordsStyledTextStyles = FlatInWordsStyled()
    private val inWordsTableRowCells = FlatInWordsStyledText()
    private val inWordsTargetWebMisled = FlatInWordsMisled()
    private val inWordsWrittenBlocks = FlatInWordsNumbered()

    fun inWordsStyledText(from: FlatInWordsStyledText): StyledTextOfWords = StyledTextOfWords(
        text = from.text(),
        styles = list(from.stylesLength()) { inWordsStyled(from.styles(inWordsStyledTextStyles, it)) },
    )

    fun inWordsStyled(from: FlatInWordsStyled): StyledOfWords = StyledOfWords(
        letters = all.std.span(from.letters(inWordsStyledLetters)),
        style = inWordsStyle(from.style(inWordsStyledStyle)),
    )

    fun inWordsStyle(from: FlatInWordsStyle): StyleOfWords = when (val variant = from.variant()) {
        FlatInWordsStyleVariant.Strong -> StyleOfWords.Strong
        FlatInWordsStyleVariant.Emphasis -> StyleOfWords.Emphasis
        FlatInWordsStyleVariant.Strikethrough -> StyleOfWords.Strikethrough
        FlatInWordsStyleVariant.Code -> StyleOfWords.Code
        FlatInWordsStyleVariant.Link -> StyleOfWords.Link(
            target = inWordsTarget(from.target(inWordsStyleLinkTarget)),
            bare = from.bare(),
        )
        FlatInWordsStyleVariant.Mention -> StyleOfWords.Mention(named = inWordsNamed(from.named(inWordsStyleMentionNamed)))
        FlatInWordsStyleVariant.Badge -> StyleOfWords.Badge(words = from.words(), tone = inWordsTone(from.tone()))
        FlatInWordsStyleVariant.Toned -> StyleOfWords.Toned(tone = inWordsTone(from.tone()))
        FlatInWordsStyleVariant.ToolOutput -> StyleOfWords.ToolOutput
        FlatInWordsStyleVariant.Source -> StyleOfWords.Source
        FlatInWordsStyleVariant.Ink -> StyleOfWords.Ink(ink = inWordsInk(from.ink()))
        else -> throw BadBytes("StyleOfWords $variant")
    }

    fun inWordsTarget(from: FlatInWordsTarget): TargetOfWords = when (val variant = from.variant()) {
        FlatInWordsTargetVariant.Web -> TargetOfWords.Web(
            address = from.address(),
            misled = from.misled(inWordsTargetWebMisled)?.let { inWordsMisled(it) },
        )
        FlatInWordsTargetVariant.File -> TargetOfWords.File(path = from.path(), line = if (from.hasLine()) from.line() else null)
        FlatInWordsTargetVariant.Artifact -> TargetOfWords.Artifact(id = from.id(), words = from.words())
        FlatInWordsTargetVariant.Question -> TargetOfWords.Question(id = from.id())
        FlatInWordsTargetVariant.Nothing -> TargetOfWords.Nothing
        else -> throw BadBytes("TargetOfWords $variant")
    }

    fun inWordsMisled(from: FlatInWordsMisled): MisledOfWords = MisledOfWords(
        says = from.says(),
        leads = from.leads(),
        address = from.address(),
    )

    fun inWordsNamed(from: FlatInWordsNamed): NamedOfWords = when (val variant = from.variant()) {
        FlatInWordsNamedVariant.Fonso -> NamedOfWords.Fonso(id = from.id())
        FlatInWordsNamedVariant.You -> NamedOfWords.You
        FlatInWordsNamedVariant.Everybody -> NamedOfWords.Everybody
        else -> throw BadBytes("NamedOfWords $variant")
    }

    fun inWordsTone(number: Int): ToneOfWords = ToneOfWords.entries[number]

    fun inWordsInk(number: Int): InkOfWords = InkOfWords.entries[number]

    fun inWordsWritten(from: FlatInWordsWritten): WrittenOfWords = WrittenOfWords(
        blocks = list(from.blocksLength()) { inWordsNumbered(from.blocks(inWordsWrittenBlocks, it)) },
        of = if (from.hasOf()) from.of() else null,
    )

    fun inWordsNumbered(from: FlatInWordsNumbered): NumberedOfWords = NumberedOfWords(
        number = from.number(),
        block = inWordsBlock(from.block(FlatInWordsBlock())),
    )

    fun inWordsBlock(from: FlatInWordsBlock): BlockOfWords = when (val variant = from.variant()) {
        FlatInWordsBlockVariant.Paragraph -> BlockOfWords.Paragraph(text = inWordsStyledText(from.text(inWordsBlockParagraphText)))
        FlatInWordsBlockVariant.Heading -> BlockOfWords.Heading(
            level = from.level(),
            text = inWordsStyledText(from.text(inWordsBlockHeadingText)),
        )
        FlatInWordsBlockVariant.Code -> BlockOfWords.Code(
            language = from.language(),
            text = inWordsStyledText(from.text(inWordsBlockCodeText)),
            of = if (from.hasOf()) from.of() else null,
        )
        FlatInWordsBlockVariant.List -> BlockOfWords.List(
            start = if (from.hasStart()) from.start() else null,
            items = list(from.itemsLength()) { inWordsListItem(from.items(FlatInWordsListItem(), it)) },
        )
        FlatInWordsBlockVariant.Quote -> BlockOfWords.Quote(
            blocks = list(from.blocksLength()) { inWordsBlock(from.blocks(FlatInWordsBlock(), it)) },
        )
        FlatInWordsBlockVariant.Table -> BlockOfWords.Table(
            columns = list(from.columnsLength()) { inWordsAlign(from.columns(it)) },
            head = list(from.headLength()) { inWordsStyledText(from.head(inWordsBlockTableHead, it)) },
            rows = list(from.rowsLength()) { inWordsTableRow(from.rows(inWordsBlockTableRows, it)) },
            of = if (from.hasOf()) from.of() else null,
        )
        FlatInWordsBlockVariant.Rule -> BlockOfWords.Rule
        FlatInWordsBlockVariant.Callout -> BlockOfWords.Callout(
            tone = inWordsTone(from.tone()),
            title = from.title(inWordsBlockCalloutTitle)?.let { inWordsStyledText(it) },
            blocks = list(from.blocksLength()) { inWordsBlock(from.blocks(FlatInWordsBlock(), it)) },
        )
        FlatInWordsBlockVariant.LinkCard -> BlockOfWords.LinkCard(
            address = from.address(),
            host = from.host(),
            title = inWordsStyledText(from.linkCardTitle(inWordsBlockLinkCardLinkCardTitle)),
            about = from.about(inWordsBlockLinkCardAbout)?.let { inWordsStyledText(it) },
            misled = from.misled(inWordsBlockLinkCardMisled)?.let { inWordsMisled(it) },
        )
        FlatInWordsBlockVariant.NotDrawn -> BlockOfWords.NotDrawn(
            what = inWordsUndrawn(from.what()),
            words = from.words(inWordsBlockNotDrawnWords)?.let { inWordsStyledText(it) },
        )
        FlatInWordsBlockVariant.Other -> BlockOfWords.Other(
            texts = list(from.textsLength()) { inWordsStyledText(from.texts(inWordsBlockOtherTexts, it)) },
        )
        else -> throw BadBytes("BlockOfWords $variant")
    }

    fun inWordsListItem(from: FlatInWordsListItem): ListItemOfWords = ListItemOfWords(
        task = if (from.hasTask()) from.task() else null,
        blocks = list(from.blocksLength()) { inWordsBlock(from.blocks(FlatInWordsBlock(), it)) },
    )

    fun inWordsAlign(number: Int): AlignOfWords = AlignOfWords.entries[number]

    fun inWordsTableRow(from: FlatInWordsTableRow): TableRowOfWords = TableRowOfWords(
        cells = list(from.cellsLength()) { inWordsStyledText(from.cells(inWordsTableRowCells, it)) },
    )

    fun inWordsUndrawn(number: Int): UndrawnOfWords = UndrawnOfWords.entries[number]

    fun inWordsChange(from: FlatInWordsChange): ChangeOfWords = when (val variant = from.variant()) {
        FlatInWordsChangeVariant.Cut -> ChangeOfWords.Cut(from = from.from())
        FlatInWordsChangeVariant.Put -> ChangeOfWords.Put(block = inWordsNumbered(from.block(inWordsChangePutBlock)))
        FlatInWordsChangeVariant.Replace -> ChangeOfWords.Replace(block = inWordsNumbered(from.block(inWordsChangeReplaceBlock)))
        FlatInWordsChangeVariant.Words -> ChangeOfWords.Words(
            block = from.wordsBlock(),
            within = list(from.withinLength()) { from.within(it) },
            from = from.from(),
            words = from.words(),
            styles = list(from.stylesLength()) { inWordsStyled(from.styles(inWordsChangeWordsStyles, it)) },
        )
        FlatInWordsChangeVariant.Styles -> ChangeOfWords.Styles(
            block = from.stylesBlock(),
            within = list(from.withinLength()) { from.within(it) },
            styles = list(from.stylesLength()) { inWordsStyled(from.styles(inWordsChangeStylesStyles, it)) },
        )
        FlatInWordsChangeVariant.Adds -> ChangeOfWords.Adds(
            block = from.addsBlock(),
            within = list(from.withinLength()) { from.within(it) },
            keeps = from.keeps(),
            adds = inWordsAdds(from.adds(inWordsChangeAddsAdds)),
        )
        FlatInWordsChangeVariant.Long -> ChangeOfWords.Long(
            block = from.longBlock(),
            within = list(from.withinLength()) { from.within(it) },
            of = if (from.hasOf()) from.of() else null,
        )
        FlatInWordsChangeVariant.More -> ChangeOfWords.More(of = if (from.hasOf()) from.of() else null)
        else -> throw BadBytes("ChangeOfWords $variant")
    }

    fun inWordsAdds(from: FlatInWordsAdds): AddsOfWords = when (val variant = from.variant()) {
        FlatInWordsAddsVariant.Blocks -> AddsOfWords.Blocks(
            blocks = list(from.blocksLength()) { inWordsBlock(from.blocks(FlatInWordsBlock(), it)) },
        )
        FlatInWordsAddsVariant.Items -> AddsOfWords.Items(
            items = list(from.itemsLength()) { inWordsListItem(from.items(FlatInWordsListItem(), it)) },
        )
        FlatInWordsAddsVariant.Rows -> AddsOfWords.Rows(
            rows = list(from.rowsLength()) { inWordsTableRow(from.rows(inWordsAddsRowsRows, it)) },
        )
        else -> throw BadBytes("AddsOfWords $variant")
    }
}

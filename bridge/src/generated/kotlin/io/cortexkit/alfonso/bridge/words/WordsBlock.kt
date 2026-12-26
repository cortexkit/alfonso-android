// Made by rust/phone-mirror from rust/phone-words/src/block.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.words

import io.cortexkit.alfonso.bridge.Span

/** A text as a screen has it. */
data class Written(
    /** Its blocks, the first `BLOCKS` of them. */
    val blocks: List<Numbered>,
    /** How many there are, when that's more than are here. */
    val of: Long?,
)

/** A block with the number by which changes name it. */
data class Numbered(
    /**
     * It belongs to what begins at one place of the text, for as long as the text is shown. A later block always has a
     * higher one, and the number of a block that has gone never comes back.
     */
    val number: Long,
    /** The block. */
    val block: Block,
)

/** One block of a text in Markdown. */
sealed interface Block {
    /** Words. */
    data class Paragraph(val text: StyledText) : Block

    /** A heading. */
    data class Heading(
        /** From 1, the largest, to 6. */
        val level: Long,
        /** Its words. */
        val text: StyledText,
    ) : Block

    /** Code on lines of its own. */
    data class Code(
        /** The first word after the opening fence, or empty. */
        val language: String,
        /**
         * The code, without the break after its last line. At first nothing lies over it. Its [Style.Ink]s come later,
         * as [Change.Styles] of this block alone.
         */
        val text: StyledText,
        /** How many lines it has, when that's more than are here. */
        val of: Long?,
    ) : Block

    /** A list. */
    data class List(
        /** The number of the first item. `null` for one with bullets. */
        val start: Long?,
        /** Its items. */
        val items: kotlin.collections.List<ListItem>,
    ) : Block

    /** A quote, with blocks of its own. */
    data class Quote(val blocks: kotlin.collections.List<Block>) : Block

    /** A table. Nothing is said about how wide a column is: that follows from the words as they are drawn. */
    data class Table(
        /** How each column is set. A row may have fewer cells. */
        val columns: kotlin.collections.List<Align>,
        /** The row on top. */
        val head: kotlin.collections.List<StyledText>,
        /** The other rows. */
        val rows: kotlin.collections.List<TableRow>,
        /** How many of these there are, when that's more than are here. */
        val of: Long?,
    ) : Block

    /** A line across the text. */
    data object Rule : Block

    /** A note on a card of its own. */
    data class Callout(
        /** What it means. */
        val tone: Tone,
        /** Its title. */
        val title: StyledText?,
        /** What stands on it. */
        val blocks: kotlin.collections.List<Block>,
    ) : Block

    /** A card for a page of the web. */
    data class LinkCard(
        /** Its whole address, which a tap opens. */
        val address: String,
        /** The part of it that names the computer. */
        val host: String,
        /** The title. */
        val title: StyledText,
        /** A line about it. */
        val about: StyledText?,
        /** What to say before opening, when the title names another site than the address leads to. */
        val misled: Misled?,
    ) : Block

    /** Something that this version of the app can't draw. The screen has the sentence that says so. */
    data class NotDrawn(
        /** What it is. */
        val what: Undrawn,
        /** What was written under it, or what it shows in words. */
        val words: StyledText?,
    ) : Block

    /** Something that this version doesn't know, with all of its words in their order. */
    data class Other(val texts: kotlin.collections.List<StyledText>) : Block
}

/** An item of a list. */
data class ListItem(
    /** Whether its box is checked, for an item that has one. */
    val task: Boolean?,
    /** What stands in it. */
    val blocks: List<Block>,
)

/** A row of a table. */
data class TableRow(
    /** Its cells, perhaps fewer than the table has columns. */
    val cells: List<StyledText>,
)

/** How a column is set. */
enum class Align {
    /** Nothing is said about it. */
    Unset,

    /** To the left. */
    Left,

    /** In the middle. */
    Center,

    /** To the right. */
    Right,
}

/** What a piece of a text means, for its color. */
enum class Tone {
    /** Nothing in particular. */
    Neutral,

    /** Good to know. */
    Info,

    /** It went well. */
    Success,

    /** It needs a look. */
    Warning,

    /** It went wrong, or can. */
    Danger,

    /** Beside the point. */
    Muted,
}

/** What this version can't draw. */
enum class Undrawn {
    /** A picture. */
    Picture,

    /** Several pictures together. */
    Pictures,

    /** A map. */
    Map,

    /** A chart. */
    Chart,
}

/** Words as a person reads them, without the marks of Markdown. */
data class StyledText(
    /** The words. `OBJECT` stands for something that has none. */
    val text: String,
    /** What lies over them, by where it begins. They can lie over each other, and then the outer one comes first. */
    val styles: List<Styled>,
)

/** Something that lies over some of the words. */
data class Styled(
    /** Which words, in units of UTF-16. */
    val letters: Span,
    /** What it is. */
    val style: Style,
)

/** What lies over words. */
sealed interface Style {
    /** Bold. */
    data object Strong : Style

    /** Italic. */
    data object Emphasis : Style

    /** Struck through. */
    data object Strikethrough : Style

    /** Code among words. */
    data object Code : Style

    /** A link that leads somewhere. One that leads nowhere is only words. */
    data class Link(
        /**
         * Where. It's never [Target.Nothing]. Whether a file, an artifact or a question can be opened just now is known
         * elsewhere.
         */
        val target: Target,
        /** The address stands in the text by itself. */
        val bare: Boolean,
    ) : Style

    /** Somebody is named, with the sign `@` among the words. */
    data class Mention(val named: Named) : Style

    /** A badge, over one `OBJECT`. */
    data class Badge(
        /** Its words. */
        val words: String,
        /** What it means. */
        val tone: Tone,
    ) : Style

    /** Words in a color. */
    data class Toned(val tone: Tone) : Style

    /** What a tool has said is meant here, over one `OBJECT`. The phone doesn't show it. */
    data object ToolOutput : Style

    /** The sentence before it comes from a source, over one `OBJECT`. The phone doesn't show it. */
    data object Source : Style

    /** A part of a piece of code, for its color. */
    data class Ink(val ink: io.cortexkit.alfonso.bridge.words.Ink) : Style
}

/**
 * What a part of a piece of code means, for its color. The apps on the computers color their code by the same sixteen,
 * so a line looks the same everywhere. What has none is drawn as the text of the code: names of variables, for example.
 */
enum class Ink {
    /** Words of the language, tags of a markup, selectors of CSS, and where a link leads. */
    Keyword,

    /** A text in quotes. */
    String,

    /** Numbers, yes and no, other constants, and the names of labels and namespaces. */
    Number,

    /** Remarks. */
    Comment,

    /** Types, classes and components. */
    Type,

    /** Functions where they are called or written. */
    Function,

    /** Members of a record, and the keys of JSON. */
    Property,

    /** Brackets, commas and the signs before the items of a list. */
    Punctuation,

    /** Lines that are new, in a change. */
    Inserted,

    /** Lines that have gone. */
    Deleted,

    /**
     * What a function is given, where it's written. **Nobody gives it out today:** on the computer it has the color of
     * the text, and a part that looks like the text would only cost time. It's here so that it can get a color.
     */
    Parameter,

    /** A heading in Markdown. */
    Heading,

    /** The words of a link in Markdown. */
    Link,

    /** Signs that calculate or compare. */
    Operator,

    /** A pattern for a search. */
    Regex,

    /** Attributes of a markup, and classes of CSS. */
    Attribute,
}

/** Who is named by a mention. */
sealed interface Named {
    /** The Fonso with this id. Its picture is known by the id. */
    data class Fonso(val id: String) : Named

    /** The person who holds the phone. */
    data object You : Named

    /** Everybody in the room. */
    data object Everybody : Named
}

package io.cortexkit.alfonso.chat

import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.chat.Letter
import io.cortexkit.alfonso.bridge.chat.Says
import io.cortexkit.alfonso.bridge.chat.Sign as Shared
import io.cortexkit.alfonso.bridge.display.Font
import io.cortexkit.alfonso.bridge.display.LineKind
import io.cortexkit.alfonso.bridge.display.Part
import io.cortexkit.alfonso.bridge.display.Piece as InWords
import io.cortexkit.alfonso.bridge.display.Shows
import io.cortexkit.alfonso.bridge.display.Tone as MakersTone
import io.cortexkit.alfonso.bridge.display.ToolSign
import io.cortexkit.alfonso.bridge.words.Written
import io.cortexkit.alfonso.ui.CardMark
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.WorkEnd
import io.cortexkit.alfonso.ui.dotted
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.ChatWords
import io.cortexkit.alfonso.written.plainWords

// What the maker of a tool has put into the row of a call. A row has three lines at most, so its parts become lines of text here. The page of the call
// draws each of them in its own form.

/** All of its words, for a few lines in a card. Null when it has none. */
internal fun Written.plain(): String? = plainWords(this).trim().takeIf { it.isNotEmpty() }

/** What "Copy" takes from a row that isn't a message. Null for one without words of its own, such as the line of a stretch. */
internal fun wordsOf(says: Says): String? {
    fun of(letter: Letter) = listOf(letter.subject.orEmpty(), listOfNotNull(letter.lead, letter.words.plain()).joinToString(" "))
    val lines = when (says) {
        is Says.Note -> says.note.let { listOf(it.text, it.more.orEmpty(), it.said?.second.orEmpty()) }
        is Says.Call -> says.call.let { call -> listOf(call.title, call.detail, call.body?.plain().orEmpty()) }
        is Says.Arrivals -> says.rows.flatMap(::of)
        is Says.BetweenFonsos -> of(says.letter)
        is Says.Notice -> of(says.notice.letter)
        is Says.Question -> if (says.question.isEarlier) listOf(says.question.heading) else listOf(says.question.heading, says.question.question) + says.question.answers.flatMap { (of, answer) -> listOf(of.orEmpty(), answer) }
        is Says.Answer -> listOf(says.answer.words?.plain().orEmpty())
        else -> emptyList()
    }
    return lines.filter { it.isNotBlank() }.joinToString("\n").ifEmpty { null }
}

/** What stands at the end of the line. Null when nothing of it can be seen. */
@Composable
internal fun endOf(parts: List<Part>): WorkEnd? {
    val badges = parts.mapNotNull { it.shows as? Shows.Badge }
    if (badges.isNotEmpty()) return WorkEnd.Boxes(badges.map { CardMark(own(it.text), it.tone.shown(isBadge = true)) })
    val words = ArrayList<Words>()
    for (part in parts) {
        val shows = part.shows
        if (shows is Shows.Elapsed) words += took(shows.began, shows.ended) else for (line in linesOf(shows)) words += own(line)
    }
    val tone = parts.firstNotNullOfOrNull { (it.shows as? Shows.Text)?.text?.tone } ?: MakersTone.Quiet
    return if (words.isEmpty()) null else WorkEnd.Said(dotted(words), tone.shown(isBadge = true))
}

@Composable
private fun took(began: Long, ended: Long?): Words =
    if (ended != null) say(ChatWords.took(began, ended)) else timed { now -> ChatWords.runs(began, now) } ?: own("")

private fun MakersTone.shown(isBadge: Boolean): Tone = when (this) {
    MakersTone.Plain -> if (isBadge) Tone.Soft else Tone.Ink
    MakersTone.Quiet -> Tone.Soft
    MakersTone.Info -> Tone.Link
    MakersTone.Good -> Tone.Moss
    MakersTone.Careful -> Tone.Amber
    MakersTone.Bad -> Tone.Brick
}

/** The lines of all of them from the top to the bottom. Those that are only a form, such as a group, have none of their own. */
internal fun linesOf(parts: List<Part>): List<String> = parts.flatMap { linesOf(it.shows) }

/** Its letters are those of code. */
internal fun isCode(part: Part): Boolean = when (val shows = part.shows) {
    is Shows.Text -> shows.text.font == Font.Mono
    is Shows.Code, is Shows.Changes, is Shows.Lines, is Shows.Matches, is Shows.Output -> true
    else -> false
}

private fun linesOf(shows: Shows): List<String> = when (shows) {
    is Shows.Text -> shows.text.source.text.lines()
    is Shows.Source -> shows.source.text.lines()
    is Shows.Code -> listOf(shows.text)
    is Shows.Badge -> listOf(shows.text)
    is Shows.Hint -> listOf(shows.text)
    is Shows.Caption -> listOf((listOf(shows.label) + shows.facts).joinToString(" · "))
    is Shows.Words -> listOf(shows.words.pieces.joinToString("", transform = ::textOf))
    is Shows.Output -> shows.output.streams.flatMap { stream -> stream.start.trimEnd('\n').lines() + stream.end?.trimEnd('\n')?.lines().orEmpty() }
    is Shows.Changes -> shows.changes.files.flatMap { file ->
        file.places.flatMap { place ->
            place.lines.map { line ->
                when (line.kind) {
                    LineKind.New -> "+ ${line.text}"
                    LineKind.Gone -> "− ${line.text}"
                    LineKind.Same, LineKind.Plain -> "  ${line.text}"
                }
            }
        }
    }
    is Shows.Lines -> shows.lines.lines.map { it.text }
    is Shows.Matches -> shows.matches.groups.flatMap { group -> listOf(group.title) + group.lines.map { it.text } }
    is Shows.Title -> listOf(shows.title, shows.detail)
    is Shows.Header -> listOf(listOf(shows.header.title, shows.header.detail).filter { it.isNotEmpty() }.joinToString("  "))
    is Shows.Callout -> listOf(shows.title, shows.text)
    is Shows.Stat -> listOf("${shows.value} ${shows.label}", shows.caption)
    is Shows.Progress -> listOf(listOfNotNull(shows.label.takeIf { it.isNotEmpty() }, shows.value?.let { "$it %" }).joinToString(" · "))
    is Shows.Fonso -> listOf(shows.id)
    is Shows.Model -> listOf(shows.id)
    is Shows.Table -> (listOf(shows.table.columns.map { it.label }) + shows.table.rows.map { row -> row.cells.map { cell -> cell.pieces.joinToString("", transform = ::textOf) } }).map { it.joinToString("  ") }
    is Shows.Items -> shows.items.map { item -> listOf(item.title, item.end).filter { it.isNotEmpty() }.joinToString("  ") }.ifEmpty { listOf(shows.empty) }
    is Shows.Facts -> shows.facts.map { "${it.label}: ${it.text}" }
    is Shows.State -> listOf(shows.state.text)
    is Shows.Rows -> shows.rows.map { row -> listOfNotNull(row.label, row.state?.text).joinToString("  ") }
    is Shows.Parties -> listOf(shows.room, shows.note)
    is Shows.Picture -> listOf(shows.name)
    is Shows.Opens -> listOf(shows.label)
    // How long something takes changes by itself, so it can't be a line of a finished text. What a command prints just now belongs to its page.
    is Shows.Elapsed, is Shows.Printing, is Shows.Slot, is Shows.Group, is Shows.Bullet, Shows.Quote, Shows.Bullets, Shows.Divider -> emptyList()
}.filter { it.isNotBlank() }

private fun textOf(piece: InWords): String = when (piece) {
    is InWords.Words -> piece.text
    is InWords.Badge -> piece.text
    is InWords.Fonso -> piece.id
    is InWords.Model -> piece.id
    is InWords.Opens -> piece.label
    is InWords.Elapsed -> ""
}

internal fun ToolSign.shown(): Sign = when (this) {
    ToolSign.Edit -> Sign.Pen
    ToolSign.Terminal -> Sign.Terminal
    ToolSign.File -> Sign.File
    ToolSign.Search -> Sign.Search
    ToolSign.Message -> Sign.Bubble
    ToolSign.Room -> Sign.Room
    ToolSign.Question -> Sign.Question
    ToolSign.Globe -> Sign.Globe
    ToolSign.Window -> Sign.Window
    ToolSign.Fonso, ToolSign.Worker -> Sign.Person
    ToolSign.Task -> Sign.Good
    ToolSign.Tool -> Sign.Tool
    ToolSign.Checklist -> Sign.List
    ToolSign.Reader -> Sign.Book
    ToolSign.Stamp -> Sign.Stamp
    ToolSign.Memory -> Sign.Brain
}

internal fun Shared.shown(): Sign = when (this) {
    Shared.AppWindow -> Sign.Window
    Shared.Bell -> Sign.Bell
    Shared.BendRight -> Sign.Behind
    Shared.Board, Shared.Outline -> Sign.List
    Shared.Book -> Sign.Book
    Shared.Bookmark -> Sign.Bookmark
    Shared.Braces -> Sign.Braces
    Shared.FileSearch, Shared.Search -> Sign.Search
    Shared.FileText -> Sign.File
    Shared.FolderSearch -> Sign.Folder
    Shared.Globe -> Sign.Globe
    Shared.Hammer, Shared.Wrench -> Sign.Tool
    Shared.Keyboard -> Sign.Keyboard
    Shared.Messages -> Sign.Bubble
    Shared.Monitor -> Sign.Computer
    Shared.Pencil -> Sign.Pen
    Shared.People -> Sign.People
    Shared.Pointer -> Sign.Pointer
    Shared.Question -> Sign.Question
    Shared.Stamp -> Sign.Stamp
    Shared.Telescope -> Sign.Eye
    Shared.Terminal -> Sign.Terminal
    Shared.Timer -> Sign.Timer
    Shared.Warning -> Sign.Warning
}

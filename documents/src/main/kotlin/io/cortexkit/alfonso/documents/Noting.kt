package io.cortexkit.alfonso.documents

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.toArgb
import io.cortexkit.alfonso.bridge.OnNotes
import io.cortexkit.alfonso.bridge.Selected
import io.cortexkit.alfonso.bridge.TextIs
import io.cortexkit.alfonso.bridge.VersionShows
import io.cortexkit.alfonso.bridge.documents.Piece
import io.cortexkit.alfonso.bridge.notes.DraftId
import io.cortexkit.alfonso.bridge.notes.Kind
import io.cortexkit.alfonso.bridge.notes.NoteKey
import io.cortexkit.alfonso.bridge.notes.Row
import io.cortexkit.alfonso.bridge.notes.Stands
import io.cortexkit.alfonso.bridge.notes.Takes
import io.cortexkit.alfonso.bridge.notes.Writes
import io.cortexkit.alfonso.ui.NoteNumber
import io.cortexkit.alfonso.ui.Said
import io.cortexkit.alfonso.ui.colors
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.NoteWords
import io.cortexkit.alfonso.words.then
import io.cortexkit.alfonso.written.MarkBar
import io.cortexkit.alfonso.written.Spot
import io.cortexkit.alfonso.written.Tint
import java.security.SecureRandom

/** What lies over the document. */
internal sealed interface OpenSheet {
    data object All : OpenSheet

    /** A note: as something to write while it isn't sent, and afterwards with its answers. */
    data class ANote(val key: NoteKey) : OpenSheet

    /** @property line the one that has to be in sight. */
    data class AVersion(val number: Long, val shows: VersionShows = VersionShows.AsItWas, val line: Long? = null) : OpenSheet
}

/** What the hand has opened over the document, and the note that it has just begun. It's kept when Android makes the page anew. */
@Stable
internal class Noting(sheet: OpenSheet?, wanted: String?) {
    var sheet by mutableStateOf(sheet)
        private set

    /** The id of a note for which the core hasn't said yet which row it is. */
    var wanted by mutableStateOf(wanted)
        private set
    var does: (OnNotes) -> Unit = {}
    var version: String? = null

    fun opens(what: OpenSheet) {
        sheet = what
        if (what is OpenSheet.AVersion) does(OnNotes.OpenVersion(what.number, what.shows, what.line))
    }

    /** The sheet is closed. What has no words is no draft, and the core lets go of it. */
    fun closes() {
        val was = sheet
        sheet = null
        does(if (was is OpenSheet.AVersion) OnNotes.CloseVersion else OnNotes.SheetClosed)
    }

    /** @param on what the person has marked. */
    fun begins(kind: Writes, on: Selected) {
        val version = version ?: return
        val id = newId()
        wanted = id.text
        does(OnNotes.Begin(id, kind, on, version))
    }

    fun hasBegun(note: NoteKey?) {
        wanted = null
        if (note != null) sheet = OpenSheet.ANote(note)
    }

    companion object {
        val Saver = listSaver<Noting, Any?>(
            {
                when (val sheet = it.sheet) {
                    null -> listOf(it.wanted, null)
                    OpenSheet.All -> listOf(it.wanted, "all")
                    is OpenSheet.ANote -> listOf(it.wanted, "note", sheet.key.text)
                    is OpenSheet.AVersion -> listOf(it.wanted, "version", sheet.number, sheet.shows.name, sheet.line)
                }
            },
            {
                Noting(
                    when (it[1]) {
                        "all" -> OpenSheet.All
                        "note" -> OpenSheet.ANote(NoteKey(it[2] as String))
                        "version" -> OpenSheet.AVersion(it[2] as Long, VersionShows.valueOf(it[3] as String), it[4] as Long?)
                        else -> null
                    },
                    it[0] as String?,
                )
            },
        )
    }
}

/** 128 random bits. The computer knows a note by them for good. */
internal fun newId(): DraftId = DraftId(ByteArray(16).also(random::nextBytes).joinToString("") { "%02x".format(it) })
private val random = SecureRandom()

@Composable
internal fun rememberNoting(notes: Notes?, does: (OnPaper) -> Unit): Noting {
    val noting = rememberSaveable(notes?.opening, saver = Noting.Saver) { Noting(null, null) }
    noting.does = { does(OnPaper.Notes(it)) }
    noting.version = (notes?.news?.about?.text as? TextIs.Shown)?.version
    val about = notes?.news?.about ?: return noting
    var refused by remember { mutableStateOf<io.cortexkit.alfonso.words.Sentence?>(null) }
    val wanted = noting.wanted
    // Rows and the word about them come together, so the sheet finds its note.
    LaunchedEffect(wanted, about.begun, about.notBegun) {
        if (wanted == null) return@LaunchedEffect
        about.begun?.takeIf { it.first.text == wanted }?.let { noting.hasBegun(it.second) }
        about.notBegun?.takeIf { it.first.text == wanted }?.let {
            noting.hasBegun(null)
            refused = NoteWords.notBegun(it.second)
        }
    }
    // An alert or a question has opened these notes at one of them.
    val beginsAt = about.beginsAt
    var hasBegunAt by rememberSaveable(notes.opening) { mutableStateOf(false) }
    if (beginsAt != null) LaunchedEffect(beginsAt) {
        if (!hasBegunAt && noting.sheet == null) noting.opens(OpenSheet.ANote(beginsAt))
        hasBegunAt = true
    }
    refused?.let { Said(say(it)) { refused = null } }
    return noting
}

internal fun Notes.canBegin() = news.about.takes == Takes.Notes && news.about.text is TextIs.Shown

/** How a note is called in a list and beside its passage: by its place, counted from one. */
internal fun Notes.numberOf(key: NoteKey): Int = notes.indexOfFirst { it.row.key == key } + 1
internal fun Notes.rowOf(key: NoteKey): Row? = notes.firstOrNull { it.row.key == key }?.row

internal val Row.isDraft get() = stands != Stands.Sent

/** The passages of the notes in the text that is shown. A passage of several parts has a tint for each. */
@Composable
internal fun rememberTints(notes: Notes?): List<Tint> {
    val look = colors
    return remember(notes?.notes, look) {
        notes?.notes.orEmpty().flatMapIndexed { at, note ->
            note.tint.mapIndexed { nth, one ->
                val piece = one.piece
                Tint(
                    note.row.key, Spot(piece.block, piece.text.toInt(), one.letters.from.toInt()), Spot(piece.block, piece.text.toInt(), one.letters.until.toInt()),
                    look.wash.toArgb(), if (nth == 0) NoteWords.openNumbered(at + 1) else null, look.amber.toArgb(),
                )
            }
        }
    }
}

/** What stands on Android's bar over marked words before "Copy". */
@Composable
internal fun rememberMarkBar(noting: Noting, canBegin: Boolean): MarkBar = remember(noting, canBegin) {
    if (!canBegin) return@remember MarkBar()
    MarkBar(
        inFront = listOf(Writes.Comment to Kind.Comment, Writes.Question to Kind.Question, Writes.Change to Kind.Change).map { (writes, kind) ->
            MarkBar.Own(NoteWords.kind(kind)) { from, to, _ -> noting.begins(writes, Selected.Between(from.forCore(), to.forCore())) }
        },
    )
}

private fun Spot.forCore() = io.cortexkit.alfonso.bridge.documents.Spot(Piece(block, text.toLong()), letter.toLong())

/** The number beside the line on which the passage of this note begins. */
@Composable
internal fun NumberBeside(notes: Notes?, key: NoteKey, noting: Noting) {
    val at = notes?.notes?.indexOfFirst { it.row.key == key } ?: -1
    if (at >= 0) NumberOf(notes!!, at, notes.notes[at].row) { noting.opens(OpenSheet.ANote(key)) }
}

@Composable
internal fun NumberOf(notes: Notes, at: Int, row: Row, onPress: () -> Unit) {
    val name = NoteWords.numbered(at + 1).then(NoteWords.kind(row.kind)).then(NoteWords.inList(row, null))
    NoteNumber(at + 1, row.isDraft, say(name), onPress, if (row.isNew) NoteWords.newAnswers(row.answers.count { it.isNew }.toLong())?.let { say(it) } ?: say(name) else null)
}

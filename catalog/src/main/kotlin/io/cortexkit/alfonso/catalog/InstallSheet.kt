package io.cortexkit.alfonso.catalog

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.approval.Pale
import io.cortexkit.alfonso.bridge.approval.TicksAllow
import io.cortexkit.alfonso.bridge.features.CatalogPage
import io.cortexkit.alfonso.bridge.features.Drawn
import io.cortexkit.alfonso.bridge.features.OnCatalog
import io.cortexkit.alfonso.bridge.install.NoYes
import io.cortexkit.alfonso.bridge.install.Page as Install
import io.cortexkit.alfonso.bridge.install.State
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.OnlyThisWindow
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Seen
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Watched
import io.cortexkit.alfonso.ui.isOver
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.rememberSheet
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.Allowed
import io.cortexkit.alfonso.words.InstallWords
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R
import kotlinx.coroutines.launch

/** What the parts of a review need besides the review itself. */
@Immutable
internal data class OfSheet(
    val sheet: Install, val page: CatalogPage, val pictures: Pictures, val fonsos: List<KnownFonso>, val means: Means, val does: (OnCatalog) -> Unit,
    val goes: (ToCatalog) -> Unit,
) {
    /** The name of the computer that has made the review and gets the yes. */
    val computer = InstallWords.computerText(page.computers.nameOf(sheet.computer.id)) ?: sheet.computer.name

    fun nameOf(fonso: String) = fonsos.find { it.id.text == fonso }?.of
}

/**
 * The sheet of one installation, update or approval, over whatever page it was asked for on.
 *
 * It's one sheet with the whole review as long as somebody can still decide, and a smaller one from the yes on. Closing it takes nothing back.
 */
@Composable
fun InstallSheet(page: CatalogPage, pictures: Pictures, fonsos: List<KnownFonso>, means: Means, does: (OnCatalog) -> Unit, goes: (ToCatalog) -> Unit) {
    val sheet = page.sheet ?: return
    val of = remember(sheet, page, pictures, fonsos, means, does, goes) { OfSheet(sheet, page, pictures, fonsos, means, does, goes) }
    when (sheet.state) {
        State.Checking, State.Reviewing, State.Signing, is State.Failed -> ReviewSheet(of)
        State.Saving, is State.NoReply, State.NeverArrived, is State.Saved, is State.Refused, is State.NotSent -> OutcomeSheet(of)
    }
    if (sheet.text != null) TextSheet(of)
}

@Composable
private fun ReviewSheet(of: OfSheet) {
    OnlyThisWindow()
    val sheet = of.sheet
    val closes = { of.does(OnCatalog.CloseSheet) }
    // Another review is another text: it's read from its beginning. The same one stays where it is, whatever is ticked in it.
    val list = rememberPage(sheet.review?.digest)
    val scope = rememberCoroutineScope()
    var details by rememberSaveable { mutableStateOf<String?>(null) }
    var showsRows by rememberSaveable(sheet.rows?.id?.number) { mutableStateOf(false) }
    val rows = sheet.rows
    // The last one of the rows has to have been in sight before a yes counts, however few they are.
    val watches = if (rows == null || rows.onASheet) null else Watched("$ALLOWS ${rows.id.number}") { if (!rows.wasRead) of.does(OnCatalog.RowsWereRead(rows.id)) }
    val toFirstBox = { scope.launch { list.goTo(PLACE_OF_BOXES) }; Unit }
    ListSheet(
        closes, say(InstallWords.title(sheet.asked.what, sheet.asked.kind, of.computer)), state = list, isAboutOne = true, watches = watches,
        foot = { Seen(sheet) { seen -> Column { Foot(of, seen, closes, { showsRows = true }, toFirstBox) { scope.launch { list.goOn() } } } } },
    ) { review(of, { details = it }) }
    details?.let { DetailsSheet(of, it) { details = null } }
    if (showsRows && rows?.onASheet == true) RowsSheet(of) { showsRows = false }
}

/** The key of what the ticks allow, before its number. */
internal const val ALLOWS = "allows"

/** The boxes for more access stand right below the head of the review, where nobody can miss them. */
private const val PLACE_OF_BOXES = 1

@Composable
private fun Foot(of: OfSheet, seen: () -> Install, onClose: () -> Unit, onRows: () -> Unit, onBoxes: () -> Unit, goesOn: () -> Unit) {
    val sheet = of.sheet
    if (sheet.review != null) Yes(of, seen, onRows, onBoxes, goesOn)
    if (sheet.canCheckAgain) key("again") {
        MainButton(say(InstallWords.checkAgain()), { of.does(OnCatalog.CheckAgain) }, look = if (sheet.review == null) ButtonLook.Dark else ButtonLook.Plain)
    }
    key("cancel") { MainButton(say(InstallWords.cancel()), onClose, look = ButtonLook.Plain) }
}

/**
 * The yes. It stands there for every review, and where nobody can say it, it's pale and says why. It names exactly what was on the screen when the
 * finger went down.
 */
@Composable
private fun Yes(of: OfSheet, seen: () -> Install, onRows: () -> Unit, onBoxes: () -> Unit, goesOn: () -> Unit) {
    val sheet = of.sheet
    val words = say(InstallWords.yes(sheet.asked.what, of.computer, sheet.asksTwice, of.means))
    val opensRows = sheet.rows?.let { it.onASheet && !it.wasRead } == true && sheet.noYes == null
    if (sheet.waitsForTheEnd && !opensRows) Note(say(R.string.pkg_scroll_to_the_end))
    if (sheet.asksTwice && sheet.canSayYes) InstallWords.twiceNote(true, of.computer)?.let { Note(say(it)) }
    when {
        // The boxes say it themselves, and a tap leads to them.
        sheet.noYes == NoYes.AllowMoreAccess -> key("to the boxes") { MainButton(words, onBoxes, look = ButtonLook.Quiet, sign = Sign.Finger) }
        opensRows -> key("rows") { MainButton(words, onRows, look = if (isOver(sheet.yesReadyAt)) ButtonLook.Dark else ButtonLook.Quiet, sign = Sign.Finger) }
        // In the place of the yes, and another button: a finger that went down on it can't be lifted on the yes.
        sheet.waitsForTheEnd -> key("goes on") { MainButton(say(R.string.text_scroll), goesOn, look = ButtonLook.Quiet) }
        else -> key("yes") { TheYes(of, seen) }
    }
    if ((sheet.noYes as? NoYes.CannotSign)?.pale.needsLock) {
        MainButton(say(R.string.open_settings), { of.goes(ToCatalog.LockSettings) }, look = ButtonLook.Plain)
    }
}

private val Pale?.needsLock get() = (this as? Pale.NotHere)?.why == io.cortexkit.alfonso.bridge.approval.NotHere.NoScreenLock

@Composable
private fun TheYes(of: OfSheet, seen: () -> Install) {
    val sheet = of.sheet
    // A button that has only just appeared could come below a finger that wanted something else. Before this moment the core ignores a yes, and so
    // the button doesn't look ready either.
    val isReady = isOver(sheet.yesReadyAt)
    val why = InstallWords.noYes(sheet.noYes, sheet.review, of.computer)
    val press = when {
        sheet.state == State.Signing -> Press.UnderWay
        sheet.canSayYes -> Press.Yes
        // What it waits for stands below the ticks.
        sheet.noYes == NoYes.ReadingTicks -> Press.UnderWay
        why != null -> Press.Not(say(why))
        else -> Press.Unsure(say(R.string.cat_checking))
    }
    MainButton(
        say(InstallWords.yes(sheet.asked.what, of.computer, sheet.asksTwice, of.means)),
        {
            val drawn = seen()
            drawn.review?.let { of.does(OnCatalog.Yes(Drawn(drawn.version, drawn.choices, it.id, it.digest))) }
        },
        press, if (isReady || press != Press.Yes) ButtonLook.Dark else ButtonLook.Quiet, Sign.Finger,
    )
}

/** All that the ticks allow for good, when it's more than fits below them. The yes stands at its foot, and waits until the last row was in sight. */
@Composable
private fun RowsSheet(of: OfSheet, onClose: () -> Unit) {
    val rows = of.sheet.rows ?: return
    val state = rememberSheet(rows.id)
    val scope = rememberCoroutineScope()
    Sheet(
        onClose, say(R.string.install_you_allow), state = state, onEnd = { if (!rows.wasRead) of.does(OnCatalog.RowsWereRead(rows.id)) },
        foot = {
            if (rows.wasRead) Seen(of.sheet) { seen -> TheYes(of, seen) }
            else {
                Note(say(R.string.pkg_scroll_to_the_end))
                key("goes on") { MainButton(say(R.string.text_scroll), { scope.launch { state.goOn() } }, look = ButtonLook.Quiet) }
            }
            MainButton(say(InstallWords.cancel()), onClose, look = ButtonLook.Plain)
        },
    ) {
        (of.sheet.ticksAllow as? TicksAllow.These)?.let { Card { Allowed(it.permissions) } }
        of.sheet.line?.let { line -> Column(Modifier.padding(horizontal = 22.dp, vertical = 4.dp)) { Paragraph(say(InstallWords.line(line, of.computer)), Letters.Second) } }
    }
}

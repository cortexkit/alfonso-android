package io.cortexkit.alfonso.hiring

import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.features.HireOf
import io.cortexkit.alfonso.bridge.features.OnHiring
import io.cortexkit.alfonso.bridge.features.PlacesPage
import io.cortexkit.alfonso.bridge.features.ReadNow
import io.cortexkit.alfonso.bridge.hiring.PlaceKind
import io.cortexkit.alfonso.bridge.hiring.PlaceRow
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.HiringWords
import io.cortexkit.alfonso.words.R

/** Where the new Fonso would work, over the page that opened hiring. */
@Composable
fun HiringPlaces(
    page: PlacesPage, hires: List<HireOf>, does: (OnHiring) -> Unit, opensHire: (String) -> Unit, closes: () -> Unit,
) {
    val title = say(R.string.hire_a_fonso_title)
    // A few places should leave the menu in sight; a long list must only lay out the rows that are visible.
    if (page.rows.size + hires.size + page.computers.count { HiringWords.computerPlaceNote(it) != null } <= 8) {
        Sheet(closes, title, foot = { PlacesButtons(page, does, closes) }) {
            if (page.rows.isNotEmpty()) RowsCard { page.rows.forEach { PlaceLine(it, does) } }
            if (hires.isNotEmpty()) RowsCard { hires.forEach { HireLine(it, opensHire) } }
            page.computers.forEach { HiringWords.computerPlaceNote(it)?.let { note -> Note(say(note)) } }
            if (page.isEmpty()) Note(say(R.string.profile_no_places))
        }
    } else {
        ListSheet(closes, title, actions = {}) {
            rowsCard(page.rows, { row -> row.input().let { "place:${it.isWorkspace}:${it.computer.text}:${it.place}" } }) { PlaceLine(it, does) }
            rowsCard(hires, { "hire:${it.key}" }) { HireLine(it, opensHire) }
            for (computer in page.computers) HiringWords.computerPlaceNote(computer)?.let { note ->
                item("computer:${computer.key.text}") { Note(say(note)) }
            }
            item("buttons") { PlacesButtons(page, does, closes) }
        }
    }
}

private fun PlacesPage.isEmpty() = rows.isEmpty() && computers.none { HiringWords.computerPlaceNote(it) != null }

@Composable
private fun PlacesButtons(page: PlacesPage, does: (OnHiring) -> Unit, closes: () -> Unit) {
    if (page.isEmpty() || page.computers.any { it.read == ReadNow.NotRead || it.read == ReadNow.Away }) {
        MainButton(say(R.string.try_again), { does(OnHiring.Look) }, look = ButtonLook.Plain)
    }
    MainButton(say(R.string.cancel), closes, look = ButtonLook.Plain)
}

@Composable
private fun PlaceLine(row: PlaceRow, does: (OnHiring) -> Unit) {
    Row(
        say(HiringWords.placeTitle(row.place)), second = say(HiringWords.placeComputers(row)),
        start = Start.ASign(if (row.place.kind is PlaceKind.Project) Sign.Folder else Sign.People, Tone.Soft),
        end = if (row.canBeChosen) End.Arrow else null, onTap = if (row.canBeChosen) ({ does(row.input()) }) else null,
        press = if (row.canBeChosen) Press.Yes else Press.Not(say(R.string.hire_why_workspace_unset)),
    )
}

private fun PlaceRow.input() = when (val kind = place.kind) {
    is PlaceKind.Project -> OnHiring.Choose(computer, false, kind.id)
    is PlaceKind.Workspace -> OnHiring.Choose(computer, true, kind.id)
}

@Composable
private fun HireLine(hire: HireOf, opensHire: (String) -> Unit) =
    Row(say(HiringWords.hireRowNote(hire)), end = End.Arrow, onTap = { opensHire(hire.key) })

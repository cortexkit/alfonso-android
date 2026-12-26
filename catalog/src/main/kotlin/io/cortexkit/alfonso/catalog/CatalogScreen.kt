package io.cortexkit.alfonso.catalog

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.catalog.Filter
import io.cortexkit.alfonso.bridge.catalog.List as Listed
import io.cortexkit.alfonso.bridge.catalog.Note as CatalogNote
import io.cortexkit.alfonso.bridge.catalog.PackageId
import io.cortexkit.alfonso.bridge.catalog.Row as PackageOf
import io.cortexkit.alfonso.bridge.catalog.Switch
import io.cortexkit.alfonso.bridge.catalog.SwitchStatus
import io.cortexkit.alfonso.bridge.catalog.View
import io.cortexkit.alfonso.bridge.features.CatalogPage
import io.cortexkit.alfonso.bridge.features.OnCatalog
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.Chips
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.InSight
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PackageRow
import io.cortexkit.alfonso.ui.PageState
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Pull
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.SearchField
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.CatalogWords
import io.cortexkit.alfonso.words.R
import kotlinx.coroutines.delay

/**
 * The catalog: everything that a Fonso can get, whether a computer has it already or not.
 *
 * @param page null while the core has said nothing.
 * @param view what the person looks for. The page itself doesn't say it, so whoever opens it remembers the last one that this page has given out.
 * @param state how far it's scrolled. It's kept while a package lies over the list.
 */
@Composable
fun CatalogScreen(page: CatalogPage?, view: View, pictures: Pictures, does: (OnCatalog) -> Unit, goes: (ToCatalog) -> Unit, state: PageState = rememberPage()) {
    val list = page?.list
    val rows = list?.rows.orEmpty()
    InSight(state) { keys ->
        val seen = keys.toHashSet()
        val inSight = rows.filter { keyOf(it.id) in seen }.map { it.id }
        does(OnCatalog.InSight(inSight))
        // At the beginning of the page nothing has to be found again.
        val top = inSight.firstOrNull().takeIf { SEARCH !in seen }
        if (top != view.top) does(OnCatalog.Looks(view.copy(top = top)))
    }
    val isLate = isLate(list?.notes?.any { it is CatalogNote.Checking } == true)
    val clock = clock()
    Page(
        say(R.string.menu_catalog), { goes(ToCatalog.Back) }, say(R.string.page_back), state = state, hasCome = list != null,
        pull = Pull(say(R.string.quotas_refresh), list?.public?.isReading == true && rows.isNotEmpty()) { does(OnCatalog.TryAgain) },
    ) {
        list ?: return@Page
        item(SEARCH) { SearchField(say(R.string.cat_search), view.search, { does(OnCatalog.Looks(View(view.filter, it, null))) }) }
        if (list.switch != null) item("switch") { AutomaticUpdates(list.switch!!, does) }
        item("filters") {
            Box(Modifier.padding(bottom = 4.dp)) {
                Chips(Filter.entries.map { say(CatalogWords.filter(it)) }, setOf(view.filter.ordinal), { does(OnCatalog.Looks(View(Filter.entries[it], view.search, null))) }, isFilter = true)
            }
        }
        if (rows.isEmpty()) {
            item("nothing") { Nothing(list, view, does) }
        } else {
            list.public.trouble?.let {
                for (words in CatalogWords.publicNotes(list.public) + listOfNotNull(CatalogWords.readAt(list.public, clock))) note(say(words))
            }
            rowsCard(rows, { keyOf(it.id) }) { APackage(it, pictures) { goes(ToCatalog.Package(it.id)) } }
            if (list.public.trouble == null && list.public.isPartial) note(say(R.string.cat_public_partial))
        }
        // Each computer that hasn't answered is named, and those that are still being asked only once it takes long.
        val notes = list.notes.filter { it !is CatalogNote.Checking || isLate }.map { CatalogWords.note(it, clock) }.distinct()
        for (words in notes) note(say(words))
        val canTryAgain = rows.isNotEmpty() && (list.public.trouble != null || list.notes.any { it is CatalogNote.Silent || it is CatalogNote.Unreadable })
        if (canTryAgain) item("again") { Box(Modifier.padding(horizontal = 24.dp)) { TextLink(say(R.string.try_again), { does(OnCatalog.TryAgain) }) } }
    }
}

private const val SEARCH = "search"

/** Unique among all packages: one name can stand for two kinds. */
private fun keyOf(id: PackageId) = "package ${id.kind} ${id.name}"

@Composable
private fun APackage(row: PackageOf, pictures: Pictures, onTap: () -> Unit) {
    val by = CatalogWords.publisher(row.publisher)
    PackageRow(
        pictures.sign(row.kind, row.picture), say(CatalogWords.title(row.title)), onTap,
        by?.let { publisher(say(it), row.publisher?.isCertified == true) } ?: CatalogWords.scope(row.title)?.let { publisher(say(it), false) },
        CatalogWords.summary(row)?.let { say(it) }, CatalogWords.rowDetail(row)?.let { say(it) }, CatalogWords.updateLabel(row.update)?.let { say(it) },
    )
}

/**
 * The switch that counts for all computers. It stands where a computer says and never where the finger has put it. Where nobody knows how it
 * stands there's no switch at all, because one that looks off would be a lie.
 */
@Composable
private fun AutomaticUpdates(switch: Switch, does: (OnCatalog) -> Unit) = RowsCard {
    val title = say(R.string.cat_switch_title)
    val status = CatalogWords.switchStatus(switch)?.let { say(it) }
    val on = switch.on
    if (on == null) Row(title, second = status ?: say(R.string.cat_switch_unavailable))
    else {
        val seen = switch.tap
        val press = when {
            seen != null -> Press.Yes
            switch.status == SwitchStatus.Checking -> Press.UnderWay
            else -> Press.Not(say(R.string.cat_switch_unavailable))
        }
        ActionRow(title, Action.Switch(on, press) { if (seen != null) does(OnCatalog.TapSwitch(seen, it)) }, note = status.takeIf { press !is Press.Not || switch.status != SwitchStatus.Unavailable }, noteTone = Tone.Soft)
    }
    Column(Modifier.padding(horizontal = 16.dp, vertical = 12.dp), Arrangement.spacedBy(8.dp)) {
        Paragraph(say(R.string.cat_switch_scope), Letters.Small)
        Paragraph(say(R.string.cat_switch_access), Letters.Small)
    }
}

/** What stands in place of the list: that it's being read, why there is none, or that nothing fits. */
@Composable
private fun Nothing(list: Listed, view: View, does: (OnCatalog) -> Unit) {
    val why = CatalogWords.empty(list, view.search)
    when {
        why != null -> Empty(say(why), Sign.Box)
        list.public.trouble != null -> Empty(say(CatalogWords.publicNotes(list.public).first()), Sign.Away) {
            SmallButton(say(R.string.try_again), { does(OnCatalog.TryAgain) }, if (list.public.isReading) Press.UnderWay else Press.Yes)
        }
        else -> Waiting(say(R.string.cat_public_reading))
    }
}

/** True once something has gone on for three seconds. A computer usually answers before that, and then nobody has to read that it was asked. */
@Composable
private fun isLate(goesOn: Boolean): Boolean {
    var isLate by remember(goesOn) { mutableStateOf(false) }
    if (goesOn) LaunchedEffect(Unit) {
        delay(3_000)
        isLate = true
    }
    return isLate
}

package io.cortexkit.alfonso.permissions

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row as Across
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.OnPermissions
import io.cortexkit.alfonso.bridge.PermissionsForm
import io.cortexkit.alfonso.bridge.PermissionsFound
import io.cortexkit.alfonso.bridge.PermissionsShown
import io.cortexkit.alfonso.bridge.permissions.HolderKey
import io.cortexkit.alfonso.bridge.permissions.HolderRow
import io.cortexkit.alfonso.bridge.permissions.Note
import io.cortexkit.alfonso.bridge.permissions.OtherRow
import io.cortexkit.alfonso.bridge.permissions.RowKey
import io.cortexkit.alfonso.bridge.permissions.WentBackNotice
import io.cortexkit.alfonso.ui.Button44
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.SearchField
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SignOf
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tabs
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.id
import io.cortexkit.alfonso.ui.things.named
import io.cortexkit.alfonso.ui.things.rememberOffers
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.PermissionWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.bridge.permissions.Page as Holders

/** Where the pages of the permissions lead. */
sealed interface ToPermissions {
    data object Back : ToPermissions

    /** What was answered before, the other tab of the same page. */
    data object History : ToPermissions

    /**
     * What one holder may do.
     *
     * @property row the one that somebody wants to see there: the refusal that keeps another permission from counting.
     */
    data class Holder(val key: HolderKey, val row: RowKey? = null) : ToPermissions
}

/**
 * Who may do something without asking, and the search through all of it.
 *
 * @param shown [PermissionsShown.Holders] or [PermissionsShown.Search]. Null while the core has said nothing.
 * @param faces the pictures of the Fonsos that this phone knows. The rows of the core have none.
 */
@Composable
fun PermissionsScreen(shown: PermissionsShown?, faces: Map<FonsoId, Face>, does: (OnPermissions) -> Unit, goes: (ToPermissions) -> Unit) {
    val page = (shown as? PermissionsShown.Holders)?.page
    val found = (shown as? PermissionsShown.Search)?.found
    val checkedAt = page?.checkedAt ?: found?.checkedAt
    // The same one for every page that comes, because each card takes it and would be made anew with another one.
    val leads = remember(goes) { { other: OtherRow -> goes(ToPermissions.Holder(other.holder, other.row)) } }
    val hasHistory = rememberOffers().has(AppPart.History)
    Page(say(R.string.perm_title), { goes(ToPermissions.Back) }, say(R.string.page_back), hasCome = page != null || found != null) {
        if (hasHistory) item("tabs") {
            Box(Modifier.padding(bottom = 6.dp)) {
                Tabs(listOf(say(R.string.history_allowed_now), say(R.string.history_title)), 0, { if (it == 1) goes(ToPermissions.History) })
            }
        }
        item("intro") { timed { now -> PermissionWords.intro(checkedAt, now) }?.let { Note(it) } }
        for (notice in page?.wentBack.orEmpty()) item("went back ${notice.computer.key}") { WentBackCard(notice, does) }
        // It stays the same piece in both forms, so that somebody can go on writing while the list below becomes another one.
        item("search") {
            SearchField(
                say(R.string.perm_search), found?.text.orEmpty(),
                onType = { does(OnPermissions.Look(if (it.isBlank()) PermissionsForm.Holders else PermissionsForm.Search(it))) },
            )
        }
        said(page?.said ?: found?.said.orEmpty(), does)
        if (page != null) holders(page, faces, goes)
        if (found != null) found(found, faces, does, goes, leads)
        // That no computer has answered yet is said by the wheel already.
        val isReading = page != null && page.holders.isEmpty() && !page.nothing && areBeingRead(page.notes)
        if (isReading) item("reading") { Waiting(say(PermissionWords.empty(false))) } else unknown(page?.notes ?: found?.notes.orEmpty())
    }
}

@Composable
private fun WentBackCard(notice: WentBackNotice, does: (OnPermissions) -> Unit) {
    val clock = clock()
    val words = timed { now -> PermissionWords.wentBack(notice, clock, now) } ?: return
    Card {
        Across(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            Box(Modifier.padding(top = 2.dp)) { SignOf(Sign.Warning, 18.dp, Tone.Amber) }
            Column {
                Paragraph(words)
                if (notice.canDismiss) Button44(say(R.string.perm_went_back_dismiss), {
                    does(OnPermissions.DismissWentBack(notice.computer.key, notice.noticedAtMs))
                })
            }
        }
    }
}

private fun PageScope.holders(page: Holders, faces: Map<FonsoId, Face>, goes: (ToPermissions) -> Unit) {
    val (fonsos, others) = page.holders.partition { it.key.isOfFonsos }
    for ((heading, holders) in listOf(R.string.perm_heading_fonsos to fonsos, R.string.perm_heading_other to others)) {
        if (holders.isEmpty()) continue
        section(say(heading))
        rowsCard(holders, { "holder ${keyOf(it.key)}" }) { HolderLine(it, faces[it.key.fonso], goes) }
    }
    if (page.holders.isEmpty() && page.nothing) item("empty") { Empty(say(PermissionWords.empty(true)), Sign.Hand) }
}

private fun PageScope.found(
    found: PermissionsFound, faces: Map<FonsoId, Face>, does: (OnPermissions) -> Unit, goes: (ToPermissions) -> Unit, leads: (OtherRow) -> Unit,
) {
    if (found.found.isEmpty()) item("empty") { Empty(say(PermissionWords.noMatch(found.text)), Sign.Search) }
    for (one in found.found) {
        val holder = one.holder
        item("holder ${keyOf(holder.key)}") { RowsCard { HolderLine(holder, faces[holder.key.fonso], goes) } }
        permissions(one.rows, holder.name, does, leads)
    }
}

/** One row of the first level. For a Fonso its number stands below the name, for a group at the end. */
@Composable
private fun HolderLine(holder: HolderRow, face: Face?, goes: (ToPermissions) -> Unit) {
    val leads = { goes(ToPermissions.Holder(holder.key)) }
    val count = say(PermissionWords.count(holder))
    val fonso = holder.named(face)
    if (fonso != null) return Row(fonso, count, End.Arrow, leads)
    val sign = Start.ASign(signOf(holder.key), Tone.Soft, isAsWideAsFace = true)
    val name = say(PermissionWords.holder(holder))
    val id = if (holder.needsId) holder.key.id?.let(::exact) else null
    if (holder.key.isOfFonsos) Row(name, id ?: count, sign, End.Arrow, leads, note = if (id == null) null else count, noteTone = Tone.Soft)
    else Row(
        name, id, sign, End.Value(own(holder.count.toString()), Tone.Faint) + End.Arrow, leads,
        note = PermissionWords.holderNote(holder)?.let { say(it) }, noteTone = Tone.Soft,
    )
}

/** Whether a holder stands under "Fonsos": one, all of them, or all that work in a project. */
private val HolderKey.isOfFonsos get() = when (this) {
    is HolderKey.Fonso, is HolderKey.FonsoAndWorkers, HolderKey.AnyFonso, is HolderKey.Project -> true
    HolderKey.Modules, is HolderKey.Installed, HolderKey.Programs, HolderKey.Flows, HolderKey.Yours, HolderKey.Others -> false
}

/** The Fonso itself, for its face. */
val HolderKey.fonso: FonsoId? get() = when (this) {
    is HolderKey.Fonso -> fonso
    is HolderKey.FonsoAndWorkers -> fonso
    else -> null
}

private fun signOf(holder: HolderKey) = when (holder) {
    is HolderKey.Fonso, is HolderKey.FonsoAndWorkers, HolderKey.AnyFonso -> Sign.People
    is HolderKey.Project -> Sign.Folder
    HolderKey.Modules -> Sign.Gear
    is HolderKey.Installed -> Sign.Plug
    HolderKey.Programs -> Sign.Computer
    HolderKey.Flows -> Sign.Flow
    HolderKey.Yours -> Sign.Person
    HolderKey.Others -> Sign.Key
}

/** A text of its own for each holder. Android keeps the places of a list as texts and can't keep a type of ours. */
private fun keyOf(holder: HolderKey): String = when (holder) {
    is HolderKey.Fonso -> "fonso ${holder.fonso.text}"
    is HolderKey.FonsoAndWorkers -> "workers ${holder.fonso.text}"
    is HolderKey.Project -> "project ${holder.folder}"
    is HolderKey.Installed -> "installed ${holder.text}"
    HolderKey.AnyFonso -> "any"
    HolderKey.Modules -> "modules"
    HolderKey.Programs -> "programs"
    HolderKey.Flows -> "flows"
    HolderKey.Yours -> "yours"
    HolderKey.Others -> "others"
}

/** No computer has answered since the page was opened, and none has said that it can't. */
internal fun areBeingRead(notes: List<Note>) = notes.all { it is Note.NotYetRead }

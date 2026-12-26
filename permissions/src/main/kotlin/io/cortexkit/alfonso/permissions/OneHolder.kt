package io.cortexkit.alfonso.permissions

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.OnPermissions
import io.cortexkit.alfonso.bridge.permissions.HolderPage
import io.cortexkit.alfonso.bridge.permissions.OtherRow
import io.cortexkit.alfonso.bridge.permissions.RowKey
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.id
import io.cortexkit.alfonso.ui.things.named
import io.cortexkit.alfonso.words.PermissionWords
import io.cortexkit.alfonso.words.R
import kotlinx.coroutines.launch

/**
 * What one holder may do without asking, each with where it counts and the way to end it.
 *
 * @param page null while the core has said nothing about it.
 * @param face the picture of the Fonso, if it's one that this phone knows.
 * @param row where the page begins, when another page has led to this permission.
 */
@Composable
fun HolderScreen(page: HolderPage?, face: Face?, row: RowKey?, does: (OnPermissions) -> Unit, goes: (ToPermissions) -> Unit) {
    val state = rememberPage()
    val scope = rememberCoroutineScope()
    val holder = page?.holder
    val about = holder?.named(face)
    val id = page?.shownId

    var isThere by rememberSaveable(row?.text) { mutableStateOf(row == null) }
    val place = if (isThere) null else row?.let { page?.placeOf(it) }
    if (place != null) LaunchedEffect(Unit) {
        state.goTo(place)
        isThere = true
    }
    // The same one for every page that comes, because each card takes it and would be made anew with another one.
    val now by rememberUpdatedState(page)
    val leads = remember(goes) {
        { other: OtherRow ->
            val here = now?.takeIf { it.holder.key == other.holder }?.placeOf(other.row)
            if (here == null) goes(ToPermissions.Holder(other.holder, other.row)) else scope.launch { state.goTo(here) }
            Unit
        }
    }
    Page(
        if (about == null) holder?.let { say(PermissionWords.holder(it)) } else null, { goes(ToPermissions.Back) }, say(R.string.page_back),
        about, state = state, hasCome = page != null,
    ) {
        if (page == null) return@Page
        if (id != null) item("id") {
            Column(Modifier.padding(start = 24.dp, end = 24.dp, bottom = 14.dp)) {
                Paragraph(exact(id), Letters.Code, Tone.Soft)
                PermissionWords.holderNote(page.holder)?.let { Paragraph(say(it), Letters.Meta, Tone.Soft) }
            }
        }
        said(page.said, does)
        for (all in page.confirmAll) item("confirm ${all.computer.key.text}") {
            val heading = PermissionWords.confirmAll(all)
            RowsCard {
                ActionRow(
                    say(heading.title), Action.Button(say(R.string.perm_confirm_all)) { does(OnPermissions.PressConfirmAll(page.holder.key, all.computer.key)) },
                    heading.text?.let { say(it) },
                )
            }
        }
        permissions(page.rows, page.holder.name, does, leads)
        if (page.rows.isEmpty()) {
            // That no computer has answered yet is said by the wheel already.
            if (page.checkedAt == null && areBeingRead(page.notes)) return@Page item("reading") { Waiting(say(PermissionWords.empty(false))) }
            item("empty") { Empty(say(PermissionWords.none(page)), Sign.Hand) }
        }
        unknown(page.notes)
    }
}

/** The id of the holder, where its name doesn't say who it is. */
private val HolderPage.shownId get() = if (holder.needsId) holder.key.id else null

/** The place of a permission among the pieces of the page. Null when it isn't there any more. */
private fun HolderPage.placeOf(row: RowKey): Int? {
    val above = (if (shownId == null) 0 else 1) + said.size + confirmAll.size
    return rows.indexOfFirst { it.key == row }.takeIf { it >= 0 }?.plus(above)
}

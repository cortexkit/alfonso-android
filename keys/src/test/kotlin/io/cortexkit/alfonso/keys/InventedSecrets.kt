package io.cortexkit.alfonso.keys

import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.features.SecretsFonso
import io.cortexkit.alfonso.bridge.features.SecretsPage
import io.cortexkit.alfonso.bridge.secrets.AddressField
import io.cortexkit.alfonso.bridge.secrets.At
import io.cortexkit.alfonso.bridge.secrets.Card
import io.cortexkit.alfonso.bridge.secrets.ChangeBlocked
import io.cortexkit.alfonso.bridge.secrets.Delete
import io.cortexkit.alfonso.bridge.secrets.Destination
import io.cortexkit.alfonso.bridge.secrets.Elsewhere
import io.cortexkit.alfonso.bridge.secrets.Field
import io.cortexkit.alfonso.bridge.secrets.FormPage
import io.cortexkit.alfonso.bridge.secrets.Holder
import io.cortexkit.alfonso.bridge.secrets.KeepOffer
import io.cortexkit.alfonso.bridge.secrets.Keeping
import io.cortexkit.alfonso.bridge.secrets.Kept
import io.cortexkit.alfonso.bridge.secrets.Lasts
import io.cortexkit.alfonso.bridge.secrets.OnOther
import io.cortexkit.alfonso.bridge.secrets.Page
import io.cortexkit.alfonso.bridge.secrets.Place
import io.cortexkit.alfonso.bridge.secrets.PlaceKind
import io.cortexkit.alfonso.bridge.secrets.Program
import io.cortexkit.alfonso.bridge.secrets.Row
import io.cortexkit.alfonso.bridge.secrets.RowState
import io.cortexkit.alfonso.bridge.secrets.Saving
import io.cortexkit.alfonso.bridge.secrets.SealedField
import io.cortexkit.alfonso.bridge.secrets.SecretKind
import io.cortexkit.alfonso.bridge.secrets.Sheet
import io.cortexkit.alfonso.bridge.secrets.Shown
import io.cortexkit.alfonso.bridge.secrets.TextField
import io.cortexkit.alfonso.bridge.secrets.TextTrouble
import io.cortexkit.alfonso.bridge.secrets.Used

// What the core would say of the secrets, with the invented names of the approved pictures.

internal val atHome = At(home.key, "home-pc")
internal val atStudio = At(studio.key, "studio")
internal val atLaptop = At(ComputerKey("laptop"), "mila-laptop")

private fun fonso(id: String, name: String) = SecretsFonso(FonsoId(id), name, "Harbour", Face("$id.png", null))
internal val fonsos = listOf(fonso("juniper", "Juniper"), fonso("moss", "Moss"), fonso("tally", "Tally"), fonso("harbour", "Harbour"))

internal fun may(
    fonso: String, workers: Boolean = false, lasts: Lasts = Lasts.UntilRevoked, usedAt: Long? = null, state: RowState = RowState.Active, canRevoke: Boolean = true, on: At = atHome,
    program: Program? = null, endsAt: Long? = null,
) = Row(rowKey(fonso, on.key.text), Holder.Fonso(FonsoId(fonso), workers), lasts, endsAt, false, usedAt, emptyList(), false, program, state, canRevoke)

internal val flow = Row(rowKey("daily", "home"), Holder.Automation("daily-prices", 2), Lasts.Version, null, false, null, listOf("GET"), false, null, RowState.Active, false)

/** What the card offers about where the secret is kept. The approved pictures of the list are older than that. */
internal val nothing = Keeping(KeepOffer.Nothing, Allowed.No(ChangeBlocked.NotOffered), null)
internal val choose = Keeping(KeepOffer.Choose, Allowed.Yes, null)
internal val notNow = Delete.NotNow(ChangeBlocked.NoAnswer)

internal val townLogin = Card(cardKey("town-login"), SecretKind.Login, Used.Login(listOf("https://town.example")), null, null, false, false, emptyList(), emptyList(), emptyList(), 0, nothing, Delete.Offered)

internal class Secrets(now: Long) {
    val juniper = may("juniper", workers = true, usedAt = now - 2 * HOUR)
    val printer = Card(
        cardKey("printer-api"), SecretKind.Key, Used.Key(listOf(Destination("api.harbour-print.example", "/v1", null)), Place.Header("X-Api-Key")), null, null, false, false, emptyList(), listOf(juniper, flow),
        emptyList(), 0, nothing, Delete.Offered,
    )
    val shown = Shown(now, false, listOf(printer, townLogin), emptyList(), emptyList(), emptyList(), 0, false)
    private val others = listOf(
        OnOther(atStudio, false, listOf(may("moss", on = atStudio), may("tally", lasts = Lasts.Day, state = RowState.Removing, canRevoke = false, on = atStudio)), 0),
        OnOther(atLaptop, true, listOf(may("harbour", state = RowState.NotConfirmed, on = atLaptop)), 0),
    )
    val elsewhere = Elsewhere("tide-tables", listOf(OnOther(atStudio, false, listOf(may("moss", on = atStudio)), 0)))
    val everywhere = shown.copy(cards = listOf(printer.copy(here = listOf(juniper), others = others)), elsewhere = listOf(elsewhere, Elsewhere("harbour-mail", others)))
}

internal fun list(shown: Shown?) = Page(Kept.At(atHome, true), emptyList(), emptyList(), null, emptyList(), shown, false, null, true, emptyList(), null)

internal fun secrets(list: Page?, search: String = "", sheet: Sheet? = null, cantSign: NotHere? = null) =
    SecretsPage(list, search, sheet, fonsos, listOf(home, studio).map { it.key to ComputerName(it.name, it.mark) } + (atLaptop.key to ComputerName("mila-laptop", null)), cantSign, emptyList(), emptyList())

internal fun text(text: String, trouble: TextTrouble? = null) = TextField(text, trouble)
internal fun sealed(field: Field, isFilled: Boolean = false) = SealedField(field, isFilled, null, null, false, false)

internal val form = FormPage(
    sheetId(3), atHome, SecretKind.Key, text("printer-api"), listOf(AddressField(text("api.harbour-print.example"), text("/v1"), null)), true, false, PlaceKind.Header, text("X-Api-Key"),
    listOf(text("")), true, listOf(sealed(Field.Key, true)), true, Saving.Editing(null), null,
)
internal val emptyForm = form.copy(name = text(""), addresses = listOf(AddressField(text(""), text(""), null)), place = PlaceKind.Bearer, placeName = text(""), sealed = listOf(sealed(Field.Key)), canSave = false)

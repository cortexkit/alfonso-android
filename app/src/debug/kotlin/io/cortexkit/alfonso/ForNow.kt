package io.cortexkit.alfonso

import android.app.Activity
import android.content.Intent
import androidx.activity.compose.BackHandler
import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.bridge.AppFacts
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.HomePage
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.NeedsKey
import io.cortexkit.alfonso.bridge.OnLeaving
import io.cortexkit.alfonso.bridge.devices.Approvals
import io.cortexkit.alfonso.bridge.devices.Key
import io.cortexkit.alfonso.bridge.features.ConnectionsAt
import io.cortexkit.alfonso.bridge.join.Proof
import io.cortexkit.alfonso.bridge.join.ProofReason
import io.cortexkit.alfonso.bridge.setup.Place
import io.cortexkit.alfonso.flows.RunScreen
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.SettingsPage
import io.cortexkit.alfonso.navigation.Sheet
import io.cortexkit.alfonso.pairing.ApprovalsScreen
import io.cortexkit.alfonso.pairing.Checks
import io.cortexkit.alfonso.pairing.NotConfirmedScreen
import io.cortexkit.alfonso.pairing.NotificationsScreen
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.named
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R

/** A page that the app itself shows only under some condition, with made-up values. */
private enum class Shown(val title: String) {
    Writing("The message bar"),
    Notifications("Before Android asks about notifications"),
    Approvals("Before the approval key"),
    NoFinger("Android 10 without a finger"),
    NotConfirmed("The only computer doesn’t trust the phone"),
    Photo("A photo, and drawing on it"),
    Sheet("An empty sheet to draw on"),
    Run("How a consult ran"),
    CallWithCamera("A call with the camera"),
    CallOver("A call that couldn’t begin"),
    Conversation("A call that is over"),
}

// What only a debug build has. The texts are only for those who build the app, so they aren't in `words/`.

internal const val hasListOfPages = true

/** The two pages at the sides of the board. A release has none of them as long as the chat is missing. */
/** For scripts/hang-test.py, which looks at the app from outside. */
@Composable
internal fun LogsForScripts(core: Core) {
    val app by core.pages.app.collectAsStateWithLifecycle()
    val home by core.pages.home.collectAsStateWithLifecycle()
    val bell by core.pages.bell.collectAsStateWithLifecycle()
    LaunchedEffect(app, home, bell) { demoLines(app, home, bell) }
}

/** What the home page opens that isn't a page of the app: the list of all of them, or the empty place of one. */
@Composable
internal fun ForNow(what: String, core: Core, navigator: Navigator, facts: AppFacts?, home: HomePage?, onClose: () -> Unit) {
    if (what == LIST_OF_PAGES) ListOfPages(core, navigator, facts, home, onClose)
    else Page(own(what), onClose, say(R.string.page_back)) { note(own("Not built yet")) }
}

private fun Activity.sharesLink() = startActivity(
    Intent(Intent.ACTION_SEND, null, this, ShareActivity::class.java).setType("text/plain")
        .putExtra(Intent.EXTRA_SUBJECT, "Tide table for December").putExtra(Intent.EXTRA_TEXT, "https://harbour.example/tides/2026-12"),
)

/** All pages that are built, with the demo's world behind them. It's behind a long press on the menu's button. */
@Composable
private fun ListOfPages(core: Core, navigator: Navigator, facts: AppFacts?, home: HomePage?, onClose: () -> Unit) {
    var shown by rememberSaveable { mutableStateOf<Shown?>(null) }
    val bell by core.pages.bell.collectAsStateWithLifecycle()
    var document by rememberSaveable { mutableStateOf<String?>(null) }
    document?.let { return SampleDocument(it) { document = null } }
    var step by rememberSaveable { mutableStateOf<String?>(null) }
    val closes = { shown = null }
    if (shown != null) BackHandler(onBack = closes)
    when (shown) {
        Shown.Writing -> return WritingForNow(core, navigator, home)
        Shown.Notifications -> return NotificationsScreen(closes, closes)
        Shown.Approvals -> return ApprovalsScreen(Approvals(Key.ToSetUp, false, null), Checks.With(Means.Fingerprint), { core.command(Kind.Account(it)) }, closes, closes)
        Shown.NoFinger -> return ApprovalsScreen(Approvals(Key.ToSetUp, false, null), Checks.NoFinger, {}, closes, closes)
        Shown.NotConfirmed -> return NotConfirmedScreen(Proof.NotAccepted(ProofReason.Unlocked), facts?.computers?.firstOrNull()?.name ?: return, closes)
        Shown.Run -> return RunScreen(MadeUpRun.page(core.timeOfDay()), {}) { closes() }
        Shown.Photo, Shown.Sheet -> return TryDrawing(shown == Shown.Sheet, closes)
        Shown.CallWithCamera, Shown.CallOver, Shown.Conversation -> return MadeUpCall(shown == Shown.CallOver, shown == Shown.Conversation, closes)
        null -> Unit
    }
    val activity = LocalActivity.current
    val callPlace = (LocalContext.current.applicationContext as AlfonsoApplication).screens.callPlace
    val calls by core.pages.calls.collectAsStateWithLifecycle()
    Page(own("Alfonso debug"), onClose, say(R.string.page_back)) {
        section(own("Pages"))
        item("pages") {
            RowsCard {
                Row(say(R.string.scan_title), start = Start.ASign(Sign.Plus), end = End.Arrow, onTap = { navigator.open(Destination.AddComputer) })
                Row(own("Connections"), start = Start.ASign(Sign.Link), end = End.Arrow, onTap = { navigator.open(Destination.Connections(ConnectionsAt.List)) })
                // Only a Fonso's own page knows the id of its project, so this one shows what stands there for an id that the computer doesn't have.
                home?.rows?.firstNotNullOfOrNull { row -> row.on?.let { computer -> row.project?.let { Destination.Project(computer, it) } } }?.let { project ->
                    Row(own("A project"), start = Start.ASign(Sign.Folder), end = End.Arrow, onTap = { navigator.open(project) })
                }
                Row(say(R.string.setup_hire_fonso), start = Start.ASign(Sign.Plus), end = End.Arrow, onTap = { onClose(); navigator.open(Destination.Hiring()) })
                Row(say(R.string.budgets_title), end = End.Arrow, onTap = { navigator.open(Destination.Budgets) })
                Row(say(R.string.quotas_title), end = End.Arrow, onTap = { navigator.open(Destination.Quotas) })
                Row(say(R.string.bell_title), start = Start.ASign(Sign.Bell), end = End.Arrow, onTap = { navigator.open(Sheet.Bell) })
                Row(say(R.string.history_title), start = Start.ASign(Sign.Clock), end = End.Arrow, onTap = { navigator.open(Destination.History(null)) })
                Row(own("Permissions"), start = Start.ASign(Sign.Hand), end = End.Arrow, onTap = { navigator.open(Destination.Permissions()) })
                Row(say(R.string.set_delete), start = Start.ASign(Sign.Bin), end = End.Arrow, onTap = { navigator.open(Destination.Settings(SettingsPage.DeleteAccount)) })
                Row(own("Sign out"), start = Start.ASign(Sign.PhoneOff), end = End.Arrow, onTap = { core.command(Kind.Leave(OnLeaving.Ask)) })
                Row(own("A link that another app shares"), start = Start.ASign(Sign.Share), end = End.Arrow, onTap = { activity?.sharesLink() })
                for (one in sampleDocuments) Row(own(one), start = Start.ASign(Sign.File), end = End.Arrow, onTap = { document = one })
                for (one in sampleSteps) Row(own(one), start = Start.ASign(Sign.Terminal), end = End.Arrow, onTap = { step = one })
                for (one in Shown.entries) Row(own(one.title), end = End.Arrow, onTap = { shown = one })
            }
        }
        section(own("Call"), calls?.facts?.canBeCalled?.size?.toLong())
        rowsCard(home?.rows.orEmpty().filter { it.fonso in calls?.facts?.canBeCalled.orEmpty() }, { "call ${it.fonso.text}" }) { Row(it.named(), end = End.Arrow, onTap = { callPlace.begins(it.fonso) }) }
        section(own("Remove a computer"), facts?.computers?.size?.toLong())
        rowsCard(facts?.computers.orEmpty(), { "computer ${it.key.text}" }) { one ->
            Row(one.named(), end = End.Arrow, onTap = { core.command(Kind.Unpair(OnLeaving.Ask), computer = one.key) })
        }
        section(own("Behind the chat with"), home?.rows?.size?.toLong())
        rowsCard(home?.rows.orEmpty(), { "fonso ${it.fonso.text}" }) {
            Row(it.named(), second = own("${it.mood} · ${it.standing}"), end = End.Arrow, onTap = { navigator.open(Destination.Behind(it.fonso, Place.Team)) })
        }
        val approvals = bell?.rows.orEmpty().mapNotNull { row -> (row.key as? NeedsKey.Approval)?.let { it.approval to row } }
        section(own("Approvals"), approvals.size.toLong())
        rowsCard(approvals, { (key, _) -> "approval ${key.computer.text} ${key.id.text}" }) { (key, row) ->
            Row(own("${row.words}"), end = End.Arrow, onTap = { navigator.open(Destination.Approval(key.computer, key.id)) })
        }
    }
    step?.let { SampleStep(it) { step = null } }
}

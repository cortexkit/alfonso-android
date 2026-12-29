package io.cortexkit.alfonso.flows

import androidx.activity.ComponentActivity
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.automations.Action
import io.cortexkit.alfonso.bridge.automations.Approval
import io.cortexkit.alfonso.bridge.automations.Began
import io.cortexkit.alfonso.bridge.automations.CameFrom
import io.cortexkit.alfonso.bridge.automations.Card
import io.cortexkit.alfonso.bridge.automations.Details
import io.cortexkit.alfonso.bridge.automations.Fires
import io.cortexkit.alfonso.bridge.automations.FiresOn
import io.cortexkit.alfonso.bridge.automations.Full
import io.cortexkit.alfonso.bridge.automations.Hold
import io.cortexkit.alfonso.bridge.automations.Install
import io.cortexkit.alfonso.bridge.automations.InstallState
import io.cortexkit.alfonso.bridge.automations.KeptBy
import io.cortexkit.alfonso.bridge.automations.KeyNeeded
import io.cortexkit.alfonso.bridge.automations.Maker
import io.cortexkit.alfonso.bridge.automations.Offer
import io.cortexkit.alfonso.bridge.automations.Outcome
import io.cortexkit.alfonso.bridge.automations.PersonaName
import io.cortexkit.alfonso.bridge.automations.Refusal
import io.cortexkit.alfonso.bridge.automations.Run
import io.cortexkit.alfonso.bridge.automations.Sheet
import io.cortexkit.alfonso.bridge.automations.Standing
import io.cortexkit.alfonso.bridge.automations.Tapped
import io.cortexkit.alfonso.bridge.automations.Update
import io.cortexkit.alfonso.bridge.automations.Weekday
import io.cortexkit.alfonso.bridge.features.OnAutomations
import io.cortexkit.alfonso.bridge.features.RunExplanation
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.keys.ServiceKeySheet
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.things.TroubleActions
import org.junit.Assert.assertEquals
import org.junit.Test

/** One flow: its sheet while it runs, paused, and in every other state, and the question before it's uninstalled. */
class FlowSheetTest : ScreenTest() {
    private val runs = listOf(
        Run("r2", Began.Event(their("pull_request")), AT - 5 * MINUTE, AT - 4 * MINUTE, Outcome.Succeeded, null), Run("r1", Began.Event(their("check_run")), AT - 2 * HOUR, AT - 2 * HOUR, Outcome.Failed, null),
    )
    private val plain = Full(null, null, runs, emptyList(), 0, their("trigger:\n  on: plexus/pull_request_review\n  repo: harbour/harbour-walk"))

    private fun sheet(card: Card = walk, details: Details = Details.Here(plain), change: Sheet.() -> Sheet = { this }) = Sheet(
        card, onPc, CameFrom.Template("github-watch", their("GitHub watches"), Maker.Fonso(FonsoId("Juniper"))), Fires(FiresOn.Event("plexus", "pull_request_review"), null), false, null,
        emptyList(), null, details, null,
    ).change()

    private fun on(sheet: Sheet?) = groups.copy(sheet = sheet)
    private val paused = walk.copy(standing = Standing.Paused(null), offer = Offer(pause = false, resume = true, uninstall = true))

    private fun AndroidComposeUiTest<ComponentActivity>.to(words: String) {
        mainClock.advanceTimeBy(500)
        onNode(hasScrollToNodeAction()).performScrollToNode(hasText(words, substring = true))
    }

    // How it looks

    @Test
    fun `one that runs`() = looks("sheet", Display.all) { Area(on(sheet())) }

    private val german = System.getProperty("alfonso.language") == "de"
    private fun cause(says: String, help: String? = null, details: String? = null): Trouble {
        fun line(words: String) = Sentence(if (german) Language.German else Language.English, listOf(Piece.Words(words)))
        return Trouble(says = line(says), short = null, help = help?.let(::line), doubt = null, reason = null, command = null, link = null,
            quotes = emptyList(), step = null, canTryAgain = false, code = null, details = details, computer = "studio")
    }

    @Test fun `an automation stays off after an unanswered request`() {
        val old = "It came along when its Fonso moved here."
        val after = walk.copy(standing = Standing.AfterMove(their(old)), offer = Offer(false, false, true), does = null)
        val why = cause(
            if (german) "Die Genehmigungsanfrage ist ohne Antwort zu Ende gegangen." else "The approval request ended without an answer.",
            if (german) "Bitte den Fonso, die Automatisierung noch einmal zu installieren. Dann bekommst du eine neue Anfrage."
                else "Ask the Fonso to install the automation again to get a new request.",
            "basal: approval_expired\n$old",
        )
        val page = on(sheet(after, Details.NotYet)).copy(standingExplanation = why)
        val actions = TroubleActions({ _, _ -> }, {}, { false })
        looks("sheet-cause-approval-expired", listOf(Display.Light, Display.Large)) {
            Area(page, actions = actions)
        }
        looks("sheet-cause-approval-expired-end", listOf(Display.Large), before = {
            mainClock.advanceTimeBy(500)
            onNode(hasScrollToNodeAction()).performScrollToIndex(4)
        }) {
            Area(page, actions = actions)
        }
    }

    @Test fun `the reason for repeatedly reaching a limit`() {
        val why = cause("Automations paused this automation because it repeatedly reached its limit.", "It stays paused until you turn it back on.")
        looks("sheet-cause-rate-paused") { Area(on(sheet(paused)).copy(standingExplanation = why)) }
    }

    @Test fun `a failed run keeps the automation's own words below the cause`() {
        val detail = "could not find the rehearsal document"
        val run = runs.last().copy(error = their(detail))
        val why = cause("The run failed. Some steps may have finished.")
        looks("sheet-cause-run-failed", before = { to(detail) }) {
            Area(on(sheet(details = Details.Here(plain.copy(runs = listOf(run))))).copy(runExplanations = listOf(RunExplanation(run.id, why))))
        }
    }

    @Test
    fun `after a move the card says it doesn't run here and the sheet explains it in the computer's sentence`() {
        val says = "Its key isn’t kept on Studio yet. Allow the key on Studio to let it run."
        val after = walk.copy(standing = Standing.AfterMove(their(says)))
        screen({ Area(on(sheet(after, Details.NotYet))) }) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Doesn’t run here").assertExists()
            onNodeWithText(says).assertExists()
            onAllNodesWithText(says).assertCountEquals(1)
        }
        looks("sheet-after-move", Display.all) { Area(on(sheet(after, Details.NotYet))) }
    }

    @Test
    fun `a weekly flow names New York only when the phone is not there, and an interval in plain spans`() {
        val newYork = sheet(walk.copy(hold = null, standing = Standing.Running), Details.NotYet, change = {
            copy(fires = Fires(FiresOn.Weekly(Weekday.Monday, 9, 0, "America/New_York"), null))
        })
        screen({ Area(on(newYork)) }) {
            mainClock.advanceTimeBy(1_000)
            onNode(hasScrollToNodeAction()).performScrollToNode(hasText("(New York)", substring = true))
            onNode(hasText("Every Monday at", substring = true) and hasText("(New York)", substring = true)).assertExists()
        }
        val every = sheet(walk.copy(hold = null), Details.NotYet, change = { copy(fires = Fires(FiresOn.Every(900), null)) })
        screen({ Area(on(every)) }) {
            mainClock.advanceTimeBy(1_000)
            onNode(hasScrollToNodeAction()).performScrollToNode(hasText("Every 15 minutes", substring = true))
            onNodeWithText("Every 15 minutes", substring = true).assertExists()
        }
    }

    @Test
    fun `its end`() = looks("sheet-end", Display.all, { to("Uninstall") }) { Area(on(sheet())) }

    @Test
    fun `one that is paused`() = looks("sheet-paused", before = { to("Uninstall") }) { Area(on(sheet(paused))) }

    @Test
    fun uninstalling() {
        looks("asks", Display.all) { Area(oneGroup.copy(sheet = sheet(atSix) { copy(asking = question(atSix)) })) }
        looks("asks-every") { Area(oneGroup.copy(sheet = sheet(atSix) { copy(asking = question(atSix, isForAll = true)) })) }
    }

    @Test
    fun `everything that can stand on it`() {
        val installs = listOf(
            Install(3, Maker.Fonso(FonsoId("Juniper")), AT - HOUR, null, InstallState.Pending, null), Install(2, Maker.Fonso(FonsoId("Juniper")), AT - 9 * DAY, Approval.Card, InstallState.Approved, AT - 9 * DAY),
            Install(1, Maker.You, AT - 30 * DAY, Approval.EarlierCard(null), InstallState.Stale, AT - 30 * DAY),
        )
        val all = Full(
            their("It also looks at the checks now."), their("Wakes Juniper.\n\nOne message for each comment, and one when all checks have ended."),
            runs + Run("r0", Began.Schedule, AT - DAY, null, null, null) + Run("r", Began.ByHand, AT - DAY, AT - DAY, Outcome.NeedsReconciling, their("the reply of plexus was lost")), installs, 2, plain.manifest,
        )
        val card = walk.copy(standing = Standing.WaitsAfterMove, update = Update.WaitsForApproval(4), hold = Hold(true, AT - HOUR))
        val whole = sheet(card, Details.Here(all)) {
            copy(
                endsWithFirstMatch = true, endsAt = AT + DAY, keptBy = KeptBy.Persona(PersonaName("alfonso", their("Alfonso"))), keys = listOf(KeyNeeded("openai", their("work-key"), AT + 2 * HOUR)),
            )
        }
        looks("sheet-all") { Area(on(whole)) }
        looks("sheet-all-middle", before = { to("One message for each comment") }) { Area(on(whole)) }
        looks("sheet-all-end", before = { to("Uninstall") }) { Area(on(whole)) }
    }

    private val waits = sheet(walk.copy(standing = Standing.WaitsForKey, version = null), Details.NotYet) {
        copy(keys = listOf(KeyNeeded("tide-tables", their("harbour-tides"), AT + 2 * HOUR), KeyNeeded("openai", their("work-key"), AT - HOUR)))
    }

    /** The second key's time is over, so nothing leads to a place for it. */
    @Test
    fun `it waits for a key`() = looks("sheet-key", listOf(Display.Light, Display.Dark, Display.Large)) { Area(on(waits)) }

    @Test
    fun `the place for the key lies over it`() = looks("sheet-key-place") {
        Area(on(waits))
        ServiceKeySheet(placeForKey, {}, {})
    }

    @Test
    fun `the button leads to the place for the key`() {
        val heard = ArrayList<ToFlows>()
        screen({ Area(on(waits), {}, { heard += it }) }) {
            mainClock.advanceTimeBy(500)
            onNodeWithContentDescription("Add key…", substring = true).performTouchInput { click() }
            assertEquals(listOf(ToFlows.AddKey(pc, waits.keys.first())), heard)
        }
    }

    @Test
    fun `the details aren't there`() {
        looks("sheet-reading") { Area(on(sheet(details = Details.Reading))) }
        looks("sheet-not-read") { Area(on(sheet(details = Details.NotRead))) }
        looks("sheet-not-yet") { Area(on(sheet(walk.copy(standing = Standing.WaitsForKey, version = null), Details.NotYet))) }
        looks("sheet-gone") { Area(on(sheet(details = Details.Gone))) }
    }

    @Test
    fun `what became of a tap`() {
        val none = Offer(pause = false, resume = false, uninstall = false)
        looks("sheet-pausing", before = { to("Pausing") }) { Area(on(sheet(walk.copy(offer = none, tapped = Tapped.UnderWay(Action.Pause))))) }
        looks("sheet-not-known", before = { to("Uninstall") }) { Area(on(sheet(walk.copy(tapped = Tapped.NotKnown(Action.Pause))))) }
        looks("sheet-not-reached", before = { to("Uninstall") }) { Area(on(sheet(walk.copy(tapped = Tapped.NotReached(Action.Pause))))) }
        looks("sheet-refused", before = { to("Uninstall") }) { Area(on(sheet(walk.copy(tapped = Tapped.Refused(Action.Uninstall, Refusal.ManagedByCore))))) }
    }

    @Test
    fun `its manifest unfolds`() = looks("sheet-manifest", before = {
        to("Manifest")
        onNodeWithText("Manifest").performTouchInput { click() }
        waitForIdle()
        to("Uninstall")
    }) { Area(on(sheet())) }

    // What a tap does

    private fun does(sheet: Sheet, tap: AndroidComposeUiTest<ComponentActivity>.() -> Unit): List<OnAutomations> {
        val heard = ArrayList<OnAutomations>()
        screen({ Area(on(sheet), { heard += it }) }) {
            mainClock.advanceTimeBy(500)
            heard.clear()
            tap()
            waitForIdle()
        }
        return heard
    }

    private fun AndroidComposeUiTest<ComponentActivity>.press(words: String) {
        to(words)
        onNodeWithText(words).performTouchInput { click() }
    }

    @Test
    fun `each button gives its order`() {
        assertEquals(listOf(OnAutomations.Press(walk.key, Action.Pause)), does(sheet()) { press("Pause") })
        assertEquals(listOf(OnAutomations.Press(walk.key, Action.Resume)), does(sheet(paused)) { press("Resume") })
        assertEquals(listOf(OnAutomations.Press(walk.key, Action.Uninstall)), does(sheet()) { press("Uninstall") })
        assertEquals(listOf(OnAutomations.CloseSheet), does(sheet()) { onNodeWithContentDescription("Close").performTouchInput { click() } })
        assertEquals(listOf(OnAutomations.ReadAgain), does(sheet(details = Details.NotRead)) { onNodeWithContentDescription("Try again", substring = true).performTouchInput { click() } })
    }

    @Test
    fun `the question is answered`() {
        val asks = sheet { copy(asking = question(walk)) }
        assertEquals(listOf(OnAutomations.Confirm(asks.asking!!.id)), does(asks) { onNodeWithText("Uninstall").performTouchInput { click() } })
        assertEquals(listOf(OnAutomations.Dismiss), does(asks) { onNodeWithText("Cancel").performTouchInput { click() } })
    }

    @Test
    fun `nothing can be pressed while a tap is under way`() {
        val sheet = sheet(walk.copy(offer = Offer(pause = false, resume = false, uninstall = false), tapped = Tapped.UnderWay(Action.Pause)))
        assertEquals(emptyList<OnAutomations>(), does(sheet) { press("Pausing…") })
    }

    @Test
    fun `after a no to the question the sheet is where it was`() {
        var now by mutableStateOf(on(sheet()))
        screen({ Area(now) }) {
            to("Uninstall")
            now = on(sheet { copy(asking = question(walk)) })
            waitForIdle()
            mainClock.advanceTimeBy(500)
            now = on(sheet())
            waitForIdle()
            mainClock.advanceTimeBy(500)
            onNodeWithText("Uninstall").assertExists()
            onNodeWithText("Resume").assertDoesNotExist()
        }
    }
}

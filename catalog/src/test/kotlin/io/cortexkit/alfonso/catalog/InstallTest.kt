@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.catalog

import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.TouchInjectionScope
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasScrollToKeyAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onLast
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipe
import io.cortexkit.alfonso.bridge.approval.NoCheck
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.approval.Pale
import io.cortexkit.alfonso.bridge.approval.RowsId
import io.cortexkit.alfonso.bridge.approval.TicksAllow
import io.cortexkit.alfonso.bridge.features.Drawn
import io.cortexkit.alfonso.bridge.features.OnCatalog
import io.cortexkit.alfonso.bridge.install.Aspect
import io.cortexkit.alfonso.bridge.install.Changed
import io.cortexkit.alfonso.bridge.install.Changes
import io.cortexkit.alfonso.bridge.install.ChoicesVersion
import io.cortexkit.alfonso.bridge.install.Comparison
import io.cortexkit.alfonso.bridge.install.Computer
import io.cortexkit.alfonso.bridge.install.Difference
import io.cortexkit.alfonso.bridge.install.Failure
import io.cortexkit.alfonso.bridge.install.FileChange
import io.cortexkit.alfonso.bridge.install.FileState
import io.cortexkit.alfonso.bridge.install.Flaw
import io.cortexkit.alfonso.bridge.install.FlowUpdateWhy
import io.cortexkit.alfonso.bridge.install.Here
import io.cortexkit.alfonso.bridge.install.Line
import io.cortexkit.alfonso.bridge.install.NoYes
import io.cortexkit.alfonso.bridge.install.NotChecked
import io.cortexkit.alfonso.bridge.install.NotSent
import io.cortexkit.alfonso.bridge.install.Page
import io.cortexkit.alfonso.bridge.install.Refusal
import io.cortexkit.alfonso.bridge.install.Saved
import io.cortexkit.alfonso.bridge.install.State
import io.cortexkit.alfonso.bridge.install.Text
import io.cortexkit.alfonso.bridge.install.TextContent
import io.cortexkit.alfonso.bridge.install.TextId
import io.cortexkit.alfonso.bridge.install.TextOf
import io.cortexkit.alfonso.bridge.install.TextPage
import io.cortexkit.alfonso.bridge.install.TextState
import io.cortexkit.alfonso.bridge.install.Version
import io.cortexkit.alfonso.bridge.install.What
import io.cortexkit.alfonso.bridge.install.Wrong
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The review of an installation or an update, the yes, and what comes after it. */
class InstallTest : ScreenTest() {
    private fun sheet(its: Page, text: Text? = null, heard: MutableList<Any> = ArrayList()): @Composable () -> Unit = {
        val page = over(its).copy(text = text)
        PackageScreen(page, Pictures(), fonsos, {}, {})
        InstallSheet(page, Pictures(), fonsos, Means.Fingerprint, { heard += it }, { heard += it })
    }

    private val lead = sheet(addPersona, installPersona)
    private val tidyUp = sheet(updateTidy, updateFlow)
    private val wider = sheet(updateLead, updatePersona, noYes = NoYes.AllowMoreAccess).copy(access = listOf(box(false)))

    private fun AndroidComposeUiTest<ComponentActivity>.scrollsTo(words: String) {
        mainClock.advanceTimeBy(1_000)
        onAllNodesWithScroll().performScrollToNode(hasText(words, substring = true))
        waitForIdle()
    }

    /** The list of the sheet lies over the one of the page. */
    private fun AndroidComposeUiTest<ComponentActivity>.onAllNodesWithScroll() = onAllNodes(hasScrollToKeyAction()).onLast()

    // ---- The approved pictures ----

    @Test fun review() = looks("153-review", Display.all, content = sheet(lead))
    @Test fun `the answer was lost`() = looks("154-no-reply", Display.all, content = sheet(lead.copy(state = State.NoReply(false), canCheckAgain = true)))

    @Test
    fun installed() = looks("155-installed", Display.all, content = sheet(lead.copy(state = State.Saved(saved))))
    private val saved = Saved(
        "1.0.0",
        listOf(
            Computer(studio.key.text, "studio", false) to Here.Ready, Computer(homePc.key.text, "home-pc", false) to Here.Waiting(listOf("Agent Coordination")), Computer(attic.key.text, "attic", false) to Here.Offline,
        ),
    )

    @Test fun update() = looks("156-update", Display.all, content = sheet(tidyUp))
    @Test fun `the end of an update`() = looks("156-update-end", before = { scrollsTo("Wren") }, content = sheet(tidyUp))
    @Test fun `more access`() = looks("232-more-access", Display.all, content = sheet(wider))
    @Test fun `more access is allowed`() = looks("233-more-access-ticked", content = sheet(wider.copy(access = listOf(box(true)), noYes = null, canSayYes = true)))

    // ---- States without a picture ----

    @Test
    fun `before there is a review`() {
        looks("153-checking", content = sheet(sheet(addPersona, null, State.Checking)))
        looks("153-no-answer", content = sheet(sheet(addPersona, null, State.Failed(Failure.NoAnswer))))
        looks("153-refused", content = sheet(sheet(addPersona, null, State.Failed(Failure.Refused(Refusal.ModuleSilent("basal"))))))
    }

    @Test
    fun `why there is no yes`() {
        looks("153-expired", content = sheet(sheet(addPersona, installPersona, noYes = NoYes.Expired)))
        looks("153-newer", content = sheet(sheet(addPersona, installPersona.copy(flaws = listOf(Flaw("packages[1].kind", Wrong.NotKnown("theme")))), noYes = NoYes.UpdateTheApp(1))))
        val missing = listOf(NotChecked("@cortexkit/flow-board-tidy", "5.0.0", "basal", "consumer_unavailable"), NotChecked("@cortexkit/persona-base", "1.1.0", null, "dependent_skipped"))
        looks("153-incomplete", content = sheet(sheet(addPersona, installPersona.copy(isComplete = false, notChecked = missing), noYes = NoYes.Incomplete(2))))
        looks("156-erases", content = sheet(sheet(updateTidy, updateFlow, noYes = NoYes.FlowUpdate("@cortexkit/flow-board-tidy", FlowUpdateWhy.ErasesValues))))
        looks("153-just-come", content = sheet(lead.copy(readyAt = STEADY + 500, yesReadyAt = STEADY + 500)))
    }

    @Test
    fun `what has just happened`() {
        looks(
            "156-changed", content = sheet(
                tidyUp.copy(line = Line.ReviewChanged, changed = Changes(updateFlow, listOf(Difference("@cortexkit/flow-board-tidy", listOf(Aspect.Version, Aspect.Access))))),
            ),
        )
        looks("153-nothing-approved", content = sheet(lead.copy(line = Line.NothingApproved)))
        looks("153-no-lock", content = sheet(lead.copy(line = Line.NoCheck(NoCheck.NoScreenLock))))
        looks("153-signing", content = sheet(lead.copy(state = State.Signing, canSayYes = false)))
    }

    @Test
    fun `ticks that count on all computers`() {
        looks("plugin-review", Display.all, content = sheet(sheet(addNotion, installNotion)))
        looks("plugin-ticks", before = { scrollsTo("On studio and home-pc") }, content = sheet(ticked(wasRead = false)))
        looks("plugin-ticks-read", before = { scrollsTo("On studio and home-pc") }, content = sheet(ticked(wasRead = true)))
        looks("plugin-ticks-reading", before = { scrollsTo("Reading what this allows") }, content = sheet(ticked(wasRead = false, ticks = TicksAllow.Reading)))
        looks("plugin-ticks-not-read", before = { scrollsTo("Couldn’t read what this allows") }, content = sheet(ticked(wasRead = false, ticks = TicksAllow.NotRead)))
        looks("plugin-cannot-sign", content = sheet(ticked(wasRead = true).copy(canSayYes = false, noYes = NoYes.CannotSign(Pale.NotHere(NotHere.NoScreenLock)))))
        val only = ticked(wasRead = true)
        looks("plugin-only-here", before = { scrollsTo("Only on studio") }, content = sheet(only.copy(choosing = only.choosing.map { it.copy(onlyHere = listOf("agent_wren")) })))
    }

    private val many = listOf("Juniper", "Wren", "Moss", "Ember", "Tally", "Cedar", "Maple", "Robin", "Heron", "Finch", "Linden", "Rowan", "Sorrel", "Bramble", "Teasel", "Clover", "Thistle", "Yarrow")

    @Test
    fun `many rows stand on a sheet of their own`() {
        looks("plugin-rows", before = { opensRows() }, content = sheet(ticked(wasRead = false, many, onASheet = true)))
        looks("plugin-rows-read", content = sheet(ticked(wasRead = true, many, onASheet = true)))
    }

    private fun AndroidComposeUiTest<ComponentActivity>.opensRows() {
        mainClock.advanceTimeBy(1_000)
        onNodeWithText("Install with your fingerprint, then once more").performTouchInput { click() }
        waitForIdle()
    }

    @Test
    fun `an update of a plugin`() {
        val update = sheet(addNotion.copy(what = What.Update("1.9.0")), updateNotion)
        looks("plugin-update", Display.all, content = sheet(update))
        looks("plugin-update-actions", before = { scrollsTo("USED BY AT LEAST") }, content = sheet(update))
        looks("plugin-update-end", before = { scrollsTo("didn’t send them all") }, content = sheet(update))
    }

    @Test
    fun `what became of a yes`() {
        looks("154-saving", content = sheet(lead.copy(state = State.Saving)))
        looks("154-asking", content = sheet(lead.copy(state = State.NoReply(true))))
        looks("154-never-arrived", content = sheet(lead.copy(state = State.NeverArrived, canCheckAgain = true)))
        looks("154-refused", content = sheet(lead.copy(state = State.Refused(Refusal.HeldByAnother("@cortexkit/persona-base", listOf("@cortexkit/persona-writer"))), canCheckAgain = true)))
        looks("154-not-sent", content = sheet(lead.copy(state = State.NotSent(NotSent.NoWay), canCheckAgain = true)))
    }

    private val source = TextOf.Source("@cortexkit/flow-board-tidy")
    private val files = TextOf.Files("@cortexkit/flow-board-tidy")

    @Test
    fun `the program and the files`() {
        fun with(of: TextOf, state: TextState) = tidyUp.copy(text = TextPage(TextId(4), of, state))
        val program = prose(*("export default flow({\n  name: \"board-tidy\",\n  every: \"weekday 09:00\",\n\n  async run({ board, wake }) {\n    const late = await board.overdue();\n    if (late.length > 0) await wake(`\${late.length} things have waited for too long. Look at the board before you go on with anything else.`);\n  },\n});").split("\n").toTypedArray())
        looks("source", Display.all, content = sheet(with(source, TextState.Ready), Text(TextId(4), source, TextContent.Source("javascript", program))))
        looks("source-loading", content = sheet(with(source, TextState.Loading(40_000, 96_000))))
        looks("source-failed", content = sheet(with(source, TextState.Failed)))
        val changes = Comparison(
            listOf(
                FileChange("flow.js", Changed.Changed, FileState(1_900, "9d1b7c2e4f8a0b3c5d6e7f8091a2b3c4"), FileState(2_048, "77aa7c2e4f8a0b3c5d6e7f8091a2b3c4"), prose("-  every: \"day 09:00\",", "+  every: \"weekday 09:00\",", "+  posts: \"harbour\",")),
                FileChange("icon.png", Changed.Added, null, FileState(18_000, "11bb7c2e4f8a0b3c5d6e7f8091a2b3c4"), null),
            ),
            filesAreCut = true, usedBy = null,
        )
        looks("files", Display.all, content = sheet(with(files, TextState.Ready), Text(TextId(4), files, TextContent.Files(changes))))
    }

    @Test
    fun details() = looks("details", before = {
        scrollsTo("Details")
        onNodeWithText("Details").performTouchInput { click() }
    }, content = sheet(lead))

    // ---- What a tap does ----

    @Test
    fun `the yes names what was on the screen`() {
        val heard = ArrayList<Any>()
        screen(sheet(lead, heard = heard)) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Install with your fingerprint").performTouchInput { click() }
            onNodeWithText("Cancel").performTouchInput { click() }
            assertEquals(listOf<Any>(OnCatalog.Yes(Drawn(Version(7), ChoicesVersion(3), "review-1", "d1")), OnCatalog.CloseSheet), heard)
        }
    }

    @Test
    fun `a review that comes while the finger is down isn't the one that is said yes to`() {
        val heard = ArrayList<Any>()
        var shown by mutableStateOf(lead)
        screen({ sheet(shown, heard = heard)() }) {
            mainClock.advanceTimeBy(1_000)
            val button = onNodeWithText("Install with your fingerprint")
            button.performTouchInput { down(center) }
            shown = lead.copy(version = Version(8), review = installPersona.copy(id = "review-9", digest = "d9"))
            waitForIdle()
            button.performTouchInput { up() }
            waitForIdle()
            assertEquals(listOf<Any>(OnCatalog.Yes(Drawn(Version(7), ChoicesVersion(3), "review-1", "d1"))), heard)
        }
    }

    @Test
    fun `without a yes nothing can be installed`() {
        for (no in listOf(NoYes.Expired, NoYes.UpdateTheApp(1), NoYes.NotClear(1), NoYes.Hidden(1), NoYes.Incomplete(2), NoYes.NotWhatWasAsked, NoYes.ForAProposal, NoYes.TooLarge, NoYes.ReadingTicks, NoYes.AllowMoreAccess)) {
            val heard = ArrayList<Any>()
            screen(sheet(sheet(addPersona, installPersona, noYes = no), heard = heard)) {
                mainClock.advanceTimeBy(1_000)
                onNodeWithText("Install with your fingerprint").performTouchInput { click() }
                waitForIdle()
                assertTrue("$no: $heard", heard.none { it is OnCatalog.Yes })
            }
        }
    }

    @Test
    fun `the box for more access`() {
        val heard = ArrayList<Any>()
        screen(sheet(wider, heard = heard)) {
            mainClock.advanceTimeBy(1_000)
            // The pale yes only leads to the box.
            onNodeWithText("Update with your fingerprint").performTouchInput { click() }
            onNodeWithText("Allow more access for GitHub activity").performTouchInput { click() }
            assertEquals(listOf<Any>(OnCatalog.TickAccess(Version(7), "@cortexkit/flow-github", true)), heard)
        }
    }

    @Test
    fun `what opens from the review`() {
        val heard = ArrayList<Any>()
        screen(sheet(tidyUp, heard = heard)) {
            for (words in listOf("Compare files", "Source code")) {
                scrollsTo(words)
                onNodeWithText(words).performTouchInput { click() }
            }
            assertEquals(listOf<Any>(OnCatalog.OpenFiles(Version(7), "@cortexkit/flow-board-tidy"), OnCatalog.OpenSource(Version(7), "@cortexkit/flow-board-tidy")), heard)
        }
    }

    @Test
    fun `a tick, and the sentences that it leads to`() {
        val heard = ArrayList<Any>()
        screen(sheet(ticked(wasRead = false), heard = heard)) {
            mainClock.advanceTimeBy(1_000)
            draw()
            assertTrue("the sentences aren't in sight yet: $heard", heard.none { it is OnCatalog.RowsWereRead })
            scrollsTo("Moss")
            onNodeWithText("Moss").performTouchInput { click() }
            assertEquals(OnCatalog.Choose(Version(7), "fonsos", "agent_moss", true), heard.last { it !is OnCatalog.RowsWereRead })
            scrollsTo("You can approve before connecting")
            scrollsTo("On studio and home-pc")
            onAllNodesWithScroll().performTouchInput { swipeToEnd() }
            draw()
            assertEquals(OnCatalog.RowsWereRead(RowsId(5)), heard.last())
        }
    }

    private fun TouchInjectionScope.swipeToEnd() {
        swipe(Offset(centerX, height * 0.8f), Offset(centerX, height * 0.1f), 100)
    }

    @Test
    fun `nobody can say yes before the last sentence was in sight`() {
        val heard = ArrayList<Any>()
        screen(sheet(ticked(wasRead = false), heard = heard)) {
            mainClock.advanceTimeBy(1_000)
            assertTrue(onAllNodesWithText("Install with your fingerprint", substring = true).fetchSemanticsNodes().isEmpty())
            repeat(3) {
                onNodeWithText("Scroll down to allow").performTouchInput { click() }
                waitForIdle()
            }
            draw()
            waitForIdle()
            assertEquals(listOf<Any>(OnCatalog.RowsWereRead(RowsId(5))), heard)
        }
    }

    @Test
    fun `check status asks once more`() {
        val heard = ArrayList<Any>()
        screen(sheet(lead.copy(state = State.NoReply(false), canCheckAgain = true), heard = heard)) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Check status").performTouchInput { click() }
            onNodeWithText("Close").performTouchInput { click() }
            assertEquals(listOf<Any>(OnCatalog.CheckAgain, OnCatalog.CloseSheet), heard)
        }
    }
}

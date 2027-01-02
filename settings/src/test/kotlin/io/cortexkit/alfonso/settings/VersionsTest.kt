@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.settings

import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.click
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isHeading
import androidx.compose.ui.test.isToggleable
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.PairedRow
import io.cortexkit.alfonso.bridge.computers.ComputerParts
import io.cortexkit.alfonso.bridge.computers.NotStored
import io.cortexkit.alfonso.bridge.computers.OnUpdate
import io.cortexkit.alfonso.bridge.computers.Page
import io.cortexkit.alfonso.bridge.computers.Pulls
import io.cortexkit.alfonso.bridge.computers.Served
import io.cortexkit.alfonso.bridge.computers.UpdatesPage
import io.cortexkit.alfonso.bridge.features.OnAllComputers
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Which version of each part of CortexKit runs on which computer, and which updates there are. */
class VersionsTest : ScreenTest() {
    private val its = InventedVersions(now)
    private val inTurkish = InventedVersions(now, Language.Turkish)
    private val sizes = listOf(Display.Light, Display.Dark)
    private fun List<PairedRow>.with(versions: Page?): @Composable () -> Unit = { ComputersScreen(this, versions = versions) {} }
    private fun one(computer: PairedRow, versions: Page?): @Composable () -> Unit =
        { ComputerScreen(computer, BesideComputer(listOf("Moss", "Tally"), null, null, versions = versions), {}, {}) }
    private fun parts(parts: ComputerParts?): @Composable () -> Unit = { PartsScreen(parts, Pulls.Offered, {}, {}) }
    private fun updates(page: UpdatesPage?, computers: List<PairedRow> = its.all): @Composable () -> Unit = { UpdatesScreen(page, computers, Pulls.Offered, true, Means.Fingerprint, {}, {}) }

    @Test
    fun `the list of the computers`() {
        looks("70-versions-list", Display.all + Display.LargeDark) { its.all.with(its.page)() }
        looksInLanguage("70-versions-list", "tr", listOf(Display.Light, Display.Small, Display.Large)) { inTurkish.all.with(inTurkish.page)() }
        looks("70-versions-list-fine") { its.all.with(its.page.copy(updatesRow = null, list = emptyList()))() }
    }

    @Test
    fun `the page of a computer`() {
        looks("71-versions-computer", Display.all) { one(its.oak, its.page)() }
        looksInLanguage("71-versions-computer", "tr", listOf(Display.Light, Display.Large)) { one(inTurkish.oak, inTurkish.page)() }
        looks("71-versions-computer-wrong", sizes) { one(its.birch, its.page)() }
        looks("71-versions-computer-fine") { one(its.birch, its.page.copy(computers = listOf(its.fine)))() }
        looks("71-versions-computer-off") { one(its.willow, its.page)() }
    }

    @Test
    fun `its parts`() {
        looks("72-parts-older", Display.all + Display.Tablet) { parts(its.ofOak)() }
        looksInLanguage("72-parts-older", "tr", listOf(Display.Light, Display.Large)) { parts(inTurkish.ofOak)() }
        looks("72-parts-wrong", Display.all) { parts(its.ofBirch)() }
        looksInLanguage("72-parts-wrong", "tr", sizes) { parts(inTurkish.ofBirch)() }
        looks("72-parts-fine", sizes) { parts(its.fine)() }
        looks("72-parts-off", sizes) { parts(its.ofWillow)() }
        looksInLanguage("72-parts-off", "tr") { parts(inTurkish.ofWillow)() }
        val nothing = its.parts(its.oak, emptyList(), version = null)
        looks("72-parts-too-old") { parts(nothing.copy(stands = its.tooOld))() }
        looks("72-parts-switched-off") { parts(nothing.copy(stands = its.refused))() }
        looks("72-parts-nothing-yet") { parts(nothing.copy(isAwaited = true))() }
    }

    @Test
    fun `the updates of all`() {
        looks("73-updates", Display.all + Display.Tablet) { updates(its.updates())() }
        looksInLanguage("73-updates", "tr", listOf(Display.Light, Display.Large)) { updates(inTurkish.updates(), inTurkish.all)() }
        looks("73-updates-open", Display.all + Display.LargeDark) { updates(its.updates(its.open("prefrontal")))() }
        looksInLanguage("73-updates-open", "tr", sizes) { updates(inTurkish.updates(inTurkish.open("prefrontal")), inTurkish.all)() }
        looks("73-updates-asking") { updates(its.updates(its.open("prefrontal", its.notes.copy(isAwaited = true, notes = emptyList()))))() }
        looks("73-updates-without-notes") { updates(its.updates(its.open("prefrontal", its.notes.copy(notes = emptyList()))))() }
        val cant = listOf(its.of(its.birch, its.upToDate), its.of(its.oak, null, its.tooOld), its.of(its.willow.copy(reach = its.oak.reach), null, its.refused, Served("An administrator has locked this.")))
        looks("73-updates-cant-say", sizes) { updates(its.updates(emptyList(), cant))() }
        looks("73-updates-nothing-yet") { updates(its.updates(emptyList(), listOf(its.of(its.birch, null), its.of(its.oak, null, its.notKnown))))() }
        val alone = its.notes.copy(others = null)
        looks("73-updates-one-computer") { updates(its.updates(its.open("prefrontal", alone), listOf(its.of(its.oak, its.page.list[1].end.words))))() }
    }

    /** Waits until the sheet has risen and was drawn. Only then it counts its last row as seen, if that one fits on the screen. */
    private fun AndroidComposeUiTest<ComponentActivity>.sheetIsSeen() {
        mainClock.advanceTimeBy(1_000)
        draw()
        waitForIdle()
    }

    private fun seen(name: String, on: List<Display> = listOf(Display.Light), content: @Composable () -> Unit) = looks(name, on, { sheetIsSeen() }, content)

    @Test
    fun `updating all of them`() {
        val usual = Display.all + Display.LargeDark
        looks("74-update-all", usual) { updates(its.with(null))() }
        seen("74-update-all-sheet", usual) { updates(its.with(its.sheet()))() }
        looksInLanguage("74-update-all-sheet", "tr", listOf(Display.Light, Display.Large)) { updates(inTurkish.with(inTurkish.sheet()), inTurkish.all)() }
        seen("74-update-all-sheet-none") { updates(its.with(its.nothingTicked))() }
        seen("74-update-all-sheet-reason") { updates(its.with(its.withReason))() }
        seen("74-update-all-sheet-asks-first", usual) { updates(its.with(its.asksFirst))() }
        seen("74-update-all-sheet-checking") { updates(its.with(its.sheet().copy(isChecking = true)))() }
        seen("74-update-all-sheet-not-signed") { updates(its.with(its.sheet().copy(couldntSign = true)))() }
        looks("74-update-all-sheet-many", listOf(Display.Small)) { updates(its.with(its.longSheet), its.many)() }
    }

    @Test
    fun `computers that are being updated`() {
        looks("75-update-run", Display.all + Display.LargeDark) { updates(its.goesOn)() }
        looksInLanguage("75-update-run", "tr", listOf(Display.Light, Display.Large)) { updates(inTurkish.goesOn, inTurkish.all)() }
        looks("75-update-run-asked") { updates(its.asked)() }
        looks("75-update-run-allow-there", Display.all + Display.LargeDark) { updates(its.allowsThere)() }
        looks("75-update-run-go-on", Display.all + Display.LargeDark) { updates(its.asksToGoOn)() }
        looksInLanguage("75-update-run-go-on", "tr", listOf(Display.Light, Display.Large)) { updates(inTurkish.asksToGoOn, inTurkish.all)() }
        looks("75-update-run-again", sizes) { updates(its.asksAgain)() }
        looks("75-update-run-failed", sizes) { updates(its.failed)() }
        looks("75-update-run-not-stored") { updates(its.goesOn.copy(notStored = NotStored.Full))() }
    }

    @Test
    fun `what is pressed for all of them`() {
        val heard = mutableListOf<OnAllComputers>()
        var page by mutableStateOf(its.with(null))
        fun last() = (heard.last() as OnAllComputers.Update).onUpdate
        screen({ UpdatesScreen(page, its.all, Pulls.Offered, true, null, { heard += it }, {}) }) {
            onNodeWithText("Update all computers…").performTouchInput { click() }
            assertEquals(OnUpdate.Opens, last())
            page = its.with(its.sheet())
            waitForIdle()
            sheetIsSeen()
            onNode(hasText("4 updates") and isToggleable()).performTouchInput { click() }
            assertEquals(OnUpdate.Ticks(1, oakKey, isTicked = false), last())
            val before = heard.size
            onNode(hasText("Off now. Update it when it’s on.") and isToggleable()).performTouchInput { click() }
            assertEquals("one that can't be updated isn't ticked", before, heard.size)
            onNodeWithText("Update 2 computers").performTouchInput { click() }
            assertEquals(OnUpdate.Presses(1, 1), last())
            onNodeWithText("Cancel").performTouchInput { click() }
            waitForIdle()
            assertEquals(OnUpdate.Cancels(1), last())
            page = its.asksToGoOn
            waitForIdle()
            onNodeWithText("Update Oak server").performTouchInput { click() }
            assertEquals(OnUpdate.GoesOn(birchKey, oakKey, 1), last())
        }
    }

    /** The plans have changed between the moment at which the finger came down and the one at which it's lifted. The button says the same. */
    @Test
    fun `a finger that came down on something else presses nothing`() {
        val heard = mutableListOf<OnAllComputers>()
        var page by mutableStateOf(its.with(its.sheet()))
        screen({ UpdatesScreen(page, its.all, Pulls.Offered, true, null, { heard += it }, {}) }) {
            sheetIsSeen()
            onNodeWithText("Update 2 computers").performTouchInput { down(center) }
            page = its.with(its.sheet(stamp = 2))
            waitForIdle()
            onRoot().performTouchInput { up() }
            waitForIdle()
            assertEquals(emptyList<OnAllComputers>(), heard)
            onNodeWithText("Update 2 computers").performTouchInput { click() }
            assertEquals(listOf(OnAllComputers.Update(OnUpdate.Presses(1, 2))), heard)
        }
    }

    /** What is signed has been in front of the person, every row of it. */
    @Test
    fun `nothing is signed before the last row was seen`() {
        val heard = mutableListOf<OnAllComputers>()
        screen({ UpdatesScreen(its.with(its.longSheet), its.many, Pulls.Offered, true, null, { heard += it }, {}) }, Display.Small) {
            sheetIsSeen()
            var presses = 0
            while (onAllNodesWithText("Scroll down to update").fetchSemanticsNodes().isNotEmpty() && presses < 9) {
                onAllNodesWithText("Update 14 computers").assertCountEquals(0)
                onNodeWithText("Scroll down to update").performTouchInput { click() }
                sheetIsSeen()
                presses++
            }
            assertEquals(emptyList<OnAllComputers>(), heard)
            onNodeWithText("Update 14 computers").performTouchInput { click() }
            assertEquals(listOf(OnAllComputers.Update(OnUpdate.Presses(1, 1))), heard)
        }
    }

    /** That's how it is as long as no computer is new enough. Each of these has to look as it does without the whole thing. */
    @Test
    fun `nothing changes when no computer tells of itself`() {
        val nothing = Page(Pulls.Not, null, emptyList(), emptyList(), null)
        for (pages in listOf(listOf(its.all.with(null), its.all.with(nothing)), listOf(one(its.oak, null), one(its.oak, nothing)))) {
            val (before, now) = pages.map { page ->
                var said = ""
                screen(page, Display.Long) { said = all() }
                said
            }
            assertEquals(before, now)
            assertTrue("CortexKit" !in now && "Updates" !in now && "Refresh" !in now)
        }
    }

    private fun AndroidComposeUiTest<ComponentActivity>.all(): String {
        val nodes = onAllNodes(SemanticsMatcher("anything") { true }).fetchSemanticsNodes()
        return nodes.joinToString("\n") { node ->
            val actions = node.config.getOrNull(SemanticsActions.CustomActions).orEmpty().map { it.label }
            "${node.config.getOrNull(SemanticsProperties.Text)} $actions ${node.boundsInRoot}"
        }
    }

    @Test
    fun `where the rows lead`() {
        val heard = mutableListOf<Any>()
        screen({ ComputersScreen(its.all, versions = its.page) { heard += it } }) {
            onNodeWithText("For Birch, Oak server and Willow").performTouchInput { click() }
            onNodeWithText("1 needs attention").performTouchInput { click() }
            assertEquals(listOf(ToComputers.Updates, ToComputers.One(birchKey)), heard)
        }
        heard.clear()
        screen({ ComputerScreen(its.oak, BesideComputer(emptyList(), null, null, versions = its.page), { heard += it }, { heard += it }) }) {
            onNodeWithText("2 older than on Birch").performTouchInput { click() }
            assertEquals(listOf(ToComputer.Parts), heard)
        }
    }

    @Test
    fun `a row with what is new opens and closes`() {
        val heard = mutableListOf<OnAllComputers>()
        var open by mutableStateOf<String?>(null)
        screen({ UpdatesScreen(its.updates(its.open(open)), its.all, Pulls.Offered, true, null, { heard += it }, {}) }, Display.Long) {
            val row = hasText("Agent Coordination") and hasClickAction()
            fun state() = onNode(row).fetchSemanticsNode().config
            assertTrue(SemanticsActions.Expand in state())
            onNode(row).performTouchInput { click() }
            assertEquals(OnAllComputers.Unfold("prefrontal", isOpen = true), heard.last())
            open = "prefrontal"
            waitForIdle()
            assertTrue("it says that it's open", SemanticsActions.Collapse in state())
            onNode(row).performTouchInput { click() }
            assertEquals(OnAllComputers.Unfold("prefrontal", isOpen = false), heard.last())
            // One that nobody can say anything about isn't pressed.
            onAllNodesWithText("Service Connections").assertCountEquals(1)
            onAllNodes(hasText("Service Connections") and hasClickAction()).assertCountEquals(0)
        }
    }

    /** The row that was tapped stays below the finger, also when the one that closes stood above it. */
    @Test
    fun `nothing jumps when another row opens`() {
        var open by mutableStateOf<String?>("prefrontal")
        screen({ UpdatesScreen(its.updates(its.open(open)), its.all, Pulls.Offered, true, null, {}, {}) }, Display.Small) {
            val tapped = hasText("Model Runner") and hasClickAction()
            onNode(hasScrollToNodeAction()).performScrollToNode(tapped)
            val before = onNode(tapped).getUnclippedBoundsInRoot().top
            open = "broca"
            waitForIdle()
            val after = onNode(tapped).getUnclippedBoundsInRoot().top
            assertTrue("$before, and then $after", after - before < 1.dp && before - after < 1.dp)
        }
    }

    @Test
    fun `the row with the updates is seen as soon as it comes`() {
        var versions by mutableStateOf<Page?>(null)
        screen({ ComputersScreen(its.all, versions = versions) {} }, Display.Small) {
            versions = its.page
            waitForIdle()
            val top = onNodeWithText("For Birch, Oak server and Willow").getUnclippedBoundsInRoot().top
            assertTrue("it stands at $top", top > 50.dp && top < 120.dp)
        }
    }

    @Test
    fun `nothing moves while a finger is on the page`() {
        var versions by mutableStateOf<Page?>(null)
        screen({ ComputersScreen(its.all, versions = versions) {} }) {
            onNodeWithText("Birch").performTouchInput { down(center) }
            versions = its.page
            waitForIdle()
            onAllNodesWithText("Updates").assertCountEquals(0)
            onAllNodesWithText("4 updates").assertCountEquals(0)
            onNodeWithText("Birch").performTouchInput { up() }
            waitForIdle()
            onAllNodesWithText("Updates").assertCountEquals(1)
            onAllNodesWithText("4 updates").assertCountEquals(1)
        }
    }

    @Test
    fun `talkback hears each row as one sentence and can refresh`() {
        val heard = mutableListOf<Any>()
        fun AndroidComposeUiTest<ComponentActivity>.refreshes() {
            val lists = onAllNodes(SemanticsMatcher.keyIsDefined(SemanticsActions.CustomActions)).fetchSemanticsNodes()
            val action = lists.flatMap { it.config[SemanticsActions.CustomActions] }.single { it.label == "Refresh" }
            runOnUiThread { action.action() }
        }
        screen({ ComputersScreen(its.all, versions = its.page, does = { heard += it }) {} }) {
            onNode(hasText("Oak server") and hasText("4 updates") and hasClickAction()).fetchSemanticsNode()
            refreshes()
        }
        screen({ ComputerScreen(its.oak, BesideComputer(emptyList(), null, null, versions = its.page), { heard += it }, {}) }) { refreshes() }
        screen({ PartsScreen(its.ofOak, Pulls.Offered, { heard += it }, {}) }) {
            onNode(hasText("Agent Coordination") and hasText("Birch has 0.1.21") and hasText("0.1.20")).fetchSemanticsNode()
            onNode(isHeading() and hasContentDescription("Older than on another computer")).fetchSemanticsNode()
            refreshes()
        }
        screen({ UpdatesScreen(its.updates(), its.all, Pulls.Offered, true, null, { heard += it }, {}) }) {
            onNode(isHeading() and hasContentDescription("What’s new")).fetchSemanticsNode()
            refreshes()
        }
        val refresh = OnAllComputers.Refresh
        assertEquals(listOf(refresh, OnComputer.Versions(refresh), refresh, refresh), heard)
    }

    /** Somebody who can't see the page would otherwise hear of something that does nothing. */
    @Test
    fun `nothing is refreshed when no computer can be asked`() {
        for (page in listOf<@Composable () -> Unit>({ PartsScreen(its.ofWillow, Pulls.Not, {}, {}) }, { UpdatesScreen(its.updates(), its.all, Pulls.Not, true, null, {}, {}) })) {
            screen(page) { assertTrue("Refresh" !in all()) }
        }
    }

    @Test
    fun `many versions make only what is seen`() {
        val many = its.notes.copy(notes = List(50) { its.notes.notes[0].copy(version = "0.1.$it") })
        screen(updates(its.updates(its.open("prefrontal", many)))) {
            onAllNodesWithText("0.1.0").assertCountEquals(1)
            onAllNodesWithText("0.1.49").assertCountEquals(0)
        }
    }
}

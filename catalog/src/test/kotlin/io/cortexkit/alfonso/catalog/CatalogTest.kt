@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.catalog

import android.graphics.Bitmap
import android.graphics.Color
import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasScrollToKeyAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.catalog.Blocker
import io.cortexkit.alfonso.bridge.catalog.Button
import io.cortexkit.alfonso.bridge.catalog.Filter
import io.cortexkit.alfonso.bridge.catalog.GitHub
import io.cortexkit.alfonso.bridge.catalog.Newer
import io.cortexkit.alfonso.bridge.catalog.NoButton
import io.cortexkit.alfonso.bridge.catalog.Note
import io.cortexkit.alfonso.bridge.catalog.Package
import io.cortexkit.alfonso.bridge.catalog.PublicTrouble
import io.cortexkit.alfonso.bridge.catalog.Reason
import io.cortexkit.alfonso.bridge.catalog.Seen
import io.cortexkit.alfonso.bridge.catalog.State
import io.cortexkit.alfonso.bridge.catalog.SwitchId
import io.cortexkit.alfonso.bridge.catalog.SwitchStatus
import io.cortexkit.alfonso.bridge.catalog.Trouble
import io.cortexkit.alfonso.bridge.catalog.UpdateHow
import io.cortexkit.alfonso.bridge.catalog.UsedByFonso
import io.cortexkit.alfonso.bridge.catalog.UsedInProject
import io.cortexkit.alfonso.bridge.catalog.Users
import io.cortexkit.alfonso.bridge.catalog.View
import io.cortexkit.alfonso.bridge.features.CatalogPage
import io.cortexkit.alfonso.bridge.features.OnCatalog
import io.cortexkit.alfonso.bridge.features.PackagePage
import io.cortexkit.alfonso.bridge.features.PackagePicture
import io.cortexkit.alfonso.bridge.install.State as RunState
import io.cortexkit.alfonso.bridge.install.UnderWay
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.Means
import java.io.ByteArrayOutputStream
import kotlin.coroutines.CoroutineContext
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** The list of the catalog and the page of one package. */
class CatalogTest : ScreenTest() {
    private fun list(page: CatalogPage?, view: View = anew, heard: MutableList<Any> = ArrayList()): @Composable () -> Unit =
        { CatalogScreen(page, view, Pictures(), { heard += it }, { heard += it }) }

    private fun one(its: PackagePage, page: CatalogPage = page(one = its), heard: MutableList<Any> = ArrayList()): @Composable () -> Unit =
        { PackageScreen(page, Pictures(), fonsos, { heard += it }, { heard += it }) }

    @Test fun catalog() = looks("150-catalog", Display.all, content = list(page()))
    @Test fun `scrolled to its end`() = looks("150-catalog-end", before = { onNode(hasScrollToKeyAction()).performScrollToNode(hasText("Calendar", substring = true)) }, content = list(page()))

    @Test
    fun `how the list stands`() {
        looks("150-reading", content = list(page(listOf(emptyList(), fresh.copy(isReading = true, readAt = null), switch = null))))
        looks("150-not-reached", content = list(page(listOf(emptyList(), fresh.copy(trouble = PublicTrouble.NoAnswer, readAt = null)))))
        looks("150-old", content = list(page(listOf(rows, fresh.copy(trouble = PublicTrouble.NoAnswer)))))
        looks("150-nothing-fits", content = list(page(listOf(emptyList(), isSurelyEmpty = true)), View(Filter.Plugins, "mail", null)))
        looks(
            "150-computers-silent", before = { onNode(hasScrollToKeyAction()).performScrollToNode(hasText("Try again")) },
            content = list(page(listOf(rows.take(3), notes = listOf(Note.Silent(attic, AT - 3_600_000), Note.Refused(homePc, null), Note.Unreadable(studio, 2)), switch = null))),
        )
    }

    @Test
    fun `how the switch stands`() {
        looks("150-switch-unknown", content = list(page(listOf(rows, switch = isOn.copy(on = null, status = SwitchStatus.Unavailable, tap = null)))))
        looks("150-switch-checking", content = list(page(listOf(rows, switch = isOn.copy(status = SwitchStatus.Checking, tap = null)))))
        looks("150-switch-not-verified", content = list(page(listOf(rows, switch = isOn.copy(on = false, status = SwitchStatus.NotVerified)))))
    }

    @Test
    fun `packages with pictures of their own`() {
        val files = listOf(file("one", Color.rgb(46, 110, 140)), PackagePicture("two", Bytes(byteArrayOf(1, 2, 3))))
        val pictures = Pictures()
        runBlocking { pictures.makes(pictures.takes(files)) }
        assertTrue("what can't be read isn't tried again", pictures.takes(files).isEmpty())
        val its = listOf(rows[3].copy(picture = "one"), rows[4].copy(picture = "two"))
        looks("150-pictures", content = { CatalogScreen(page(listOf(its)), anew, pictures, {}, {}) })
    }

    @Test
    fun `a picture isn't lost when another one comes while it's being made`() = runBlocking {
        val pictures = Pictures()
        val first = file("one", Color.RED)
        // Instead of another thread, which could be done before anybody stops it, this only remembers what it should do.
        val toDo = ArrayList<Runnable>()
        val away = object : CoroutineDispatcher() {
            override fun dispatch(context: CoroutineContext, block: Runnable) {
                toDo += block
            }
        }
        val making = launch(start = CoroutineStart.UNDISPATCHED) { pictures.makes(pictures.takes(listOf(first)), away) }
        making.cancel()
        toDo.single().run()
        making.join()
        assertNull(pictures.of("one")!!.value)
        pictures.makes(pictures.takes(listOf(first, file("two", Color.BLUE))))
        assertNotNull(pictures.of("one")!!.value)
        assertNotNull(pictures.of("two")!!.value)
    }

    /** As a publisher sends it: far larger than its place in the row. */
    private fun file(digest: String, color: Int): PackagePicture {
        val bitmap = Bitmap.createBitmap(512, 512, Bitmap.Config.ARGB_8888).apply { eraseColor(color) }
        return PackagePicture(digest, Bytes(ByteArrayOutputStream().also { bitmap.compress(Bitmap.CompressFormat.PNG, 100, it) }.toByteArray()))
    }

    @Test
    fun `what a tap does in the list`() {
        val heard = ArrayList<Any>()
        screen(list(page(), heard = heard)) {
            assertTrue(heard.single() is OnCatalog.InSight)
            assertEquals(tidy.id, (heard.single() as OnCatalog.InSight).packages.first())
            heard.clear()
            onNodeWithText("Tidy the board", substring = true).performTouchInput { click() }
            onNodeWithText("Plugins").performTouchInput { click() }
            onNodeWithContentDescription("Automatic package updates").performTouchInput { click() }
            assertEquals(listOf(ToCatalog.Package(tidy.id), OnCatalog.Looks(View(Filter.Plugins, "", null)), OnCatalog.TapSwitch(SwitchId(1), false)), heard)
            heard.clear()
            onNode(hasSetTextAction()).performTextInput("mail")
            // The field waits a moment for the next letter.
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            assertEquals(OnCatalog.Looks(View(Filter.All, "mail", null)), heard.last())
            onNodeWithContentDescription("Back").performTouchInput { click() }
            assertEquals(ToCatalog.Back, heard.last())
        }
    }

    @Test
    fun `the page says which package is at the top when it has come to rest`() {
        val heard = ArrayList<Any>()
        screen(list(page(), heard = heard)) {
            onNode(hasScrollToKeyAction()).performScrollToNode(hasText("Calendar", substring = true))
            waitForIdle()
            assertTrue((heard.filterIsInstance<OnCatalog.Looks>().last().view.top ?: error("no top")) in rows.map { it.id })
        }
    }

    // ---- One package ----

    @Test fun ability() = looks("151-package", Display.all, content = one(ability))
    @Test fun flow() = looks("152-package-used", Display.all, content = one(flow))
    @Test fun `the end of a package that is used`() = looks("152-package-used-end", before = { scrollsTo("Remove it in Alfonso") }, content = one(flow))

    private fun AndroidComposeUiTest<ComponentActivity>.scrollsTo(words: String) {
        onNode(hasScrollToKeyAction()).performScrollToNode(hasText(words, substring = true))
    }

    @Test
    fun `how a package stands`() {
        val its = flow.its!!
        fun of(known: Package) = flow.copy(its = known)
        looks("152-not-there", content = one(flow.copy(its = null, review = null)))
        looks("152-under-way", content = one(flow.copy(underWay = listOf(UnderWay(flow.review!!, RunState.NoReply(false), true)))))
        looks("152-installed", content = one(of(its.copy(button = Button.None(NoButton.Installed))).copy(review = null)))
        looks("151-checking", content = one(ability.copy(its = ability.its!!.copy(button = Button.None(NoButton.Checking)), review = null)))
        looks("151-no-computer", content = one(ability.copy(its = ability.its!!.copy(button = Button.None(NoButton.NoComputerAnswers)), review = null)))
        val tide = rows[3]
        looks("151-outside", content = one(ability.copy(id = tide.id, its = ability.its!!.copy(row = tide, outside = "@samira-k"))))
        val many = Users(List(44) { UsedByFonso(FonsoId("agent_$it"), if (it == 3) null else listOf("Juniper", "Wren", "Moss", "Tally")[it % 4] + " $it") }, emptyList(), emptyList(), true)
        looks("152-many", before = { scrollsTo("Show all 44") }, content = one(of(its.copy(users = many))))
        looks(
            "152-projects", before = { scrollsTo("Remove it in Alfonso") },
            content = one(of(its.copy(users = Users(emptyList(), listOf(UsedInProject("p1", "Harbour walk"), UsedInProject("p2", null)), emptyList(), false)))),
        )
    }

    @Test
    fun `a computer with more to say`() {
        val versions = listOf(
            version("5.0.0", State.NotReady(emptyList())),
            version("4.8.0", update = Newer.Available("5.0.0", UpdateHow.ByHand(Reason.Access), true)).copy(isChosen = false, isWantedItself = false, neededBy = listOf("@cortexkit/persona-cto")),
            version("1f3c9a2").copy(isChosen = null, github = GitHub("harbour/skills", "tides", "9d1b7c"), publisher = null),
        )
        val trouble = Blocker(Trouble.ServiceSilent, null)
        val more = listOf(on(studio, State.NotReady(emptyList()), versions, Seen.Earlier(AT - 3_600_000)).copy(trouble = trouble), on(homePc, State.NeedsApproval).copy(approve = "4.8.0"))
        val its = flow.copy(its = flow.its!!.copy(computers = more), approvals = listOf(homePc.key to flow.review!!))
        val heard = ArrayList<Any>()
        looks("152-approve", content = one(its))
        looks("152-computer", before = { onNodeWithText("studio", substring = true).performTouchInput { click() } }, content = one(its))
        screen(one(its, heard = heard)) {
            scrollsTo("Review on home-pc")
            onNodeWithText("Review on home-pc…").performTouchInput { click() }
            assertEquals(listOf<Any>(OnCatalog.Review(flow.review!!)), heard)
        }
    }

    @Test
    fun `what a tap does on a package`() {
        val heard = ArrayList<Any>()
        screen(one(flow, heard = heard)) {
            onNodeWithText("Review update to 5.0.0…").performTouchInput { click() }
            onNodeWithText("Wren").performTouchInput { click() }
            onNodeWithContentDescription("Back").performTouchInput { click() }
            assertEquals(listOf(OnCatalog.Review(flow.review!!), ToCatalog.Fonso(FonsoId("agent_wren")), ToCatalog.Back), heard)
        }
    }

    @Test
    fun `turning on leads to what the Fonso is made of`() {
        looks("152-turn-on", before = { opensTurnOn() }, content = one(flow))
        val heard = ArrayList<Any>()
        screen(one(flow, heard = heard)) {
            opensTurnOn()
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Moss").performTouchInput { click() }
            assertEquals(listOf<Any>(ToCatalog.MadeOf(FonsoId("agent_moss"))), heard)
        }
    }

    @Test
    fun `the page on top tells the core what is looked at, and each keeps its own while it moves away`() {
        val heard = ArrayList<Any>()
        fun around(isOnTop: Boolean, core: Long = 1) = Around(isOnTop, core, Means.Fingerprint, fonsos, leadsToMadeOf = false)
        var page by mutableStateOf<CatalogPage?>(page())
        var now by mutableStateOf(around(isOnTop = true))
        screen({ CatalogArea(flow.id, page, now, { heard += it }, { heard += it }) }) {
            assertEquals(listOf<Any>(OnCatalog.OpenPackage(flow.id)), heard)
            page = page(one = flow)
            waitForIdle()
            onNodeWithText("Review update to 5.0.0…").assertExists()
            assertTrue("nothing says it when the page can't be opened", onAllNodesWithText("Turn on for a Fonso…").fetchSemanticsNodes().isEmpty())
            // The person has gone back, and the list has closed it already.
            now = around(isOnTop = false)
            page = page()
            waitForIdle()
            onNodeWithText("Review update to 5.0.0…").assertExists()
            assertEquals(1, heard.size)
        }
        heard.clear()
        screen({ CatalogArea(null, page(one = flow), around(isOnTop = true), { heard += it }, { heard += it }) }) {
            assertTrue(OnCatalog.ClosePackage in heard)
        }
    }

    @Test
    fun `a new core hears what the person is looking for`() {
        val heard = ArrayList<Any>()
        var core by mutableStateOf(1L)
        screen({ CatalogArea(null, page(), Around(true, core, Means.Fingerprint, fonsos, false), { heard += it }, { heard += it }) }) {
            onNodeWithText("Plugins").performTouchInput { click() }
            waitForIdle()
            heard.clear()
            core = 2
            waitForIdle()
            assertEquals(View(Filter.Plugins, "", null), heard.filterIsInstance<OnCatalog.Looks>().single().view)
        }
    }

    private fun AndroidComposeUiTest<ComponentActivity>.opensTurnOn() {
        scrollsTo("Turn on for a Fonso…")
        onNodeWithText("Turn on for a Fonso…").performTouchInput { click() }
        waitForIdle()
    }
}

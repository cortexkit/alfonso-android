@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.home

import androidx.activity.ComponentActivity
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Lacks
import io.cortexkit.alfonso.navigation.Pane
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.things.LocalOffers
import io.cortexkit.alfonso.ui.things.Offers
import org.junit.Assert.assertEquals
import org.junit.Test

/** The menu has only what one of the paired computers offers. */
class OffersTest : ScreenTest() {
    private val studio = ComputerKey("studio")
    private val parts = Way.entries.mapNotNull { it.part }
    private val always = listOf(Way.Fonsos, Way.Computers, Way.Settings)

    /** Two computers, of which each lacks these. One that hasn't said anything lacks nothing. */
    private fun offers(atHome: List<AppPart>, atStudio: List<AppPart>) =
        Offers(listOf(pc, studio), listOf(Lacks(pc, atHome), Lacks(studio, atStudio)).filter { it.parts.isNotEmpty() })

    private fun AndroidComposeUiTest<ComponentActivity>.inMenu() = Way.entries.filter { onAllNodesWithText(activity!!.getString(it.words)).fetchSemanticsNodes().isNotEmpty() }

    private fun menuWith(offers: Offers): List<Way> {
        var found = emptyList<Way>()
        screen({ CompositionLocalProvider(LocalOffers provides offers) { HomeScreen(homeOf(), null, everything, {}, {}) } }) {
            onNodeWithContentDescription("Menu").performTouchInput { click() }
            waitForIdle()
            found = inMenu()
        }
        return found
    }

    @Test
    fun `an entry is there as long as one computer offers it or hasn't said that it doesn't`() {
        assertEquals("the parts of the table that have their way here", 8, parts.size)
        assertEquals("nobody knows anything yet", Way.entries, menuWith(offers(emptyList(), emptyList())))
        assertEquals("both have said that they have none of it", always, menuWith(offers(parts, parts)))
        assertEquals("the other one has it, or is switched off", Way.entries, menuWith(offers(parts, emptyList())))
        for (way in Way.entries) way.part?.let { part -> assertEquals("$way", Way.entries - way, menuWith(offers(listOf(part), listOf(part)))) }
    }

    @Test
    fun `an open menu keeps its entries, and the next one is new`() {
        var now by mutableStateOf(offers(emptyList(), emptyList()))
        screen({ CompositionLocalProvider(LocalOffers provides now) { HomeScreen(homeOf(), null, everything, {}, {}) } }) {
            onNodeWithContentDescription("Menu").performTouchInput { click() }
            waitForIdle()
            now = offers(parts, parts)
            waitForIdle()
            assertEquals(Way.entries, inMenu())
            runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            onNodeWithContentDescription("Menu").performTouchInput { click() }
            waitForIdle()
            assertEquals(always, inMenu())
        }
    }

    /** The chat is made long before somebody comes to it, and then stays for as long as the app runs. */
    @Test
    fun `the page beside the board hears what is offered while nobody sees it, and keeps it while somebody does`() {
        var now by mutableStateOf(offers(emptyList(), emptyList()))
        var pane by mutableStateOf(Pane.Board)
        val beside = Beside(false, {}, { _, _ -> Page(own(if (LocalOffers.current.has(AppPart.Search, pc)) "with a search" else "without a search"), null, own("Back")) {} })
        screen({ CompositionLocalProvider(LocalOffers provides now) { HomeScreen(homeOf(), null, everything, {}, {}, beside = beside, pane = pane) } }) {
            mainClock.advanceTimeBy(2_000)
            waitForIdle()
            pane = Pane.Chat
            waitForIdle()
            now = offers(listOf(AppPart.Search), emptyList())
            waitForIdle()
            onNodeWithText("with a search").assertExists()
            pane = Pane.Board
            waitForIdle()
            pane = Pane.Chat
            waitForIdle()
            onNodeWithText("without a search").assertExists()
        }
    }
}

@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.permissions

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onAllNodesWithText
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Lacks
import io.cortexkit.alfonso.bridge.PermissionsShown
import io.cortexkit.alfonso.bridge.permissions.Page
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.things.LocalOffers
import io.cortexkit.alfonso.ui.things.Offers
import org.junit.Assert.assertEquals
import org.junit.Test

/** The tab with the history, which not every computer keeps. */
class OffersTest : ScreenTest() {
    private val shown = PermissionsShown.Holders(Page(emptyList(), true, now, emptyList(), emptyList(), emptyList()))
    private val its = ComputerKey("studio")

    /** A computer that hasn't said anything lacks nothing, and neither does one that has said its whole list. */
    private fun offers(vararg lacks: AppPart) = Offers(listOf(its), if (lacks.isEmpty()) emptyList() else listOf(Lacks(its, lacks.toList())))

    /** Whether these words are on the page, for a computer that lacks [part], for one that only lacks something else, and for one of which nobody knows anything. */
    private fun isThere(words: String, part: AppPart, other: AppPart, page: @Composable () -> Unit): List<Boolean> = listOf(offers(part), offers(other), offers()).map { offers ->
        var found = false
        screen({ CompositionLocalProvider(LocalOffers provides offers, page) }, Display.Long) { found = onAllNodesWithText(words).fetchSemanticsNodes().isNotEmpty() }
        found
    }
    private val onlyWhereOffered = listOf(false, true, true)

    @Test
    fun `the way to the history`() = assertEquals(onlyWhereOffered, isThere("History", AppPart.History, AppPart.Flows) { PermissionsScreen(shown, emptyMap(), {}, {}) })

    @Test
    fun `without it one tab alone is none`() = assertEquals(onlyWhereOffered, isThere("Allowed now", AppPart.History, AppPart.Flows) { PermissionsScreen(shown, emptyMap(), {}, {}) })
}

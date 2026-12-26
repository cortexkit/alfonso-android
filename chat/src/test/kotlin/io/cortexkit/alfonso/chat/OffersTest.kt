@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.chat

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onNodeWithContentDescription
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.Lacks
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.things.LocalOffers
import io.cortexkit.alfonso.ui.things.Offers
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test

/** The search in a chat, which not every computer offers. */
class OffersTest : ScreenTest() {
    private val its = studio

    /** A computer that hasn't said anything lacks nothing, and neither does one that has said its whole list. */
    private fun offers(vararg lacks: AppPart) = Offers(listOf(its), if (lacks.isEmpty()) emptyList() else listOf(Lacks(its, lacks.toList())))

    @Before
    fun beginsAnew() = LastChat.forget()

    @Test
    fun `the button for the search`() {
        val found = listOf(offers(AppPart.Search), offers(AppPart.Flows), offers()).map { now ->
            LastChat.forget()
            var isThere = false
            screen({ CompositionLocalProvider(LocalOffers provides now) { Chat(Shown(conversation), around.copy(on = its)) } }) {
                isThere = onAllNodesWithContentDescription("Search").fetchSemanticsNodes().isNotEmpty()
                // The buttons beside it don't depend on it.
                onNodeWithContentDescription("Needs you").assertExists()
            }
            isThere
        }
        assertEquals(listOf(false, true, true), found)
    }
}

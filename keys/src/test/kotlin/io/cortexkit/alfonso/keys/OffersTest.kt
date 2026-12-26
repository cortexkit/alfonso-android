@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.keys

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Lacks
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.things.LocalOffers
import io.cortexkit.alfonso.ui.things.Offers
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertEquals
import org.junit.Test

/** The tab with the secrets, which not every computer offers. */
class OffersTest : ScreenTest() {
    private val all by lazy { SignIns(now) }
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

    @Composable
    private fun Shown(isSecrets: Boolean = false) = KeysPages(signIns(all.list), 1, null, isSecrets, Means.Fingerprint, {}, {}, null, {})

    @Test
    fun `the way to the secrets`() = assertEquals(onlyWhereOffered, isThere("Secrets", AppPart.Secrets, AppPart.Flows) { Shown() })

    @Test
    fun `the tab in front stays, and whoever goes on from it finds it again`() {
        var isSecrets by mutableStateOf(true)
        screen({ CompositionLocalProvider(LocalOffers provides offers(AppPart.Secrets)) { Shown(isSecrets) } }) {
            onNodeWithText("Secrets").assertExists()
            isSecrets = false
            waitForIdle()
            onNodeWithText("Secrets").assertExists()
        }
    }

    @Test
    fun `no tab goes away while the page is open`() {
        var offered by mutableStateOf(offers())
        screen({ CompositionLocalProvider(LocalOffers provides offered) { Shown() } }) {
            offered = offers(AppPart.Secrets)
            waitForIdle()
            onNodeWithText("Secrets").assertExists()
        }
    }
}

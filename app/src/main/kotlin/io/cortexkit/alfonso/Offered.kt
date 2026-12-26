package io.cortexkit.alfonso

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.bridge.AppFacts
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.ui.things.LocalOffers
import io.cortexkit.alfonso.ui.things.Offers

/** What the paired computers offer, for the screens. Everything, as long as the core has said nothing. */
internal fun offersOf(facts: AppFacts?): Offers = if (facts == null) Offers.Everything else Offers(facts.computers.map { it.key }, facts.lacks)

/** Around everything that the app shows, so that each area can ask whether the way to a page is there. */
@Composable
internal fun WithOffers(core: Core, content: @Composable () -> Unit) {
    val app by core.pages.app.collectAsStateWithLifecycle()
    val now = offersOf(app?.facts)
    // The facts come anew whenever anything in them is new. Another object would have all pages made anew, so an equal one doesn't take its place.
    val offers = remember(now) { now }
    CompositionLocalProvider(LocalOffers provides offers, content)
}

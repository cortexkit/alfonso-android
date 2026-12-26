package io.cortexkit.alfonso

import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.features.HiringAt
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.features.OnHiring
import io.cortexkit.alfonso.bridge.features.OpenHiring
import io.cortexkit.alfonso.hiring.HiringBack
import io.cortexkit.alfonso.hiring.HiringPlaces
import io.cortexkit.alfonso.hiring.HiringProposal
import io.cortexkit.alfonso.hiring.HiringResultOf
import io.cortexkit.alfonso.hiring.HiringWork
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.ProgramPlace
import io.cortexkit.alfonso.navigation.Where
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R

@Composable
internal fun HiringPlace(place: Destination.Hiring, isTop: Boolean, asSheet: Boolean, core: Core, navigator: Navigator, open: OpenPages) {
    val closes: () -> Unit = { navigator.back() }
    AtFeature(core, open, hiringOf(place), core.pages.hiring) { page, send ->
        val does: (OnHiring) -> Unit = { send(Input.Hiring(it)) }
        val facts = page?.page
        when (val at = facts?.at) {
            is HiringAt.Places -> if (asSheet && isTop) HiringPlaces(at.placesPage, facts.hires, does, {
                navigator.open(Destination.Hiring(OpenHiring.Hire(it)))
            }, closes)
            is HiringAt.Hire -> if (asSheet && isTop) HiringResultOf(at.hire, does, navigator::showChat, closes)
            is HiringAt.Form -> if (!asSheet) {
                val toPlaces = !at.form.isProposed
                val back: () -> Unit = if (toPlaces) ({ does(OnHiring.ToPlaces) }) else closes
                val preview = at.form.preview
                val opensPersona = if (preview == null) null else ({ navigator.open(Destination.Persona(at.computer, preview)) })
                HiringWork(
                    at, page.opening, facts.faces, does, navigator::showChat, back, closes, showsResult = isTop, opensPersona,
                    handlesBack = FormBack, opensProgram = { computer, program -> navigator.openProgram(ProgramPlace(computer, program)) },
                )
            }
            is HiringAt.Proposal -> if (!asSheet) HiringProposal(at.proposal, closes)
            null -> when {
                page?.isOver == true && asSheet && isTop -> HiringResultOf(null, does, navigator::showChat, closes)
                asSheet && isTop -> Sheet(closes, say(R.string.hire_a_fonso_title)) { Waiting(say(R.string.standing_not_read)) }
                !asSheet -> Page(say(R.string.hire_a_fonso_title), closes, say(R.string.page_back), hasCome = false) {}
            }
        }
    }
}

private object FormBack : HiringBack {
    @Composable
    override fun Listens(back: () -> Unit) = BackHandler(onBack = back)
}

/** Places and old results lie over the page below, rather than taking up its slot in the animated stack. */
@Composable
internal fun hiringSheet(core: Core, open: OpenPages, where: Where): Destination.Hiring? {
    val place = where.above.lastOrNull { it is Destination.Hiring } as? Destination.Hiring ?: return null
    val newest by core.pages.hiring.collectAsStateWithLifecycle()
    val page = newest?.takeIf { it.opening == open.openingOf(hiringOf(place)) }
    return place.takeIf {
        when (page?.page?.at) {
            is HiringAt.Places, is HiringAt.Hire -> true
            null -> place.opens is OpenHiring.Places || place.opens is OpenHiring.Hire || page?.isOver == true
            else -> false
        }
    }
}

internal fun Destination.isStackPage(hiringSheet: Destination.Hiring?) = when {
    this !is Destination.Hiring -> true
    this == hiringSheet || opens is OpenHiring.Hire -> false
    // The list opened the old result, but neither sheet should hide the page that was behind the list.
    hiringSheet?.opens is OpenHiring.Hire -> false
    else -> true
}

package io.cortexkit.alfonso.home

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.DockCommand
import io.cortexkit.alfonso.bridge.FilterRow
import io.cortexkit.alfonso.bridge.HomeRow
import io.cortexkit.alfonso.ui.Chips
import io.cortexkit.alfonso.ui.FacesTogether
import io.cortexkit.alfonso.ui.HeadedCard
import io.cortexkit.alfonso.ui.SectionAction
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.saidAs
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.FilterWords
import io.cortexkit.alfonso.words.R

/** So many faces have room beside each other on the smallest phone. */
private const val MOST_FACES = 8

/** So many values of one kind stand there at first. */
private const val FIRST_VALUES = 12

/** They are folded only when that hides at least so many: a button that brings one more is a tap for nothing. */
private const val LEAST_HIDDEN = 4

/**
 * Which Fonsos stand in the dock. Each tap counts at once, and the page behind it follows.
 *
 * @param choices null before the core has said what there is to choose.
 * @param shown who is in the dock now.
 */
@Composable
fun FilterSheet(choices: Choices?, shown: List<HomeRow>, does: (DockCommand) -> Unit, onClose: () -> Unit) = Sheet(onClose, say(R.string.home_filter)) {
    if (choices == null) return@Sheet
    val kinds = choices.rows.groupBy { it.value.javaClass }
    val isOn = choices.rows.any { it.isChosen }
    HeadedCard(
        say(FilterWords.fits(choices.facts, isOn)), isVoice = true, action = if (isOn) SectionAction(say(R.string.filter_clear_all)) { does(DockCommand.ClearFilter) } else null,
    ) {
        // The chosen Fonso stays in the dock, also when nothing of the filter fits it. It isn't one of those that are counted then.
        if (choices.facts.fits > 0 && shown.isNotEmpty()) {
            val more = shown.size - MOST_FACES
            FacesTogether(shown.take(MOST_FACES).map { it.face.shown() }, if (more > 0) say(FilterWords.more(more.toLong())) else null)
            Spacer(Modifier.height(6.dp))
        }
    }
    for (values in kinds.values) OneKind(values, does)
}

/** The values of one kind, such as all workspaces. Several of them can be chosen. */
@Composable
private fun OneKind(values: List<FilterRow>, does: (DockCommand) -> Unit) {
    val first = values.first().value
    var showsAll by rememberSaveable(first.javaClass.name) { mutableStateOf(false) }
    val canFold = values.size - FIRST_VALUES >= LEAST_HIDDEN
    // What is chosen is always there, or nobody sees why Fonsos are missing.
    val seen = if (!canFold || showsAll) values else values.filterIndexed { at, one -> at < FIRST_VALUES || one.isChosen }
    // With one Fonso each, as projects mostly have, the numbers would only say "1" again and again.
    val hasNumbers = values.any { it.fonsos > 1 }
    val chosen = values.filter { it.isChosen }
    val clears = if (chosen.isEmpty()) null else SectionAction(say(R.string.filter_clear).saidAs(say(FilterWords.clear(first)))) {
        for (one in chosen) does(DockCommand.Filter(one.value, isChosen = false))
    }
    HeadedCard(say(FilterWords.kind(first)), action = clears, quiet = say(R.string.filter_any)) {
        Chips(
            seen.map { say(FilterWords.name(it)).let { name -> if (hasNumbers) name.saidAs(say(FilterWords.spoken(it))) else name } }, seen.indices.filterTo(HashSet()) { seen[it].isChosen }, { at -> does(DockCommand.Filter(seen[at].value, !seen[at].isChosen)) },
            isOneOf = false, isInCard = true, figures = if (hasNumbers) seen.map { own(it.fonsos.toString()) } else emptyList(),
        )
        if (canFold) Box(Modifier.padding(start = 6.dp)) {
            TextLink(if (showsAll) say(R.string.board_show_fewer) else say(FilterWords.showAll(values.size.toLong())), { showsAll = !showsAll })
        }
    }
}

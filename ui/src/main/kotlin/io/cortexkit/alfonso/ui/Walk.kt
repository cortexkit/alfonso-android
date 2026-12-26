package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp

/**
 * The foot of a sheet that goes through several things of one sort, one after the other: an arrow at each side, and between them which one this is. A line
 * parts it from the page.
 *
 * @param place "12 of 14". It also says why an arrow that leads nowhere is pale.
 * @param before what TalkBack says of the arrow to the one before, and [next] of the other one.
 */
@Composable
fun Walk(place: Words, before: Words, hasBefore: Boolean, onBefore: () -> Unit, next: Words, hasNext: Boolean, onNext: () -> Unit) = Row(
    Modifier.fillMaxWidth().lineAbove(colors.hairline, inside = 0.dp).padding(start = 14.dp, end = 14.dp, top = 10.dp), Arrangement.SpaceBetween, Alignment.CenterVertically,
) {
    val notThere = Press.Not(place, isSaidElsewhere = true)
    RoundButton(Sign.Back, before, onBefore, if (hasBefore) Press.Yes else notThere)
    // Whoever has pressed an arrow hears where they are now.
    Box(Modifier.weight(1f).padding(horizontal = 8.dp).semantics { liveRegion = LiveRegionMode.Polite }) { Paragraph(place, Letters.Small, isCentered = true) }
    RoundButton(Sign.Arrow, next, onNext, if (hasNext) Press.Yes else notThere)
}

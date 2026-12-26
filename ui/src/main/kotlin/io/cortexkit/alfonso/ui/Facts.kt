package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.IntrinsicMeasurable
import androidx.compose.ui.layout.IntrinsicMeasureScope
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.Measurable
import androidx.compose.ui.layout.MeasurePolicy
import androidx.compose.ui.layout.MeasureScope
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

/** @property sign before the name, when each fact of the card has one. */
@Immutable
data class NamedFact(val name: Words, val value: Words, val sign: Sign? = null)

/**
 * A card with the facts about one thing: the names in a narrow column, and the values beside them over as many lines as they need. For values
 * that are whole phrases. A short value that belongs to the end of its line is a [Line].
 *
 * When the letters are so large that the names would take too much of the width, each value stands below its name.
 */
@Composable
fun Facts(facts: List<NamedFact>) {
    val column = remember { NameColumn() }
    Card {
        Layout({ for (fact in facts) OneFact(fact, column) }) { measurables, constraints ->
            // Each row says how much its name wants when it's asked for its smallest width.
            val widest = measurables.maxOfOrNull { it.minIntrinsicWidth(constraints.maxHeight) } ?: 0
            // A longest word of a value that would be torn apart needs the whole width, too.
            val longest = measurables.maxOfOrNull { it.maxIntrinsicWidth(constraints.maxHeight) } ?: 0
            val name = maxOf(widest, NARROWEST.dp.roundToPx())
            column.width = if (name <= constraints.maxWidth * 45 / 100 && name + GAP.dp.roundToPx() + longest <= constraints.maxWidth) name else 0
            val gap = 7.dp.roundToPx()
            val rows = measurables.map { it.measure(Constraints(minWidth = constraints.maxWidth, maxWidth = constraints.maxWidth)) }
            layout(constraints.maxWidth, rows.sumOf { it.height } + gap * (rows.size - 1).coerceAtLeast(0)) {
                var y = 0
                for (row in rows) {
                    row.placeRelative(0, y)
                    y += row.height + gap
                }
            }
        }
    }
}

/** How wide the names of one card are. 0 when the values stand below them. */
@Stable
private class NameColumn {
    var width by mutableIntStateOf(0)
}

@Composable
private fun OneFact(fact: NamedFact, column: NameColumn) {
    val policy = remember(column) { FactPolicy(column) }
    Layout(
        {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                if (fact.sign != null) Drawn(fact.sign, 17.dp, colors.soft)
                Text(fact.name, TextLook.toolDetail, colors.soft)
            }
            Box { Text(fact.value, TextLook.sheetWords, colors.ink) }
        },
        Modifier.semantics(mergeDescendants = true) {}, policy,
    )
}

private class FactPolicy(private val column: NameColumn) : MeasurePolicy {
    override fun MeasureScope.measure(measurables: List<Measurable>, constraints: Constraints) = measurables.let { (left, right) ->
        val whole = constraints.maxWidth
        val narrow = column.width
        if (narrow > 0) {
            val gap = GAP.dp.roundToPx()
            val name = left.measure(Constraints(maxWidth = narrow))
            val value = right.measure(Constraints(maxWidth = (whole - narrow - gap).coerceAtLeast(0)))
            layout(whole, maxOf(name.height, value.height)) {
                // The first lines of both stand at one height, although the value's letters are larger.
                name.placeRelative(0, LOWER.dp.roundToPx().coerceAtMost(maxOf(0, value.height - name.height)))
                value.placeRelative(narrow + gap, 0)
            }
        } else {
            val name = left.measure(Constraints(maxWidth = whole))
            val value = right.measure(Constraints(maxWidth = whole))
            layout(whole, name.height + value.height) {
                name.placeRelative(0, 0)
                value.placeRelative(0, name.height)
            }
        }
    }

    override fun IntrinsicMeasureScope.minIntrinsicWidth(measurables: List<IntrinsicMeasurable>, height: Int) = measurables[0].maxIntrinsicWidth(height)
    override fun IntrinsicMeasureScope.maxIntrinsicWidth(measurables: List<IntrinsicMeasurable>, height: Int) = measurables[1].minIntrinsicWidth(height)
}

private const val NARROWEST = 98
private const val GAP = 12
private const val LOWER = 2

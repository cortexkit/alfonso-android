package io.cortexkit.alfonso.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

/** [Waiting] hasn't begun. [Held] has, and can't go on until something else has happened. */
enum class StepMark { Waiting, Running, Held, Done, Failed }

/** A step's spoken state explains its mark without adding another visible line. */
@Immutable
data class StepLine(val title: Words, val mark: StepMark, val state: Words, val explanation: Words? = null)

/** A short sequence of progress steps. They don't lead anywhere, so they share a card without dividers or touch targets. */
@Composable
fun StepsCard(steps: List<StepLine>) {
    if (steps.isNotEmpty()) Card { Steps(steps) }
}

/** The same inside of a [Card] that has more to say, such as what the steps are for and how to stop them. */
@Composable
fun Steps(steps: List<StepLine>) {
    val firstLine = LocalLook.current.style(TextLook.cardTitle).lineHeight
    val lineHeight = with(LocalDensity.current) { firstLine.toDp() }
    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        for (step in steps) Row(
            Modifier.fillMaxWidth().semantics(mergeDescendants = true) { stateDescription = step.state.said },
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            // Pin the mark to the first line even if the explanation wraps in large type.
            Box(Modifier.width(18.dp).height(lineHeight), Alignment.Center) { StepSign(step.mark) }
            Column {
                val waits = step.mark == StepMark.Waiting
                Text(step.title, if (waits) TextLook.lineName else TextLook.cardTitle, if (waits) colors.soft else colors.ink)
                val tone = when (step.mark) {
                    StepMark.Held -> colors.amber
                    StepMark.Failed -> colors.brick
                    StepMark.Waiting, StepMark.Running, StepMark.Done -> colors.soft
                }
                step.explanation?.let { Text(it, TextLook.toolDetail, tone) }
            }
        }
    }
}

@Composable
private fun StepSign(mark: StepMark) {
    when (mark) {
        StepMark.Waiting -> Drawn(Sign.Ring, 18.dp, colors.faint)
        StepMark.Running -> Wheel(14.dp)
        StepMark.Held -> Drawn(Sign.Clock, 18.dp, colors.amber)
        StepMark.Done -> Box(Modifier.size(14.dp).background(colors.moss, CircleShape), Alignment.Center) {
            Drawn(Sign.Tick, 14.dp, Color.White)
        }
        StepMark.Failed -> {
            val brick = colors.brick
            Canvas(Modifier.size(14.dp)) {
                drawCircle(brick)
                val unit = size.height / 14
                drawLine(Color.White, Offset(center.x, 3.5f * unit), Offset(center.x, 7.5f * unit), 1.3f * unit, StrokeCap.Round)
                drawCircle(Color.White, 0.75f * unit, Offset(center.x, 10.25f * unit))
            }
        }
    }
}

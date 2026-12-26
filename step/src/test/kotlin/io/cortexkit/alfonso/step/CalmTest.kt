@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.step

import androidx.activity.ComponentActivity
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeDown
import androidx.compose.ui.test.swipeUp
import io.cortexkit.alfonso.bridge.OnStep
import io.cortexkit.alfonso.bridge.chat.CallState
import io.cortexkit.alfonso.bridge.chat.First
import io.cortexkit.alfonso.bridge.chat.Origin
import io.cortexkit.alfonso.bridge.chat.Printing
import io.cortexkit.alfonso.bridge.chat.Whole
import io.cortexkit.alfonso.bridge.shells.StepLine
import io.cortexkit.alfonso.bridge.shells.TextId
import io.cortexkit.alfonso.bridge.shells.What
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** A command prints, and somebody reads: nothing moves under their eyes, and the end is followed only while it's in sight. */
class CalmTest : ScreenTest() {
    private var step by mutableStateOf(Samples.running)
    private val heard = ArrayList<OnStep>()
    private val all = HashMap<Long, StepLine>()

    /** The same line is the same object in each page, as the bridge has it. */
    private fun line(number: Long, name: Long = number) = all.getOrPut(number * 1_000_000 + name) { StepLine(number, "row $name of the tides", 0, What.Plain) }

    /** What the command has printed: the lines from [first] to [last], of which those from [here] on have come. */
    private fun prints(first: Long, last: Long, here: Long = first, isOver: Boolean = false, number: Long = 2, shift: Long = 0) {
        val output = Samples.text(number, TextId.Output, (here..last).map { line(it, it - shift) }, first, last - first + 1)
        step = Samples.shown(
            Samples.step(
                Samples.row("Count the tides", state = if (isOver) CallState.Over else CallState.Runs), First.Command(Samples.command.text, null, null),
                Printing(output.text, if (isOver) Origin.Stored else Origin.Running, if (isOver) 0 else (first - 1) * 24, false, shift), if (isOver) Whole.Here else Whole.NotStored,
            ),
            Samples.command, output,
        )
    }

    /** The lines in sight, with how far down each stands. */
    private fun AndroidComposeUiTest<ComponentActivity>.seen(): Map<String, Float> {
        settles()
        return onAllNodes(SemanticsMatcher("a line") { node -> node.config.getOrNull(SemanticsProperties.Text)?.any { it.text.startsWith("row ") } == true }).fetchSemanticsNodes()
            .filter { it.boundsInRoot.height > 0 }.associate { it.config[SemanticsProperties.Text].first().text to it.boundsInRoot.bottom }
    }

    /** Other threads measure, and nothing says when they are done. For what must not move, a moment is enough. */
    private fun AndroidComposeUiTest<ComponentActivity>.settles() = repeat(4) {
        Thread.sleep(60)
        waitForIdle()
    }

    /** This line comes into sight. On a busy server the measuring takes several times as long, so it's waited for and not timed. */
    private fun AndroidComposeUiTest<ComponentActivity>.comes(row: String, meanwhile: () -> Unit = {}) {
        val end = System.nanoTime() + 60_000_000_000
        while (row !in seen()) {
            assertTrue("$row never came", System.nanoTime() < end)
            meanwhile()
        }
    }

    private fun reads(does: AndroidComposeUiTest<ComponentActivity>.() -> Unit) = screen({ StepScreen(step, AroundStep(), { heard += it }) {} }) { does() }

    private fun AndroidComposeUiTest<ComponentActivity>.scrollsUp() = onRoot().performTouchInput { swipeDown(centerY - 200, centerY + 500, 400) }

    private fun assertStays(before: Map<String, Float>, now: Map<String, Float>) {
        val middle = before.entries.sortedBy { it.value }[before.size / 2]
        assertEquals("${middle.key} has moved", middle.value, now[middle.key] ?: -1f, 1f)
    }

    @Test
    fun `the end stays in sight while it's in sight`() {
        prints(1, 200)
        reads {
            comes("row 200 of the tides")
            prints(1, 450, here = 1)
            comes("row 450 of the tides")
            prints(300, 900)
            comes("row 900 of the tides")
            assertEquals(emptyList<OnStep>(), heard.filterIsInstance<OnStep.Follows>())
        }
    }

    @Test
    fun `somebody who has scrolled up stays at their line, also when the core has let go of it`() {
        prints(1, 400)
        reads {
            comes("row 400 of the tides")
            scrollsUp()
            val before = seen()
            assertTrue("row 400 of the tides" !in before)
            assertEquals(listOf(OnStep.Follows(false)), heard.filterIsInstance<OnStep.Follows>())
            prints(1, 700)
            assertStays(before, seen())
            prints(300, 1_000)
            assertStays(before, seen())
            prints(900, 1_600)
            assertStays(before, seen())
            prints(1_500, 2_200)
            assertStays(before, seen())
        }
    }

    @Test
    fun `back at the end it's followed again`() {
        prints(1, 200)
        reads {
            comes("row 200 of the tides")
            scrollsUp()
            assertTrue("row 200 of the tides" !in seen())
            // Nobody knows how far one swipe leads while the lines on the way are still being measured.
            comes("row 200 of the tides") { onRoot().performTouchInput { swipeUp(bottom - 400, top + 400, 60) } }
            assertEquals(listOf(OnStep.Follows(false), OnStep.Follows(true)), heard.filterIsInstance<OnStep.Follows>())
            prints(1, 330)
            comes("row 330 of the tides")
        }
    }

    @Test
    fun `the stored output takes the place of the printed one at the same line`() {
        prints(1, 400)
        reads {
            comes("row 400 of the tides")
            scrollsUp()
            val before = seen()
            // It's stored with 5,000 lines before the first one that the phone had, and only the lines around the reader have come.
            prints(1, 5_400, here = 5_250, isOver = true, number = 7, shift = 5_000)
            assertStays(before, seen())
        }
    }

    @Test
    fun `a stored output begins at its beginning, and asks for nothing that is out of sight`() {
        prints(1, 90_000, here = 1, isOver = true)
        val output = Samples.text(2, TextId.Output, (1L..200).map { line(it) }, 1, 90_000)
        step = Samples.shown(step.step.copy(output = step.step.output!!.copy(text = output.text)), Samples.command, output)
        reads {
            comes("row 1 of the tides")
            assertEquals(emptyList<OnStep>(), heard)
            repeat(4) { onRoot().performTouchInput { swipeUp(bottom - 400, top + 400, 60) } }
            seen()
            assertEquals(201L, ((heard.first { it is OnStep.Lines } as OnStep.Lines).from as io.cortexkit.alfonso.bridge.RowsFrom.At).row)
        }
    }
}

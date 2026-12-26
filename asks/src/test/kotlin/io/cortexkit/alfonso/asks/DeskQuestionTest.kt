@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.asks

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.question.Answering
import io.cortexkit.alfonso.ui.Face
import io.cortexkit.alfonso.ui.LocalWindowLayout
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.WindowLayout
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.colors
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.windowLayout
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class DeskQuestionTest : ScreenTest() {
    @Test
    fun `a question is centered beside the rail with its close button at the end`() = looks(
        "desk-question", listOf(Display.Desk1280, Display.Desk1280Dark),
        before = {
            val page = onNodeWithTag("question-page").fetchSemanticsNode().boundsInRoot
            val close = onNodeWithContentDescription("Close").fetchSemanticsNode().boundsInRoot
            assertEquals(600f * Display.PIXELS, page.width, 1f)
            assertEquals(376f * Display.PIXELS, page.left, 1f)
            assertTrue("close is at the right edge of the question", page.right - close.right in 0f..20f * Display.PIXELS)
        },
    ) { QuestionBesideRail() }

    @Composable
    private fun QuestionBesideRail() {
        val layout = windowLayout(1280.dp, 800.dp) as WindowLayout.Desk
        val question = page(Answering.Plain(options.mapIndexed { index, option -> option.copy(isChosen = index == 0) }, field()))
        CompositionLocalProvider(LocalWindowLayout provides layout) {
            Row(Modifier.fillMaxSize()) {
                Rail(Modifier.width(layout.railWidth))
                Box(Modifier.weight(1f).fillMaxHeight(), contentAlignment = Alignment.TopCenter) {
                    // The app centers the real question in this slot; the rail here is only scenery for the test.
                    Box(Modifier.widthIn(max = 600.dp).fillMaxSize().testTag("question-page")) {
                        QuestionScreen(question, 1, emptyList(), BluePhotos, {}, {})
                    }
                }
            }
        }
    }

    @Composable
    private fun Rail(modifier: Modifier) {
        Column(
            modifier.fillMaxHeight().background(lerp(colors.paper, colors.chosen, 0.60f))
                .windowInsetsPadding(WindowInsets.systemBars.only(WindowInsetsSides.Vertical)).padding(top = 4.dp, bottom = 8.dp),
            verticalArrangement = Arrangement.spacedBy(6.dp), horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            RoundButton(Sign.Menu, own("Menu"), {})
            RoundButton(Sign.Grid, own("All Fonsos"), {})
            Column(Modifier.weight(1f).padding(top = 6.dp), verticalArrangement = Arrangement.spacedBy(7.dp)) {
                for (name in listOf("Harbour", "Tally", "Juniper", "Ember", "Moss", "Wren", "Plum", "Fern")) {
                    val ring = if (name == "Juniper") Modifier.background(colors.card, CircleShape).border(2.dp, colors.ink, CircleShape) else Modifier
                    Box(Modifier.size(52.dp).then(ring), Alignment.Center) { Face(asker(name).face.shown()) }
                }
            }
            RoundButton(Sign.Bell, own("Needs you"), {}, count = 3)
            RoundButton(Sign.Gear, own("Settings"), {})
        }
    }
}

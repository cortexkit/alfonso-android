@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

/** On a tablet two pages can stand beside each other. Each one measures the room that it's given, and not the window. */
class WidthTest : ScreenTest() {
    private val wide = listOf(Display.Tablet)

    /** Two pages, each in a column of so many dp. */
    @Composable
    private fun InColumns(width: Int) = Row {
        Box(Modifier.width(width.dp).fillMaxHeight()) { AList() }
        Box(Modifier.width(width.dp).fillMaxHeight()) { OneThing() }
    }

    @Composable
    private fun AList() = Page(own("studio"), {}, own("Back"), foot = { MainButton(own("Save"), {}) }) {
        section(own("Fonsos"))
        item("card") {
            RowsCard {
                Row(own("Moss"), end = End.Arrow, onTap = {})
                Row(own("Tally"), end = End.Arrow, onTap = {})
            }
        }
    }

    @Composable
    private fun OneThing() = FullPage(own("Sign in"), foot = { MainButton(own("Continue"), {}) }) { MainButton(own("Use a passkey"), {}) }

    @Test
    fun `how it looks`() {
        looks("width-column", wide) { InColumns(500) }
        looks("width-window", wide) { AList() }
        looks("width-window-full", wide) { OneThing() }
        looks("width-sheet", wide) {
            AList()
            Sheet({}, own("Remove studio?"), foot = { MainButton(own("Keep it"), {}) })
        }
    }

    @Test
    fun `a page has margins only when its own room is wider than 600`() {
        // A card, and so each of its rows, begins 16 inside of the page.
        screen({ InColumns(500) }, Display.Tablet) {
            assertEquals(16f, onNodeWithText("Moss").getUnclippedBoundsInRoot().left.value, 0.5f)
            val button = onNodeWithText("Use a passkey").getUnclippedBoundsInRoot()
            assertEquals("the button fills its page", listOf(516f, 984f), listOf(button.left.value, button.right.value))
        }
        screen({ AList() }, Display.Tablet) { assertEquals(316f, onNodeWithText("Moss").getUnclippedBoundsInRoot().left.value, 0.5f) }
        screen({ OneThing() }, Display.Tablet) {
            val button = onNodeWithText("Use a passkey").getUnclippedBoundsInRoot()
            assertEquals(listOf(316f, 884f), listOf(button.left.value, button.right.value))
        }
    }

    @Test
    fun `the margins follow when the room changes while the page is open`() {
        var width by mutableStateOf(500)
        screen({ Box(Modifier.width(width.dp).fillMaxHeight()) { AList() } }, Display.Tablet) {
            for ((new, left) in listOf(500 to 16f, 1000 to 216f, 600 to 16f)) {
                width = new
                waitForIdle()
                assertEquals("$new wide", left, onNodeWithText("Moss").getUnclippedBoundsInRoot().left.value, 0.5f)
            }
        }
    }
}

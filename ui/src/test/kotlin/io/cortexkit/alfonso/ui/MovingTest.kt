@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.ui

import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** A phone that draws while nothing moves on it is warm and soon empty, and nobody sees why. */
class MovingTest : ScreenTest() {
    private lateinit var moving: Moving
    private var goes by mutableStateOf(true)
    private var isAside by mutableStateOf(false)

    private fun shown(does: AndroidComposeUiTest<ComponentActivity>.() -> Unit) = screen({
        moving = rememberMoving(goes)
        Box(Modifier.fillMaxSize()) { Box(Modifier.offset { IntOffset(if (isAside) 5_000 else 0, 0) }.then(moving.seen).size(14.dp)) }
    }, isMoving = true) {
        mainClock.advanceTimeBy(500)
        does()
    }

    private fun AndroidComposeUiTest<ComponentActivity>.goesTo(aside: Boolean) {
        isAside = aside
        // Compose hears of a new place only once Android has laid the page out.
        repeat(5) {
            mainClock.advanceTimeByFrame()
            waitForIdle()
        }
    }

    /** How often it asks for another picture in a second. */
    private fun AndroidComposeUiTest<ComponentActivity>.pictures(): Int {
        val seen = HashSet<Long>()
        val end = mainClock.currentTime + 1_000
        while (mainClock.currentTime < end) {
            mainClock.advanceTimeByFrame()
            seen += moving.time
        }
        return seen.size - 1
    }

    @Test
    fun `it moves while it can be seen, with half of the pictures that the display could show`() = shown {
        val drawn = pictures()
        assertTrue("$drawn in a second", drawn in 25..35)
    }

    @Test
    fun `it stands still on a page beside the one on the screen, and goes on when that page comes`() = shown {
        goesTo(aside = true)
        assertEquals(0, pictures())
        goesTo(aside = false)
        assertTrue(pictures() > 0)
    }

    @Test
    fun `it stands still when it has nothing to move`() = shown {
        goes = false
        mainClock.advanceTimeBy(500)
        assertEquals(0, pictures())
    }
}

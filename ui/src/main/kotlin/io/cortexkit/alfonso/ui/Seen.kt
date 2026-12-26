package io.cortexkit.alfonso.ui

import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput

/**
 * Around a page, for the number that goes back to the core with what the person does.
 *
 * A page can come anew between the moment in which a finger goes down on a button and the one in which it's lifted. What was pressed then counts
 * for the page that the person saw when they put the finger down.
 *
 * @param page the page as it's shown now, or its number.
 * @param content gets a function that says which page was seen. To be asked in the moment in which something is done.
 */
@Composable
fun <T> Seen(page: T, content: @Composable (seen: () -> T) -> Unit) {
    val eyes = remember { Eyes(page) }
    SideEffect { eyes.now = page }
    val watches = Modifier.pointerInput(eyes) {
        awaitEachGesture {
            awaitFirstDown(requireUnconsumed = false, PointerEventPass.Initial)
            eyes.isDown = true
            eyes.atTouch = eyes.now
            do {
                val event = awaitPointerEvent(PointerEventPass.Final)
            } while (event.changes.any { it.pressed })
            // The button has had the same event before this and has done its work.
            eyes.isDown = false
        }
    }
    val seen = remember(eyes) { { if (eyes.isDown) eyes.atTouch else eyes.now } }
    Box(watches) { content(seen) }
}

private class Eyes<T>(var now: T) {
    var atTouch = now
    var isDown = false
}

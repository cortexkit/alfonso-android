package io.cortexkit.alfonso.ui

import android.animation.ValueAnimator
import androidx.compose.animation.core.withInfiniteAnimationFrameMillis
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.onVisibilityChanged
import kotlinx.coroutines.delay

/**
 * The time for something that moves for as long as it's there. Whatever moves without an end asks here for it.
 *
 * It goes on only while the thing can be seen. The pages to the left and right of the one on the screen are made ahead, and a single small wheel
 * on one of them has the phone draw without a pause, although nobody sees anything move.
 */
internal class Moving {
    /** In milliseconds. Read it only while drawing, so that nothing is composed or measured for it. 0 until it goes. */
    var time by mutableLongStateOf(0L)
        internal set
    internal var isSeen by mutableStateOf(false)

    /** Belongs on the thing that moves. */
    val seen = Modifier.onVisibilityChanged(minFractionVisible = 0f) { isSeen = it }
}

/**
 * @param goes whether it moves just now.
 * @param pause for so many milliseconds nothing is drawn after a picture. Without it, one is drawn whenever the display can show one, which is
 * for something large that goes a long way.
 */
@Composable
internal fun rememberMoving(goes: Boolean = true, pause: Long = SMALL): Moving {
    val moving = remember { Moving() }
    val runs = goes && moving.isSeen
    LaunchedEffect(moving, runs) {
        while (runs && ValueAnimator.areAnimatorsEnabled()) {
            withInfiniteAnimationFrameMillis { moving.time = it }
            if (pause > 0) delay(pause)
        }
    }
    return moving
}

/** About 30 pictures in a second. Of something small that turns in its place nobody sees more, and it costs half. */
private const val SMALL = 24L

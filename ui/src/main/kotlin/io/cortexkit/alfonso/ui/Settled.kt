package io.cortexkit.alfonso.ui

import android.view.View
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalView
import kotlinx.coroutines.delay

/** So long nobody can have read what has just come, in milliseconds. */
private const val JUST_COME = 1_000L

/**
 * Whether something that has come by itself has stood for a moment. A finger that was on its way to a button of the page before must not allow
 * anything here. So for its first second a tap does nothing, and nothing looks different.
 *
 * @param about what the person has to have read. When it changes, the moment begins anew.
 */
@Composable
fun rememberSettled(about: Any?): State<Boolean> {
    val settled = remember(about) { mutableStateOf(false) }
    LaunchedEffect(settled) {
        delay(JUST_COME)
        settled.value = true
    }
    return settled
}

/** The screen doesn't go dark for as long as this is there: the person is reading something on another screen, or walking there. */
@Composable
fun KeepsScreenOn() {
    val view: View = LocalView.current
    DisposableEffect(view) {
        view.keepScreenOn = true
        onDispose { view.keepScreenOn = false }
    }
}

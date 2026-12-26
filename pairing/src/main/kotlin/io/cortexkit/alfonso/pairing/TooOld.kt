package io.cortexkit.alfonso.pairing

import androidx.activity.compose.BackHandler
import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.repeatOnLifecycle
import io.cortexkit.alfonso.ui.Failed
import io.cortexkit.alfonso.ui.FullPage
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Strip
import io.cortexkit.alfonso.ui.WholePageOver
import io.cortexkit.alfonso.ui.WithStrip
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R
import kotlinx.coroutines.delay

/** Milliseconds. The app connects anew at its start, after the background and with each change of the network, and each time takes a few seconds. */
private const val PATIENCE = 10_000L

/**
 * All pages, with a strip above them while this version of the app is too old for the services of CortexKit. Only an update ends that, so nobody can
 * close it. The pages stay, because computers in the same network are reached without these services. Only when none is connected does the
 * sentence take the whole screen: above pages that can't load anything, a strip would leave the person guessing.
 *
 * @param goesOn a computer is connected, or a call is running.
 */
@Composable
fun WithTooOld(isTooOld: Boolean, goesOn: Boolean, updates: () -> Unit, pages: @Composable () -> Unit) {
    var hasWaited by remember { mutableStateOf(false) }
    val life = LocalLifecycleOwner.current.lifecycle
    LaunchedEffect(isTooOld, goesOn, life) {
        // The time in the background says nothing about the computers.
        if (isTooOld && !goesOn) life.repeatOnLifecycle(Lifecycle.State.STARTED) {
            delay(PATIENCE)
            hasWaited = true
        } else hasWaited = false
    }
    WithStrip(if (isTooOld && !hasWaited) ({ Strip(say(R.string.app_too_old), say(R.string.app_update), updates) }) else null, pages)
    if (isTooOld && hasWaited) WholePageOver {
        val activity = LocalActivity.current
        BackHandler { activity?.moveTaskToBack(true) }
        FullPage(null) { Failed(say(R.string.app_too_old), say(R.string.app_too_old_stays)) { MainButton(say(R.string.app_update), updates) } }
    }
}

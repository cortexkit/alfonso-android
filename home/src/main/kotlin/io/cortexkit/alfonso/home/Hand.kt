package io.cortexkit.alfonso.home

import android.content.Context
import android.os.Build
import android.os.VibrationEffect
import android.os.Vibrator
import android.view.HapticFeedbackConstants
import android.view.View
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalView
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.HomeRow
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.things.shown
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** What the person has folded and unfolded on the pages of all Fonsos. The core hears nothing of it. The lanes also ask here for faces. */
@Stable
internal class Hand(turned: List<String> = emptyList()) {
    /** Only what isn't as it was at first. */
    private val isOpen = mutableStateMapOf<String, Boolean>().apply { for (one in turned) put(one.drop(1), one[0] == '+') }

    fun isOpen(what: String, atFirst: Boolean = false): Boolean = isOpen[what] ?: atFirst
    fun turns(what: String, to: Boolean) {
        isOpen[what] = to
    }

    /** Everybody in the dock, for the small face of a Fonso that another one waits for. */
    private var rows by mutableStateOf<List<HomeRow>>(emptyList())
    private val faces by derivedStateOf { rows.associate { it.fonso to it.face.shown() } }

    fun knows(rows: List<HomeRow>) {
        if (this.rows !== rows) this.rows = rows
    }

    /** Whoever asks is told only when it's another face. */
    @Composable
    fun faceOf(fonso: FonsoId): FaceOf? = remember(this, fonso) { derivedStateOf { faces[fonso] } }.value

    fun written() = isOpen.map { (what, open) -> (if (open) "+" else "-") + what }
}

@Composable
internal fun rememberHand(): Hand = rememberSaveable(saver = listSaver({ it.written() }, { Hand(it) })) { Hand() }

/**
 * A light tick, or nothing. A cheap phone's motor can only hum, and forty of those in a second feel like a fault. So it ticks only where the motor
 * says that it can, and where the person hasn't switched off that the phone answers to a touch.
 */
@Composable
internal fun rememberTicks(wanted: Boolean): () -> Unit {
    val view = LocalView.current
    var isGood by remember { mutableStateOf(false) }
    // Asking the motor goes to another process.
    LaunchedEffect(view, wanted) { isGood = wanted && withContext(Dispatchers.Default) { view.context.hasGoodMotor() } }
    val ticks = isGood
    return remember(view, ticks) { if (ticks) ({ view.ticks() }) else ({}) }
}

private fun View.ticks() {
    performHapticFeedback(if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) HapticFeedbackConstants.SEGMENT_FREQUENT_TICK else HapticFeedbackConstants.CLOCK_TICK)
}

private fun Context.hasGoodMotor(): Boolean {
    val motor = getSystemService(Vibrator::class.java) ?: return false
    if (!motor.hasVibrator()) return false
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) return motor.hasAmplitudeControl()
    return motor.areAllPrimitivesSupported(VibrationEffect.Composition.PRIMITIVE_TICK)
}

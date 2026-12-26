package io.cortexkit.alfonso.ui

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.tween
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.offset
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.nestedscroll.NestedScrollConnection
import androidx.compose.ui.input.nestedscroll.NestedScrollSource
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.Velocity
import androidx.compose.ui.unit.dp
import kotlin.math.roundToInt
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch

/**
 * What pulling a page down does.
 *
 * @param name what TalkBack offers in its place, because nobody can pull with it: "Refresh".
 * @param isUnderWay it's being read anew. Then a wheel turns above the page, whoever has asked for it.
 */
class Pull(internal val name: Words, internal val isUnderWay: Boolean, internal val onPull: () -> Unit)

/** The list moves down behind the finger, half as far, and shows the wheel. */
@Composable
internal fun Pulled(pull: Pull, list: @Composable (Modifier) -> Unit) {
    val density = LocalDensity.current
    val scope = rememberCoroutineScope()
    val hand = remember(density, scope) { with(density) { Hand(scope, far = 64.dp.toPx(), rests = 40.dp.toPx()) } }
    hand.onPull = rememberUpdatedState(pull.onPull).value
    LaunchedEffect(pull.isUnderWay) { hand.isUnderWay(pull.isUnderWay) }
    val name = pull.name.said
    val reads = pull.onPull
    Box(Modifier.fillMaxSize().nestedScroll(hand)) {
        val isSeen by remember(hand) { derivedStateOf { hand.down.value > 0f } }
        if (isSeen) Box(Modifier.align(Alignment.TopCenter).offset { IntOffset(0, (hand.down.value - 30.dp.toPx()).roundToInt()) }) { Wheel(20.dp) }
        list(
            Modifier.graphicsLayer { translationY = hand.down.value }.semantics {
                customActions = listOf(CustomAccessibilityAction(name) { reads(); true })
            },
        )
    }
}

@Stable
private class Hand(private val scope: CoroutineScope, private val far: Float, private val rests: Float) : NestedScrollConnection {
    val down = Animatable(0f)
    var onPull: () -> Unit = {}
    private var isReading = false

    suspend fun isUnderWay(now: Boolean) {
        isReading = now
        down.animateTo(if (now) rests else 0f, tween(200))
    }

    private fun moves(by: Float) = scope.launch { down.snapTo((down.value + by).coerceIn(0f, far * 1.5f)) }

    override fun onPreScroll(available: Offset, source: NestedScrollSource): Offset {
        if (down.value <= 0f || available.y >= 0f || source != NestedScrollSource.UserInput) return Offset.Zero
        val used = maxOf(available.y, -down.value * 2)
        moves(used / 2)
        return Offset(0f, used)
    }

    override fun onPostScroll(consumed: Offset, available: Offset, source: NestedScrollSource): Offset {
        if (available.y <= 0f || source != NestedScrollSource.UserInput) return Offset.Zero
        moves(available.y / 2)
        return Offset(0f, available.y)
    }

    override suspend fun onPreFling(available: Velocity): Velocity {
        if (down.value <= 0f) return Velocity.Zero
        if (down.value >= far && !isReading) onPull()
        // The page says a moment later that it reads, and then the list comes back to the place below the wheel.
        scope.launch { down.animateTo(if (isReading) rests else 0f, tween(200)) }
        return available
    }
}

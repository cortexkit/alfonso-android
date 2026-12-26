package io.cortexkit.alfonso.ui

import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** How the app lays out its pages; an individual page only needs the space it is given. */
sealed interface WindowLayout {
    data object Phone : WindowLayout
    data class Desk(val boardWidth: Dp, val hasWaitingColumn: Boolean) : WindowLayout {
        val railWidth: Dp get() = 72.dp
    }
}

fun windowLayout(width: Dp, height: Dp): WindowLayout = when {
    width < 720.dp || height < 480.dp -> WindowLayout.Phone
    else -> WindowLayout.Desk(if (width < 1100.dp) 340.dp else 360.dp, width >= 1000.dp)
}

val LocalWindowLayout = staticCompositionLocalOf<WindowLayout> { WindowLayout.Phone }

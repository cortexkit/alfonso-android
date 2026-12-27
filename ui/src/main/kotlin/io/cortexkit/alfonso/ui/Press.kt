package io.cortexkit.alfonso.ui

import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.layout
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

/**
 * How it stands with something that can be pressed. Everything that is pressed takes one, because a pale button alone looks like a fault, and
 * because after a press there are three ends and not two: done, refused, and nobody knows.
 */
@Immutable
sealed interface Press {
    data object Yes : Press

    /** It was pressed and isn't done yet. A wheel turns, the words stay, and it can't be pressed. */
    data object UnderWay : Press

    /** Nobody knows whether it has arrived. [words] stand below it: "Checking…". */
    data class Unsure(val words: Words) : Press

    /**
     * Not now. It's pale, and [why] stands below it: "Scroll down to allow".
     *
     * @property isSaidElsewhere [why] stands on the page already, once for several of these or where there's more room than here. Then it isn't
     *   repeated below, and only TalkBack says it with the thing itself, because nobody who can't see finds it otherwise.
     */
    data class Not(val why: Words? = null, val isSaidElsewhere: Boolean = false) : Press
}

internal val Press.isPale get() = this is Press.Not || this is Press.Unsure

/** What stands below something that can't be pressed. */
internal val Press.reason: Words? get() = when (this) {
    Press.Yes, Press.UnderWay -> null
    is Press.Unsure -> words
    is Press.Not -> if (isSaidElsewhere) null else why
}

/** The words below something that can't be pressed, with a wheel while the app is still finding out. */
@Composable
internal fun Reason(press: Press, modifier: Modifier = Modifier) {
    val words = press.reason ?: return
    Row(modifier.padding(top = 6.dp), verticalAlignment = Alignment.CenterVertically) {
        if (press is Press.Unsure) {
            Wheel()
            Spacer(Modifier.width(8.dp))
        }
        Text(words, TextLook.toolDetail, colors.soft)
    }
}

/** The touch, and what TalkBack says of it. Where it can't be pressed, TalkBack says that, too, and that something is under way. */
@Composable
internal fun Modifier.pressed(press: Press, corners: Dp, role: Role = Role.Button, inside: Dp = 0.dp, onHold: (() -> Unit)? = null, onPress: () -> Unit): Modifier {
    val indication = LocalLook.current.pressed.with(corners, inside)
    val busy = when {
        press == Press.UnderWay -> semantics { progressBarRangeInfo = ProgressBarRangeInfo.Indeterminate }
        press is Press.Not && press.why != null && press.isSaidElsewhere -> semantics { stateDescription = press.why.said }
        else -> this
    }
    if (onHold != null) return busy.combinedClickable(interactionSource = null, indication = indication, enabled = press == Press.Yes, role = role, onLongClick = onHold, onClick = onPress)
    return busy.clickable(interactionSource = null, indication = indication, enabled = press == Press.Yes, role = role, onClick = onPress)
}

/**
 * Gives something small the room of 48 in which a finger finds it. Compose takes a touch beside a small thing for it, too, but only this room
 * keeps two of them from getting in each other's way.
 */
internal fun Modifier.roomForFinger(): Modifier = layout { measurable, constraints ->
    val inside = measurable.measure(constraints.copy(minHeight = 0))
    val least = 48.dp.roundToPx()
    val width = maxOf(inside.width, minOf(least, constraints.maxWidth), constraints.minWidth)
    val height = maxOf(inside.height, least, constraints.minHeight)
    layout(width, height) { inside.place((width - inside.width) / 2, (height - inside.height) / 2) }
}

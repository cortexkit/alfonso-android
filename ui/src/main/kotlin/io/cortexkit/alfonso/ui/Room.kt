package io.cortexkit.alfonso.ui

import android.graphics.Canvas
import android.graphics.Rect
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

// For a page that isn't a list: one large picture that a finger moves.

/**
 * A page whose content takes all the room below the bar and moves by itself. It goes on behind Android's bar and fades into the paper at both
 * edges, so that nobody takes an edge for the end of it.
 *
 * @param above some words that stay above it. When there's nothing else to show, they are the page.
 * @param hasCome as for a [Page].
 * @param content null when there is nothing to move, only [above].
 */
@Composable
fun RoomPage(
    title: Words?, onBack: () -> Unit, back: Words, above: (@Composable ColumnScope.() -> Unit)? = null, hasCome: Boolean = true,
    content: (@Composable BoxScope.() -> Unit)?,
) = Frame(bar = { Bar(title, null, onBack, back, isOver = false, actions = null) }, foot = null, last = null, fades = { Fades(0f, 0f) }, onDrawn = null) {
    if (!hasCome) return@Frame ComesLate()
    val paper = colors.paper
    Column(Modifier.fillMaxSize()) {
        above?.invoke(this)
        if (content != null) Box(
            Modifier.fillMaxWidth().weight(1f).clipToBounds().drawWithContent {
                drawContent()
                val height = FADE.toPx()
                val none = paper.copy(alpha = 0f)
                drawRect(Brush.verticalGradient(listOf(paper, none), 0f, height), size = Size(size.width, height))
                val lower = 2 * height
                drawRect(Brush.verticalGradient(listOf(none, paper), size.height - lower, size.height), Offset(0f, size.height - lower), Size(size.width, lower))
            },
            content = content,
        )
    }
}

/** Something to press that floats above what is moved, at its lower end: "What's running". With a wheel while that is what it leads to. */
@Composable
fun BoxScope.FloatingButton(words: Words, onPress: () -> Unit, isUnderWay: Boolean = false, sign: Sign? = null) = Box(
    Modifier.align(Alignment.BottomEnd).navigationBarsPadding().padding(16.dp).roomForFinger(),
) {
    Row(
        Modifier.cardBack(LocalLook.current, 22.dp, Shadow.Floating).pressed(Press.Yes, 22.dp, onPress = onPress).heightIn(min = 44.dp).padding(horizontal = 17.dp, vertical = 8.dp),
        Arrangement.spacedBy(8.dp), Alignment.CenterVertically,
    ) {
        if (isUnderWay) Wheel() else if (sign != null) Drawn(sign, 18.dp, colors.ink)
        Text(words, TextLook.halfButton, colors.ink)
    }
}

/**
 * One thing that is drawn by somebody else and stands here for TalkBack alone. A finger doesn't find it: whoever draws it hears of that, too.
 *
 * @param does what a double tap does: "Opens its chat". Null for something that is only read.
 */
@Composable
fun Modifier.stop(name: Words, does: Words?, onPress: () -> Unit): Modifier {
    val presses by rememberUpdatedState(onPress)
    return semantics {
        contentDescription = name.said
        if (does != null) {
            role = Role.Button
            onClick(does.said) {
                presses()
                true
            }
        }
    }
}

/**
 * The back of a card for something that draws many of them itself: the same prepared picture as below every other card.
 *
 * [draw] can be called for any number of cards in one picture.
 */
@Stable
class CardBack internal constructor(look: Look, radius: Dp, density: Density) {
    private val picture = CardPicture.of(look, radius, density)

    /** @param area the card itself, in pixels. Its shadow lies outside of that. */
    fun draw(canvas: Canvas, area: Rect) {
        area.inset(-picture.room, -picture.room)
        picture.draw(canvas, area)
        area.inset(picture.room, picture.room)
    }
}

@Composable
fun rememberCardBack(radius: Dp): CardBack {
    val look = LocalLook.current
    val density = LocalDensity.current
    return remember(look, radius, density) { CardBack(look, radius, density) }
}

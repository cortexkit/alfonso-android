package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

/** What has become of something that was sent. */
enum class Came {
    /** It's on its way. */
    UnderWay,

    /** It has arrived. */
    There,

    /** It waits, and goes by itself. */
    Later,

    /** Nobody can find out. */
    Unknown,

    /** It didn't go, and won't by itself. */
    Not,
}

/** Never alone: the words beside it say the same. */
@Composable
internal fun CameSign(came: Came, size: Dp) {
    val look = colors
    val color = when (came) {
        Came.UnderWay -> look.soft
        Came.There -> look.moss
        Came.Later, Came.Unknown -> look.amber
        Came.Not -> look.brick
    }
    val ground = when (came) {
        Came.UnderWay -> look.chosen
        Came.Later, Came.Unknown -> look.wash
        Came.There, Came.Not -> color.copy(alpha = 0.13f)
    }
    val sign = when (came) {
        Came.UnderWay -> null
        Came.There -> Sign.Tick
        Came.Later -> Sign.Clock
        Came.Unknown, Came.Not -> Sign.Exclaims
    }
    Box(Modifier.size(size).box(ground, size / 2), Alignment.Center) { if (sign == null) Wheel(size / 2) else Drawn(sign, size * 0.6f, color) }
}

/**
 * To whom something went and what has become of it, as all that a sheet has to say. TalkBack says it by itself, and again when it changes.
 *
 * @param who the face of a Fonso. Without one, [sign] stands in its place.
 * @param second why, when it didn't go.
 * @param note a quiet line below that: what can be done now.
 */
@Composable
fun CameOf(who: FaceOf?, sign: Sign, came: Came, words: Words, second: Words? = null, note: Words? = null) {
    val look = colors
    Column(
        Modifier.fillMaxWidth().padding(start = 30.dp, end = 30.dp, top = 18.dp, bottom = 48.dp).semantics(mergeDescendants = true) { liveRegion = LiveRegionMode.Polite },
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            if (who != null) Face(who, FaceSize.Large) else Box(Modifier.size(56.dp).box(look.chosen, 28.dp), Alignment.Center) { Drawn(sign, 26.dp, look.soft) }
            CameSign(came, 56.dp)
        }
        Text(words, TextLook.sheetTitle, look.ink, Modifier.padding(top = 20.dp), TextAlign.Center)
        if (second != null) Text(second, TextLook.sheetWords, look.soft, Modifier.padding(top = 6.dp), TextAlign.Center)
        if (note != null) Text(note, TextLook.toolDetail, look.soft, Modifier.padding(top = 14.dp), TextAlign.Center)
    }
}

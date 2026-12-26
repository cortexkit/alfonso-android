package io.cortexkit.alfonso.ui

import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook
import kotlin.math.roundToInt

/** How far something is that the person has written. */
enum class Reached { OnItsWay, Sent, There }

/**
 * One entry of a talk about something, as below a question. The person's own stand at the end of the line, the others at its beginning.
 *
 * @param time when it was written.
 * @param reached a sign beside the time. [says] has the same in words, for whoever doesn't know the signs or can't see them: "Reached Juniper at 14:04".
 * @param content the words, and what goes with them.
 */
@Composable
fun Bubble(isOwn: Boolean, who: Words, time: Words?, reached: Reached? = null, says: Words? = null, content: @Composable ColumnScope.() -> Unit) {
    val look = colors
    BoxWithConstraints(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 8.dp).fillMaxWidth(), if (isOwn) Alignment.CenterEnd else Alignment.CenterStart) {
        Column(
            Modifier.semantics(mergeDescendants = true) {}.widthIn(max = maxWidth * if (isOwn) 0.84f else 0.94f).box(if (isOwn) look.chosen else look.reply, 18.dp)
                .padding(horizontal = 13.dp, vertical = 9.dp),
            Arrangement.spacedBy(2.dp), if (isOwn) Alignment.End else Alignment.Start,
        ) {
            Text(who, TextLook.meta, look.soft)
            content()
            if (time != null || reached != null) {
                val name = if (says == null) Modifier else Modifier.clearAndSetSemantics { contentDescription = says.said }
                Row(name, Arrangement.spacedBy(5.dp), Alignment.CenterVertically) {
                    if (time != null) Text(time, TextLook.meta, look.soft)
                    when (reached) {
                        null -> Unit
                        Reached.OnItsWay -> Wheel(12.dp)
                        Reached.Sent -> Drawn(Sign.Tick, 14.dp, look.soft)
                        Reached.There -> Drawn(Sign.Ticks, 14.dp, look.moss)
                    }
                }
            }
        }
    }
}

/**
 * One thing that was said in a talk that is over, as a chat shows it: the person's own at the end of the line, the others' at its beginning.
 *
 * @param who only for TalkBack, which can't see at which side it stands.
 */
@Composable
fun Spoken(isOwn: Boolean, who: Words, words: Words) {
    val look = colors
    BoxWithConstraints(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp).fillMaxWidth(), if (isOwn) Alignment.CenterEnd else Alignment.CenterStart) {
        Box(
            Modifier.widthIn(max = maxWidth * if (isOwn) 0.84f else 0.94f).box(if (isOwn) look.chosen else look.reply, 18.dp)
                .padding(horizontal = 14.dp, vertical = if (isOwn) 10.dp else 12.dp),
        ) { Text(words, TextLook.body, look.ink, Modifier.semantics { contentDescription = "${who.said}, ${words.said}" }) }
    }
}

/** A few words of the app itself in the middle of a talk, such as that its beginning isn't here. */
@Composable
fun Aside(words: Words) =
    Text(words, TextLook.toolDetail, colors.soft, Modifier.fillMaxWidth().padding(start = 46.dp, end = 46.dp, top = 8.dp, bottom = 20.dp), TextAlign.Center)

/** Where the little pictures of the person's own photos come from. */
interface LittlePictures {
    /**
     * The picture, or null until it's there. It never waits for the storage.
     *
     * @param file the name of the photo in the app's folder.
     */
    fun picture(file: String): State<ImageBitmap?>
}

/**
 * A photo that goes along with something.
 *
 * @param picture null while it's still being made ready. Then a wheel turns in its place.
 * @param name what TalkBack says of it.
 * @param remove what TalkBack says of the button that takes it out: "Remove photo". Without [onRemove] there's no button.
 * @param isWrong it couldn't go, and the words below the photos say why.
 * @param open what [onOpen] does, for TalkBack's menu. The button for taking it out lies over a part of the photo, and so the photo itself isn't a
 *   button for TalkBack: the place of one would be under the other.
 * @param onOpen a tap on the photo.
 */
@Composable
fun PhotoTile(picture: State<ImageBitmap?>?, name: Words, remove: Words, onRemove: (() -> Unit)?, isWrong: Boolean = false, open: Words? = null, onOpen: (() -> Unit)? = null) {
    val look = colors
    val opens by rememberUpdatedState(onOpen)
    val tapped = if (onOpen == null) Modifier else Modifier.pointerInput(Unit) { detectTapGestures { opens?.invoke() } }
    // The button lies over the corner of the photo and has its own room for a finger, so the place is wider than the photo.
    Box(Modifier.size(82.dp, 78.dp)) {
        Box(
            Modifier.align(Alignment.BottomStart).size(68.dp).clip(RoundedCornerShape(12.dp)).then(tapped).semantics {
                contentDescription = name.said
                if (open != null) customActions = listOf(CustomAccessibilityAction(open.said) { opens?.invoke(); true })
            }.drawBehind {
                drawRect(look.chosen)
                val image = picture?.value ?: return@drawBehind
                // It fills its place, and what is too long is cut off at both sides.
                val scale = maxOf(size.width / image.width, size.height / image.height)
                val part = IntSize((size.width / scale).roundToInt().coerceAtMost(image.width), (size.height / scale).roundToInt().coerceAtMost(image.height))
                val from = IntOffset((image.width - part.width) / 2, (image.height - part.height) / 2)
                drawImage(image, from, part, dstSize = IntSize(size.width.roundToInt(), size.height.roundToInt()), filterQuality = FilterQuality.Medium)
            },
            Alignment.Center,
        ) { if (picture == null) Wheel(18.dp) }
        if (isWrong) Box(Modifier.align(Alignment.BottomStart).padding(6.dp)) { Dot(Stands.Wrong, 11, Modifier, ring = look.card) }
        if (onRemove != null) {
            Box(
                Modifier.align(Alignment.TopEnd).offset(4.dp, (-6).dp).semantics { contentDescription = remove.said }.roomForFinger().pressed(Press.Yes, 24.dp, onPress = onRemove),
                Alignment.Center,
            ) { Box(Modifier.size(24.dp).box(look.card, 12.dp, look.hairline), Alignment.Center) { Drawn(Sign.Close, 14.dp, look.ink) } }
        }
    }
}

/** The photos beside each other. They go on in the next line. */
@Composable
fun Photos(content: @Composable () -> Unit) = FlowRow { content() }

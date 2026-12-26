package io.cortexkit.alfonso.documents

import android.graphics.drawable.AnimatedImageDrawable
import android.graphics.drawable.Drawable
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.tween
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.calculateCentroid
import androidx.compose.foundation.gestures.calculatePan
import androidx.compose.foundation.gestures.calculateZoom
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.positionChanged
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalResources
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.toSize
import io.cortexkit.alfonso.bridge.documents.Kind
import io.cortexkit.alfonso.bridge.documents.Sign as OfKind
import io.cortexkit.alfonso.bridge.documents.Stored
import io.cortexkit.alfonso.ui.BlackButton
import io.cortexkit.alfonso.ui.BlackPage
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.WordsOnBlack
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.text
import io.cortexkit.alfonso.words.DocumentWords
import io.cortexkit.alfonso.words.R
import kotlin.math.abs
import kotlin.math.roundToInt
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** A picture on black. Two fingers make it up to four times as large, a tap hides the buttons, and a pull downwards closes it. */
@Composable
internal fun PicturePage(paper: Paper, file: Stored?, around: AroundPaper, files: PaperFiles, does: (OnPaper) -> Unit, goes: (ToPaper) -> Unit) {
    val page = paper.news.page
    val handing = rememberHanding(paper, does, goes)
    var areButtonsShown by rememberSaveable { mutableStateOf(true) }
    val screen = LocalResources.current.displayMetrics.let { maxOf(it.widthPixels, it.heightPixels) }
    val small = pictureOf(page.small, files, screen)
    val whole = pictureOf(file, files, 2 * screen)
    val shown = whole as? PaperFiles.Drawn.Here ?: small as? PaperFiles.Drawn.Here
    val close = { goes(ToPaper.Close) }
    BlackPage(
        start = { if (areButtonsShown) BlackButton(Sign.Close, say(R.string.page_close), close) },
        end = { if (areButtonsShown && paper.news.offers != null && file != null) FileButtons(handing) },
        foot = {},
    ) {
        when {
            shown != null -> Enlarged(shown, page.name, { areButtonsShown = !areButtonsShown }, close)
            whole == PaperFiles.Drawn.Unreadable -> WordsOnBlack(say(R.string.picture_unreadable))
            else -> Unit
        }
        if (areButtonsShown) SourceIsGoneOnBlack(page)
        // It goes on being looked at while the large one is on its way, and only a wait that somebody notices is said.
        if (shown == null && whole != PaperFiles.Drawn.Unreadable) ComesOnBlack(DocumentWords.progress(page)?.let { say(it) })
    }
}

/** What can be done with a file, on black. */
@Composable
internal fun FileButtons(handing: Handing, isWhole: Boolean = true) {
    if (isWhole) BlackButton(Sign.Save, say(R.string.document_save), handing::save)
    BlackButton(Sign.Share, say(R.string.written_share), handing::share, isAble = handing.press(Handing.Wanted.Share) == Press.Yes)
}

/** Null until it's there. A file that has gone is asked for once more, and until it's back the page waits. */
@Composable
private fun pictureOf(file: Stored?, files: PaperFiles, most: Int): PaperFiles.Drawn? {
    if (file == null) return null
    val drawn by produceState<PaperFiles.Drawn?>(null, file, files, most) {
        value = withContext(Dispatchers.IO) { files.picture(file, most) }
        if (value == PaperFiles.Drawn.Gone) files.isGone(file)
    }
    return drawn
}

/** How much larger a picture is, and which part of it is seen. Android can make the page anew, and it stays. */
@Stable
private class Zoom(scale: Float, x: Float, y: Float) {
    var scale by mutableFloatStateOf(scale)

    /** From the middle of the screen to the middle of the picture, as a part of the screen, so that it's right after the phone was turned, too. */
    var x by mutableFloatStateOf(x)
    var y by mutableFloatStateOf(y)
    val pulled = Animatable(0f)
    var room = Size.Zero
    var inside = Size.Zero

    fun change(by: Float, around: Offset, pan: Offset) {
        val before = scale
        scale = (scale * by).coerceIn(1f, MOST)
        val real = scale / before
        // What is between the two fingers stays there.
        val middle = Offset(room.width * (0.5f + x), room.height * (0.5f + y))
        val moved = around + (middle - around) * real + pan
        at(moved)
    }

    private fun at(middle: Offset) {
        // No edge of the picture comes further in than the edge of the screen, unless it's smaller than that.
        val beyondX = maxOf(0f, (inside.width * scale - room.width) / 2)
        val beyondY = maxOf(0f, (inside.height * scale - room.height) / 2)
        x = (middle.x - room.width / 2).coerceIn(-beyondX, beyondX) / room.width
        y = (middle.y - room.height / 2).coerceIn(-beyondY, beyondY) / room.height
    }

    /** Whether the picture can go on to this side. If not, the movement belongs to whoever is around. */
    fun canMove(dx: Float): Boolean {
        val beyond = maxOf(0f, (inside.width * scale - room.width) / 2)
        return dx > 0 && x * room.width < beyond - 1 || dx < 0 && x * room.width > 1 - beyond
    }

    companion object {
        const val MOST = 4f
        const val TWICE = 2.5f
        val Saver = listSaver<Zoom, Float>({ listOf(it.scale, it.x, it.y) }, { Zoom(it[0], it[1], it[2]) })
    }
}

@Composable
private fun Enlarged(of: PaperFiles.Drawn.Here, name: String?, onTap: () -> Unit, onClose: () -> Unit) {
    val picture = of.picture
    val zoom = rememberSaveable(saver = Zoom.Saver) { Zoom(1f, 0f, 0f) }
    val scope = rememberCoroutineScope()
    val taps by rememberUpdatedState(onTap)
    val closes by rememberUpdatedState(onClose)
    val says = name ?: say(DocumentWords.kind(Kind.Other(OfKind.Picture))).let { text(it) }
    var frames by remember(picture) { mutableIntStateOf(0) }
    DisposableEffect(picture) {
        val moves = picture as? AnimatedImageDrawable
        picture.callback = object : Drawable.Callback {
            override fun invalidateDrawable(who: Drawable) {
                frames++
            }

            override fun scheduleDrawable(who: Drawable, what: Runnable, at: Long) = Unit
            override fun unscheduleDrawable(who: Drawable, what: Runnable) = Unit
        }
        moves?.start()
        onDispose {
            moves?.stop()
            picture.callback = null
        }
    }
    fun fits(room: Size) {
        zoom.room = room
        val wide = picture.intrinsicWidth.toFloat().coerceAtLeast(1f)
        val high = picture.intrinsicHeight.toFloat().coerceAtLeast(1f)
        val scale = minOf(room.width / wide, room.height / high)
        zoom.inside = Size(wide * scale, high * scale)
    }
    Spacer(
        Modifier.fillMaxSize().semantics {
            contentDescription = says
            role = Role.Image
        }.onSizeChanged { fits(it.toSize()) }
            .pointerInput(zoom) {
                detectTapGestures(
                    onTap = { taps() },
                    onDoubleTap = { at -> zoom.change(if (zoom.scale > 1f) 1f / zoom.scale else Zoom.TWICE, at, Offset.Zero) },
                )
            }
            .pointerInput(zoom) {
                awaitEachGesture {
                    awaitFirstDown(requireUnconsumed = false)
                    var isPull = false
                    var past = Offset.Zero
                    do {
                        val event = awaitPointerEvent()
                        val pan = event.calculatePan()
                        val by = event.calculateZoom()
                        past += pan
                        val isOne = event.changes.count { it.pressed } == 1
                        // At its own size nothing can be moved, so a pull downwards takes the whole picture away.
                        if (isOne && zoom.scale == 1f && !isPull) isPull = past.y > viewConfiguration.touchSlop && past.y > 2 * abs(past.x)
                        if (isPull) scope.launch { zoom.pulled.snapTo((zoom.pulled.value + pan.y).coerceAtLeast(0f)) }
                        else if (by != 1f || zoom.scale > 1f && (pan.y != 0f || zoom.canMove(pan.x))) zoom.change(by, event.calculateCentroid(useCurrent = false).takeIf { it != Offset.Unspecified } ?: Offset.Zero, pan)
                        else continue
                        event.changes.forEach { if (it.positionChanged()) it.consume() }
                    } while (event.changes.any { it.pressed })
                    if (isPull) {
                        if (zoom.pulled.value > size.height / 6) closes() else scope.launch { zoom.pulled.animateTo(0f, tween(150)) }
                    }
                }
            }
            .drawBehind {
                frames
                fits(size)
                val wide = zoom.inside.width * zoom.scale
                val high = zoom.inside.height * zoom.scale
                val left = size.width * (0.5f + zoom.x) - wide / 2
                val top = size.height * (0.5f + zoom.y) - high / 2 + zoom.pulled.value
                picture.setBounds(left.roundToInt(), top.roundToInt(), (left + wide).roundToInt(), (top + high).roundToInt())
                picture.isFilterBitmap = true
                drawIntoCanvas { picture.draw(it.nativeCanvas) }
            },
    )
}

@Composable
internal fun ComesOnBlack(words: io.cortexkit.alfonso.ui.Words?) {
    var isLate by remember { mutableStateOf(false) }
    LaunchedEffect(Unit) {
        kotlinx.coroutines.delay(300)
        isLate = true
    }
    if (isLate) WordsOnBlack(null, isUnderWay = true, second = words)
}

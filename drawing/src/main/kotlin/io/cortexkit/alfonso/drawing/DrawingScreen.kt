package io.cortexkit.alfonso.drawing

import android.app.ActivityManager
import android.content.Context
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.Saver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalViewConfiguration
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.PlatformTextStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.style.TextDirection
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.Face
import io.cortexkit.alfonso.ui.BlackBar
import io.cortexkit.alfonso.ui.BlackButton
import io.cortexkit.alfonso.ui.BlackChoice
import io.cortexkit.alfonso.ui.BlackNote
import io.cortexkit.alfonso.ui.BlackPage
import io.cortexkit.alfonso.ui.BlackRoom
import io.cortexkit.alfonso.ui.BlackSplit
import io.cortexkit.alfonso.ui.BlackWaiting
import io.cortexkit.alfonso.ui.BlackWords
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.WhiteButton
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.text
import io.cortexkit.alfonso.words.R
import java.io.File
import kotlin.math.roundToInt
import kotlinx.coroutines.launch

/**
 * The board: a photo, or an empty sheet, with tools to draw on it.
 *
 * It never changes [photo]. What comes out is a new file, and what the photo's file says beside its picture isn't in there. Whoever gets it
 * puts it in the photo's place and deletes the old one afterwards.
 *
 * @param photo null for an empty sheet.
 * @param into the folder for the new file. The board deletes what it has begun there and not finished, and nothing else.
 * @param onClose also after "Done" when nothing was drawn. The photo stays as it is then.
 */
@Composable
fun DrawingScreen(photo: File?, into: File, onClose: () -> Unit, onDone: (DrawnPicture) -> Unit) {
    val context = LocalContext.current.applicationContext
    val desk = rememberSaveable(photo, saver = remember(context) { saverOf(photo == null, context) }) { Desk(photo == null, Keeper(context), null) }
    val scope = rememberCoroutineScope()
    LaunchedEffect(desk) { desk.opens(photo, into) }
    BoardPage(
        desk,
        onClose = {
            desk.leaves()
            onClose()
        },
        onSave = {
            scope.launch {
                val made = desk.makes(photo, into, memoryOf(context)) ?: return@launch
                desk.leaves()
                onDone(made)
            }
        },
    )
}

/** What Android keeps for it while the app is behind another one. */
internal fun saverOf(isSheet: Boolean, context: Context) = Saver<Desk, List<Any>>(
    save = { desk -> desk.keeps()?.let { arrayListOf(it.file, it.isInFile, it.bytes) } },
    restore = { (file, isInFile, bytes) -> Desk(isSheet, Keeper(context), Kept(file as String, isInFile as Boolean, bytes as ByteArray)) },
)

private fun memoryOf(context: Context): Long =
    ActivityManager.MemoryInfo().also { context.getSystemService(ActivityManager::class.java).getMemoryInfo(it) }.totalMem

/**
 * The page around a [Desk].
 *
 * @param onSave makes the new picture. The page says by itself when that has failed.
 * @param asksAtFirst the question before a drawing is thrown away is open already. For its picture.
 */
@Composable
internal fun BoardPage(desk: Desk, onClose: () -> Unit, onSave: () -> Unit, asksAtFirst: Boolean = false) {
    var asks by rememberSaveable { mutableStateOf(asksAtFirst) }
    val closes = {
        when {
            desk.isSaving -> Unit
            desk.writes != null -> desk.endsWriting()
            desk.isAnything -> asks = true
            else -> onClose()
        }
    }
    BackHandler(onBack = closes)
    BlackPage(
        start = { BlackButton(Sign.Close, say(R.string.page_close), closes, isAble = !desk.isSaving) },
        end = {
            if (desk.trouble?.isNotShown != true) {
                BlackButton(Sign.Undo, say(R.string.drawing_undo), desk::undo, isAble = desk.drawing.canUndo && !desk.isSaving)
                BlackButton(Sign.Redo, say(R.string.drawing_redo), desk::redo, isAble = desk.drawing.canRedo && !desk.isSaving)
                val saves = {
                    when {
                        desk.writes != null -> desk.endsWriting()
                        desk.isAnything -> onSave()
                        else -> onClose()
                    }
                }
                WhiteButton(say(R.string.done), saves, if (desk.isSaving) Press.UnderWay else Press.Yes)
            }
        },
        foot = { if (desk.trouble?.isNotShown != true) Tools(desk) },
        above = { Over(desk) },
    ) { room -> Board(desk, room) }
    if (asks) Sheet(
        { asks = false }, say(R.string.drawing_discard),
        foot = {
            MainButton(say(R.string.drawing_keep), { asks = false })
            MainButton(say(R.string.makeup_discard_yes), onClose, look = ButtonLook.DangerPlain)
        },
    )
}

@Composable
private fun Board(desk: Desk, room: BlackRoom) {
    val density = LocalDensity.current
    val still = LocalViewConfiguration.current.touchSlop
    SideEffect {
        desk.still = still
        desk.reach = with(density) { 10.dp.toPx() }
    }
    val name = text(say(if (desk.isSheet) R.string.drawing_sheet else R.string.drawing_photo))
    val last = desk.added
    val added = last?.let { text(say(it.sort.words)) }
    var fieldHigh by remember { mutableIntStateOf(0) }
    Box(
        Modifier.fillMaxSize().measures(desk, room) { desk.cuts(it) }.hears(desk, draws = true) { desk.isReady && !desk.isSaving }.semantics {
            role = Role.Image
            contentDescription = name
            // TalkBack says it by itself when it changes. Two arrows after each other are the same words, so every second time a space that
            // nobody hears stands behind them.
            liveRegion = LiveRegionMode.Polite
            if (added != null) stateDescription = if (last.count % 2 == 1) added else "$added\u00A0"
        },
    ) {
        if (!desk.isReady && desk.trouble == null) BlackWaiting()
        // While something is written the photo makes room for the keyboard.
        Box(Modifier.fillMaxSize().offset { IntOffset(0, -hiddenByKeyboard(desk, room, fieldHigh, 16.dp.roundToPx())) }) {
            PhotoLayer(desk, desk.photo.takeIf { desk.isReady })
            FinishedLayer(desk)
            LiveLayer(desk)
            desk.writes?.let { WritingField(desk, it) { high -> fieldHigh = high } }
        }
    }
}

/** So many pixels the field would be below the upper edge of the bar. A field that is higher than the room shows its end, where one writes. */
private fun hiddenByKeyboard(desk: Desk, room: BlackRoom, high: Int, gap: Int): Int {
    val writes = desk.writes ?: return 0
    val view = desk.view ?: return 0
    return maxOf(0, (view.y(writes.at.y.toFloat()) + high + gap).roundToInt() - room.foot)
}

/** The text on the photo while it's written. It has the letters, the size and the color that it will have. */
@Composable
private fun WritingField(desk: Desk, writes: Writes, onHigh: (Int) -> Unit) {
    val view = desk.view ?: return
    val density = LocalDensity.current
    val color = Color(desk.chosen.ink.color)
    val name = text(say(if (desk.isSheet) R.string.drawing_text else R.string.drawing_text_on_photo))
    val focus = remember(writes) { FocusRequester() }
    LaunchedEffect(writes) { focus.requestFocus() }
    val style = with(density) {
        TextStyle(color, (desk.chosen.width.letters * view.scale).toSp(), FontWeight(Face.PHONE.weightFor(LETTERS)), platformStyle = PlatformTextStyle(includeFontPadding = false), textDirection = TextDirection.Content)
    }
    BasicTextField(
        writes.field,
        Modifier.offset { desk.view.let { if (it == null) IntOffset.Zero else IntOffset(it.x(writes.at.x.toFloat()).roundToInt(), it.y(writes.at.y.toFloat()).roundToInt()) } }
            .widthIn(min = 48.dp, max = with(density) { maxOf((writes.room * view.scale).toDp(), 48.dp) })
            .onSizeChanged { onHigh(it.height) }
            .focusRequester(focus).semantics { contentDescription = name }
            .drawBehind {
                val beyond = 7.dp.toPx()
                drawRoundRect(Color.White.copy(alpha = 0.6f), Offset(-beyond, -beyond), Size(size.width + 2 * beyond, size.height + 2 * beyond), CornerRadius(8.dp.toPx()), Stroke(1.5.dp.toPx()))
            },
        textStyle = style,
        keyboardOptions = KeyboardOptions(KeyboardCapitalization.Sentences),
        cursorBrush = SolidColor(color),
    )
}

/** What stands over the bar: a small panel, or what went wrong. */
@Composable
private fun Over(desk: Desk) {
    val trouble = desk.trouble
    if (trouble != null) {
        val words = if (trouble.isNotShown) R.string.photo_not_shown else if (desk.isSheet) R.string.drawing_sheet_not_saved else R.string.drawing_not_saved
        return BlackNote(say(words))
    }
    val chosen = desk.chosen
    when (desk.panel) {
        null -> Unit
        Panel.Inks -> BlackBar {
            for (ink in Ink.entries) BlackChoice(say(ink.words), ink == chosen.ink, { desk.takes(chosen.copy(ink = ink)) }, dot = Color(ink.color), hasRing = true)
        }
        Panel.Widths -> BlackBar {
            Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(4.dp)) {
                if (chosen.tool == Tool.Box) Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                    BlackWords(say(R.string.drawing_outline), !chosen.isCover, { desk.covers(false) })
                    BlackWords(say(R.string.drawing_cover), chosen.isCover, { desk.covers(true) })
                }
                // A cover has no line.
                if (chosen.tool != Tool.Box || !chosen.isCover) Row {
                    for (width in Width.entries) BlackChoice(say(width.words), width == chosen.width, { desk.takes(chosen.copy(width = width)) }, size = width.dot)
                }
            }
        }
    }
}

@Composable
private fun Tools(desk: Desk) {
    val chosen = desk.chosen
    Box(Modifier.padding(bottom = 16.dp)) {
        BlackBar {
            for (tool in Tool.entries) BlackChoice(say(tool.words(chosen)), tool == chosen.tool, { desk.taps(tool) }, sign = tool.sign(chosen))
            BlackSplit()
            BlackChoice(say(R.string.drawing_color), desk.panel == Panel.Inks, desk::tapsInk, dot = Color(chosen.ink.color), hasRing = true, state = say(chosen.ink.words))
        }
    }
}

private fun Tool.sign(chosen: Chosen) = when (this) {
    Tool.Pen -> Sign.Pen
    Tool.Marker -> Sign.Marker
    Tool.Arrow -> Sign.Slant
    Tool.Box -> if (chosen.isCover) Sign.Cover else Sign.Frame
    Tool.Text -> Sign.Letters
}

private fun Tool.words(chosen: Chosen) = when (this) {
    Tool.Pen -> R.string.drawing_pen
    Tool.Marker -> R.string.drawing_marker
    Tool.Arrow -> R.string.drawing_arrow
    Tool.Box -> if (chosen.isCover) R.string.drawing_cover else R.string.drawing_box
    Tool.Text -> R.string.drawing_text
}

private val Ink.words get() = when (this) {
    Ink.Black -> R.string.drawing_black
    Ink.White -> R.string.drawing_white
    Ink.Red -> R.string.drawing_red
    Ink.Amber -> R.string.drawing_amber
    Ink.Green -> R.string.drawing_green
    Ink.Blue -> R.string.drawing_blue
}

private val Width.words get() = when (this) {
    Width.Thin -> R.string.drawing_thin
    Width.Medium -> R.string.drawing_medium
    Width.Thick -> R.string.drawing_thick
}

private val Width.dot get() = when (this) {
    Width.Thin -> 4.dp
    Width.Medium -> 9.dp
    Width.Thick -> 16.dp
}

private val Added.Sort.words get() = when (this) {
    Added.Sort.Line -> R.string.drawing_added_line
    Added.Sort.Marker -> R.string.drawing_added_marker
    Added.Sort.Arrow -> R.string.drawing_added_arrow
    Added.Sort.Box -> R.string.drawing_added_box
    Added.Sort.Cover -> R.string.drawing_added_cover
    Added.Sort.Text -> R.string.drawing_added_text
}

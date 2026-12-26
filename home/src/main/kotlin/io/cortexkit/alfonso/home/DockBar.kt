package io.cortexkit.alfonso.home

import android.content.res.Configuration.UI_MODE_NIGHT_MASK
import android.content.res.Configuration.UI_MODE_NIGHT_YES
import android.graphics.Bitmap
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.systemGestureExclusion
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.MotionDurationScale
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.graphics.drawscope.ContentDrawScope
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.input.pointer.PointerEvent
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.PointerId
import androidx.compose.ui.input.pointer.changedToDown
import androidx.compose.ui.node.DrawModifierNode
import androidx.compose.ui.node.LayoutAwareModifierNode
import androidx.compose.ui.node.ModifierNodeElement
import androidx.compose.ui.node.PointerInputModifierNode
import androidx.compose.ui.node.invalidateDraw
import androidx.compose.ui.platform.InspectorInfo
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import androidx.compose.runtime.withFrameNanos
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.HomeRow
import io.cortexkit.alfonso.bridge.Quiet
import io.cortexkit.alfonso.bridge.Standing
import io.cortexkit.alfonso.bridge.Unsent
import io.cortexkit.alfonso.design.Face
import io.cortexkit.alfonso.ui.Typefaces
import io.cortexkit.alfonso.ui.colors
import io.cortexkit.alfonso.ui.faces
import io.cortexkit.alfonso.ui.saidAs
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.named
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.HomeWords
import io.cortexkit.alfonso.words.then
import kotlin.math.roundToInt
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch

/**
 * The dock as the home page knows it: who is in the middle, and whether it stands. It stays the same one when the look of the app changes, and
 * only what it draws with is new then.
 */
@Stable
internal class DockState : DockHears {
    /** Whose page has to stand above the dock. Whoever reads it is told only when it's somebody else. */
    var middle by mutableStateOf<FonsoId?>(null)
        private set

    /** Neither a finger nor a throw moves it. */
    var isResting by mutableStateOf(true)
        private set

    /** What has to happen when one passes, set anew with each composition. */
    var onPass: (FonsoId) -> Unit = {}
    var onChoose: (FonsoId) -> Unit = {}
    var onRest: (FonsoId) -> Unit = {}
    var onTouch: (Boolean) -> Unit = {}
    var tick: () -> Unit = {}

    lateinit var dock: Dock
        private set
    private var look: DockLook? = null

    /** Who was in the middle and what the core hasn't confirmed yet. Its next word about them is an answer and no wish of its own. */
    private val told = ArrayDeque<FonsoId>()
    private var chosen: FonsoId? = null

    /** The node that draws it, while there is one. */
    var draws: DockNode? = null

    fun takes(look: DockLook) {
        if (this.look == look) return
        this.look = look
        dock = Dock(look, this)
        dock.resize(width)
    }

    private var width = 0

    fun resize(width: Int) {
        this.width = width
        dock.resize(width)
    }

    /** @param chosen who is chosen, by the core. It counts when it's news: a tapped alert leads to somebody else. */
    fun shows(ids: List<FonsoId>, all: Array<DockCreature>, chosen: FonsoId?) {
        dock.show(all, first = middle ?: chosen)
        if (chosen != null && chosen != this.chosen) {
            this.chosen = chosen
            val answer = told.indexOf(chosen)
            if (answer >= 0) repeat(answer + 1) { told.removeFirst() }
            else if (chosen != middle && middle != null && isResting) ids.indexOf(chosen).let { if (it >= 0) dock.goTo(it) }
        }
        stands()
    }

    /** Somebody else can be in the middle without a move, when the one who was there is gone. */
    private fun stands() {
        val now = dock.idAt(dock.middle) as FonsoId?
        if (now != middle) isInMiddle(now)
    }

    private fun isInMiddle(now: FonsoId?) {
        middle = now ?: return
        told.addLast(now)
        if (told.size > 200) told.removeFirst()
        onPass(now)
    }

    override fun inMiddle(at: Int, isByHand: Boolean) {
        val now = dock.idAt(at) as FonsoId? ?: return
        isInMiddle(now)
        if (isByHand) tick() else onChoose(now)
    }

    override fun rests(at: Int) {
        isResting = true
        stands()
        middle?.let(onRest)
    }

    override fun touched(isOn: Boolean) {
        if (isOn) isResting = false
        onTouch(isOn)
    }

    override fun looksDifferent() {
        draws?.invalidateDraw()
    }

    override fun moves() {
        isResting = false
        draws?.runs()
    }
}

/** The dock at its place. Without rows it's the empty shape, as in the first frame of the app. */
@Composable
internal fun DockBar(state: DockState, rows: List<HomeRow>, chosen: FonsoId?) {
    val context = LocalContext.current
    val density = LocalDensity.current
    val colors = colors
    val isDark = LocalConfiguration.current.uiMode and UI_MODE_NIGHT_MASK == UI_MODE_NIGHT_YES
    val letters = remember(context) { Typefaces.of(context.applicationContext, Face.LABEL, 700) }
    val look = remember(density, colors, isDark) {
        DockLook(
            density.density, colors.dock.toArgb(), colors.amber.toArgb(), colors.brick.toArgb(), colors.onBadge.toArgb(), hasShadow = !isDark, letters,
            letterSize = 10 * density.density * minOf(density.fontScale, 1.3f),
        )
    }
    state.takes(look)
    val source = faces
    val seen = remember(source) { HashMap<FonsoId, Bitmap>() }
    val pictures = remember(source, rows) { rows.map { row -> row.face.file?.let(source::picture) } }
    val creatures = Array(rows.size) { at ->
        val row = rows[at]
        // While a new mood is read, the creature keeps its old one.
        val picture = pictures[at]?.value?.asAndroidBitmap()?.also { seen[row.fonso] = it } ?: seen[row.fonso].takeIf { row.face.file != null }
        val color = row.face.color
        val circle = when {
            row.face.file != null -> 0
            color != null -> color.number or (0x40 shl 24)
            else -> colors.chosen.toArgb()
        }
        val number = row.badge.waiting.let { if (it == 0L) null else if (it > 99) "99+" else it.toString() }
        val dot = if (row.standing is Standing.Failed) DockDot.Failed else if (row.unsent == Unsent.Stopped) DockDot.Decide else null
        DockCreature(row.fonso, picture, circle, number, row.badge.stopping > 0, dot, row.quiet == Quiet.Asleep || row.quiet == Quiet.AsleepForRestart)
    }
    SideEffect { state.shows(rows.map { it.fonso }, creatures, chosen) }
    Spacer(
        Modifier.widthIn(max = Dock.WIDEST.dp).fillMaxWidth().height(Dock.HEIGHT.dp)
            // Android's way back begins at the edges, and there the dock's band ends. Whoever turns it must not leave the app by that.
            .systemGestureExclusion()
            .then(if (rows.isEmpty()) Modifier else Modifier.spoken(state, rows))
            // A layer of its own, so that a frame of the dock draws nothing of the page anew.
            .graphicsLayer().then(DockElement(state)),
    )
}

/** For TalkBack the dock is one thing with a value: up and down go to the next one, and it says who that is and how they stand. */
@Composable
private fun Modifier.spoken(state: DockState, rows: List<HomeRow>): Modifier {
    val at = rows.indexOfFirst { it.fonso == state.middle }.coerceAtLeast(0)
    val row = rows[at]
    val stands = timed { now -> HomeWords.standing(row, now).let { said -> said.copy(words = said.words.then(HomeWords.badge(row.badge))) } }
    return saidAs(say(row.named().name), stands).semantics {
        progressBarRangeInfo = ProgressBarRangeInfo(at.toFloat(), 0f..maxOf(1, rows.lastIndex).toFloat(), maxOf(0, rows.size - 2))
        setProgress {
            state.dock.goTo(it.roundToInt())
            true
        }
    }
}

private data class DockElement(private val state: DockState) : ModifierNodeElement<DockNode>() {
    override fun create() = DockNode(state)
    override fun update(node: DockNode) = node.takes(state)
    override fun InspectorInfo.inspectableProperties() {
        name = "dock"
    }
}

/**
 * Gives the dock its fingers, its frames and its canvas. It's a node and not `pointerInput` with `drawBehind`, because those start a coroutine for
 * each gesture and keep objects for each event.
 */
internal class DockNode(private var state: DockState) : Modifier.Node(), DrawModifierNode, PointerInputModifierNode, LayoutAwareModifierNode {
    private val dock get() = state.dock
    private var frames: Job? = null
    private var finger = NONE

    /** One function for all frames. */
    private val next: (Long) -> Boolean = { dock.frame(it) }

    /** With "Remove animations" the person wants to see no way, only where it leads. */
    private fun asksForAnimations() {
        dock.isStill = coroutineScope.coroutineContext[MotionDurationScale]?.scaleFactor == 0f
    }

    override fun onAttach() {
        state.draws = this
        asksForAnimations()
    }

    override fun onDetach() {
        if (state.draws === this) state.draws = null
        finger = NONE
        dock.stops()
    }

    fun takes(state: DockState) {
        this.state = state
        state.draws = this
        asksForAnimations()
        invalidateDraw()
    }

    fun runs() {
        if (frames?.isActive == true) return
        frames = coroutineScope.launch {
            var goesOn = true
            while (goesOn) goesOn = withFrameNanos(next)
        }
    }

    /** Before the first drawing, because a finger can be there earlier than that. */
    override fun onRemeasured(size: IntSize) = state.resize(size.width)

    override fun ContentDrawScope.draw() {
        dock.draw(drawContext.canvas.nativeCanvas)
    }

    override fun onPointerEvent(pointerEvent: PointerEvent, pass: PointerEventPass, bounds: IntSize) {
        if (pass != PointerEventPass.Main) return
        val changes = pointerEvent.changes
        for (at in changes.indices) {
            val change = changes[at]
            if (finger == NONE && change.changedToDown()) {
                finger = change.id.value
                asksForAnimations()
                dock.down(change.position.x, change.uptimeMillis)
            } else if (change.id == PointerId(finger)) {
                if (change.pressed) dock.move(change.position.x, change.uptimeMillis)
                else {
                    finger = NONE
                    dock.up(change.position.x, change.uptimeMillis)
                }
            }
            // Also before it's a drag: otherwise the pages beside this one would begin to move with the finger.
            change.consume()
        }
    }

    override fun onCancelPointerInput() {
        finger = NONE
        dock.cancel()
    }

    private companion object {
        const val NONE = Long.MIN_VALUE
    }
}

package io.cortexkit.alfonso.flows

import android.content.Context
import android.graphics.Path
import android.graphics.text.LineBreaker
import android.text.StaticLayout
import android.text.TextPaint
import android.text.TextUtils
import io.cortexkit.alfonso.bridge.run.Card
import io.cortexkit.alfonso.bridge.run.Detail
import io.cortexkit.alfonso.bridge.run.Picture
import io.cortexkit.alfonso.bridge.run.State
import io.cortexkit.alfonso.design.TextLook
import io.cortexkit.alfonso.ui.Typefaces
import io.cortexkit.alfonso.words.RunWords
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.words.Texts
import io.cortexkit.alfonso.words.Timed
import io.cortexkit.alfonso.words.textsOf
import java.util.concurrent.atomic.AtomicInteger
import kotlin.math.roundToInt

/** How much was done, for the tests: work is counted there and never timed. In the app [now] is null, and nothing is counted. */
internal class Counts {
    /** Texts that were measured and cut. */
    val texts = AtomicInteger()

    /** How often a part of the picture was drawn anew, and how many cards that were. A picture that only moves is neither. */
    var pictures = 0
    var cards = 0

    fun reset() {
        texts.set(0)
        pictures = 0
        cards = 0
    }

    companion object {
        @Volatile
        var now: Counts? = null
    }
}

/**
 * The letters of the cards for one setting of the phone, in pixels of the picture at the size at which it's read. Any thread may measure with
 * them: only their colors ever change, and only on the main thread.
 *
 * They grow with the person's text as far as the cards do, which is up to 1.6 times. From there on the person enlarges the picture.
 */
internal class RunLetters(context: Context) {
    private val resources = context.resources
    val density = resources.displayMetrics.density
    val texts: Texts = textsOf(resources)

    /** The person's text in percent, as the core wants to have it. */
    val percent = (resources.configuration.fontScale * 100).roundToInt().toLong()
    val scale = minOf(resources.configuration.fontScale, MOST)
    private val app = context.applicationContext

    class Type(val paint: TextPaint, val line: Float) {
        private val own = paint.fontMetrics

        /** From the top of a line to the line on which its letters stand. */
        val baseline = (line - (own.descent - own.ascent)) / 2 - own.ascent
    }

    val name = type(TextLook.option)
    val model = type(TextLook.toolDetail)
    val status = type(TextLook.toolDetail, 500)

    private fun type(look: TextLook, weight: Int = look.weight): Type {
        // A TextPaint has a density of its own, which is 1.
        val size = look.sizeSp(resources) * density * scale
        val paint = TextPaint(TextPaint.ANTI_ALIAS_FLAG or TextPaint.SUBPIXEL_TEXT_FLAG).apply {
            typeface = Typefaces.of(app, look.face, weight)
            textSize = size
        }
        return Type(paint, (look.lineSp(resources) ?: look.sizeSp(resources)) * density * scale)
    }

    private companion object {
        const val MOST = 1.6f
    }
}

/** The texts of one step, cut to the width of its card. */
internal class LaidCard(
    val card: Card, val name: StaticLayout?, val oneLine: String, val model: String?, val status: String,
    /** The whole words of [status], to see whether they are other ones now. */
    val said: String,
)

/**
 * A run with everything measured, made away from the main thread. It never changes. What hasn't changed since the picture before is taken over from
 * that, so a new answer measures only what is new in it.
 *
 * @property moving the steps whose time goes on by itself, by their places. Only these are measured again when a minute has passed.
 */
internal class LaidRun private constructor(val picture: Picture, val letters: RunLetters, val cards: List<LaidCard>, val moving: List<Int>, val grounds: List<String>, val lines: List<Path>) {
    private val byId = cards.associateBy { it.card.id }

    /** The same with these words for the steps that go on. */
    fun at(times: List<Timed>): LaidRun {
        val new = cards.toMutableList()
        for ((at, time) in moving.zip(times)) new[at] = laid(cards[at].card, time.words, letters, cards[at])
        return if (new.indices.all { new[it] === cards[it] }) this else LaidRun(picture, letters, new, moving, grounds, lines)
    }

    companion object {
        /** @param now the time of day, so that a step that goes on has its true time from the first frame on. */
        fun of(picture: Picture, letters: RunLetters, before: LaidRun?, now: Long): LaidRun {
            val known = before?.takeIf { it.letters === letters }
            val times = picture.cards.map { RunWords.status(it, now) }
            val cards = picture.cards.mapIndexed { at, card -> laid(card, times[at].words, letters, known?.byId?.get(card.id)) }
            val moving = times.indices.filter { times[it].changesAt != null }
            val names = known?.picture?.grounds?.withIndex()?.associate { (at, ground) -> ground to known.grounds[at] }.orEmpty()
            val grounds = picture.grounds.map { names[it] ?: letters.name(it.name.text, letters.status, it.place.width - 2 * INSIDE) }
            return LaidRun(picture, letters, cards, moving, grounds, picture.lines.map { line -> letters.path { at -> line.points[at].let { it.x to it.y } } })
        }

        private fun laid(card: Card, status: Sentence, letters: RunLetters, before: LaidCard?): LaidCard {
            val width = card.place.width - 2 * INSIDE
            val name = letters.texts.write(RunWords.name(card))
            val model = RunWords.model(card)?.let(letters.texts::write)
            val detail = (card.detail as? Detail.Words)?.let { RunWords.detail(card) }?.let(letters.texts::write)
            val stands = letters.texts.write(status).let { if (detail == null) it else "$it · $detail" }
            val isSame = before != null && before.card.place.width == card.place.width && before.card.place.height == card.place.height
            if (isSame && before.card.name == card.name && before.card.model == card.model && before.card.effort == card.effort && before.said == stands) {
                return if (before.card == card) before else LaidCard(card, before.name, before.oneLine, before.model, before.status, stands)
            }
            val rest = card.place.height * letters.density - (2 * ABOVE + BETWEEN) * letters.density - letters.model.line - letters.status.line
            val isTwo = rest >= 2 * letters.name.line
            val one = if (isSame && before.card.name == card.name && before.card.kind == card.kind) before.oneLine else letters.name(name, letters.name, width)
            val two = if (!isTwo || one == name) null else letters.twoLines(name, width)
            return LaidCard(
                card, two, one, if (isSame && before.card.model == card.model && before.card.effort == card.effort) before.model else model?.let { letters.name(it, letters.model, width) },
                if (isSame && before.said == stands) before.status else letters.name(stands, letters.status, width - SIGN - 6f), stands,
            )
        }

        /** Between the edge of a card and its words, in dp. */
        const val INSIDE = 11f
        const val ABOVE = 9f
        const val BETWEEN = 5f
        const val SIGN = 14f
    }
}

/** On one line, with "…" where it's too long. TalkBack has the whole of it. */
private fun RunLetters.name(text: String, type: RunLetters.Type, width: Float): String {
    Counts.now?.texts?.incrementAndGet()
    return TextUtils.ellipsize(text.replace('\n', ' '), type.paint, width * density, TextUtils.TruncateAt.END).toString()
}

private fun RunLetters.twoLines(text: String, width: Float): StaticLayout {
    Counts.now?.texts?.incrementAndGet()
    val own = name.paint.fontMetrics
    return StaticLayout.Builder.obtain(text, 0, text.length, name.paint, (width * density).toInt()).setMaxLines(2).setEllipsize(TextUtils.TruncateAt.END).setIncludePad(false)
        .setLineSpacing(name.line - (own.descent - own.ascent), 1f).setBreakStrategy(LineBreaker.BREAK_STRATEGY_SIMPLE).build()
}

/** A line as Android draws it, from the four points of its curve. */
internal inline fun RunLetters.path(point: (Int) -> Pair<Float, Float>): Path {
    val (from, leaves, arrives, to) = List(4, point)
    return Path().apply {
        moveTo(from.first * density, from.second * density)
        if (from.first == to.first) lineTo(to.first * density, to.second * density)
        else cubicTo(leaves.first * density, leaves.second * density, arrives.first * density, arrives.second * density, to.first * density, to.second * density)
    }
}

/** Whether a step is pale, because it never came to anything. */
internal val State.isPale get() = this == State.Cancelled || this == State.Skipped

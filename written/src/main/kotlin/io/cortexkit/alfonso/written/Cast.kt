package io.cortexkit.alfonso.written

import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Rect
import android.graphics.RectF
import android.graphics.Typeface
import android.text.Layout
import android.text.SpannableString
import android.text.Spanned
import android.text.StaticLayout
import android.text.TextPaint
import android.text.TextUtils
import android.text.style.MetricAffectingSpan
import android.text.style.ReplacementSpan
import androidx.core.graphics.withTranslation
import io.cortexkit.alfonso.bridge.words.Named
import io.cortexkit.alfonso.bridge.words.Style
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.bridge.words.Tone
import io.cortexkit.alfonso.design.Face
import kotlin.math.roundToInt

/** Stands in a text for something that has no words there: a badge, or something that the phone doesn't show. */
internal const val OBJECT = '\uFFFC'

/** What changes the width of some letters. */
internal sealed interface Wide {
    data class Written(val isBold: Boolean, val isItalic: Boolean, val isCode: Boolean) : Wide

    /** The words of a badge, which stand at the place of one letter. */
    data class ABadge(val words: String, val tone: Tone) : Wide

    /** A name with its sign. It never breaks. @property id of a Fonso, whose picture stands in place of the "@". */
    data class AName(val words: String, val id: String?) : Wide

    /** So many letters of a piece of code stand in its line before the next place at which a column begins. */
    data class ATab(val letters: Int) : Wide
    data object Unseen : Wide
}

internal data class Widened(val from: Int, val until: Int, val by: Wide)

/** A text with everything that decides how wide it is. Two that are equal are measured alike, so the second one takes the lines of the first. */
internal data class Cast(val text: String, val widened: List<Widened>) {
    fun part(from: Int, until: Int): Cast {
        if (from == 0 && until == text.length) return this
        val its = widened.filter { it.from < until && it.until > from }.map { Widened(maxOf(it.from, from) - from, minOf(it.until, until) - from, it.by) }
        return Cast(text.substring(from, until), its)
    }

    companion object {
        /** @param isAlive false for words in which no name leads anywhere: they are only words then. */
        fun of(text: StyledText, isAlive: Boolean): Cast {
            val words = text.text
            if (text.styles.isEmpty() && OBJECT !in words) return Cast(words, emptyList())
            val out = ArrayList<Widened>()
            val seen = HashSet<Int>()
            val edges = ArrayList<Pair<Int, Style>>()
            for (one in text.styles) {
                val from = one.letters.from.toInt().coerceIn(0, words.length)
                val until = one.letters.until.toInt().coerceIn(from, words.length)
                if (from == until) continue
                when (val style = one.style) {
                    Style.Strong, Style.Emphasis, Style.Code -> {
                        edges += from to style
                        edges += -until to style
                    }
                    is Style.Badge -> if (seen.add(from)) out += Widened(from, from + 1, Wide.ABadge(style.words, style.tone))
                    is Style.Mention -> if (isAlive) out += Widened(from, until, Wide.AName(words.substring(from, until), (style.named as? Named.Fonso)?.id))
                    Style.ToolOutput, Style.Source -> if (seen.add(from)) out += Widened(from, from + 1, Wide.Unseen)
                    Style.Strikethrough, is Style.Link, is Style.Toned, is Style.Ink -> {}
                }
            }
            var at = words.indexOf(OBJECT)
            while (at >= 0) {
                if (seen.add(at)) out += Widened(at, at + 1, Wide.Unseen)
                at = words.indexOf(OBJECT, at + 1)
            }
            styled(edges, out)
            return Cast(words, out)
        }

        /** Styles can lie over each other, so each stretch between two edges gets one that has them all. */
        private fun styled(edges: MutableList<Pair<Int, Style>>, out: ArrayList<Widened>) {
            if (edges.isEmpty()) return
            edges.sortBy { if (it.first < 0) -it.first else it.first }
            var bold = 0
            var italic = 0
            var code = 0
            var from = 0
            for ((edge, style) in edges) {
                val at = if (edge < 0) -edge else edge
                if (at > from && bold + italic + code > 0) out += Widened(from, at, Wide.Written(bold > 0, italic > 0, code > 0))
                from = at
                // An end is the negative of its place. One at 0 doesn't exist, because a style has at least one letter.
                val by = if (edge < 0) -1 else 1
                when (style) {
                    Style.Strong -> bold += by
                    Style.Emphasis -> italic += by
                    else -> code += by
                }
            }
        }
    }
}

/** Puts [Wide]s over a text as Android's own objects, ready to be measured. None of them changes afterwards. */
internal class Atoms(private val letters: Letters) {
    /** @param room how wide a line is. A badge or a name never gets wider. */
    fun over(cast: Cast, type: Type, room: Int): CharSequence {
        if (cast.widened.isEmpty()) return cast.text
        val text = SpannableString(cast.text)
        for (one in cast.widened) {
            val span: Any = when (val by = one.by) {
                is Wide.Written -> Setting(typefaceOf(type, by), if (by.isCode && type.base.face != Face.CODE) Letters.CODE_IN_LINE else 1f)
                is Wide.ABadge -> Pill(by, letters, room)
                is Wide.AName -> NamePill(by, type, letters, typefaceOf(type, NAME), room)
                is Wide.ATab -> Gap((type.paint.measureText("0") * by.letters).roundToInt())
                Wide.Unseen -> Gap(0)
            }
            text.setSpan(span, one.from, one.until, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
        }
        return text
    }

    private fun typefaceOf(type: Type, how: Wide.Written): Typeface {
        val base = type.base
        val face = if (how.isCode) Face.CODE else base.face
        val weight = when {
            how === NAME -> maxOf(base.weight, NAME_WEIGHT)
            how.isBold -> if (face == Face.VOICE) Letters.BOLDEST_VOICE else Letters.BOLD
            how.isCode -> CODE_WEIGHT
            else -> base.weight
        }
        return letters.typeface(face, weight, how.isItalic)
    }

    companion object {
        /** The page for which something is drawn right now. Only the main thread draws. */
        var around: Around = Around.Nothing

        private val NAME = Wide.Written(isBold = true, isItalic = false, isCode = false)
        private const val NAME_WEIGHT = 600
        private const val CODE_WEIGHT = 400
    }
}

private class Setting(private val typeface: Typeface, private val size: Float) : MetricAffectingSpan() {
    override fun updateMeasureState(paint: TextPaint) {
        paint.typeface = typeface
        if (size != 1f) paint.textSize *= size
    }

    override fun updateDrawState(paint: TextPaint) = updateMeasureState(paint)
}

/** Keeps some room free and draws nothing in it. */
private class Gap(private val width: Int) : ReplacementSpan() {
    override fun getSize(paint: Paint, text: CharSequence?, start: Int, end: Int, metrics: Paint.FontMetricsInt?) = width
    override fun draw(canvas: Canvas, text: CharSequence?, start: Int, end: Int, x: Float, top: Int, y: Int, bottom: Int, paint: Paint) = Unit
}

/** The words of a badge on their ground. When they are wider than a line, they break inside of it, and the line gets as high as they need. */
private class Pill(badge: Wide.ABadge, letters: Letters, room: Int) : ReplacementSpan() {
    private val type = letters.badges.getValue(badge.tone)
    private val side = letters.dp(8f)
    private val end = letters.dp(2f)
    private val radius = letters.dp(10f) * letters.scale
    private val ground = type.paint.color and 0xffffff or (GROUND shl 24)
    private val words: StaticLayout
    private val width: Int

    init {
        val inside = maxOf(1, minOf(room - 2 * side, type.paint.measureText(badge.words).up()))
        words = StaticLayout.Builder.obtain(badge.words, 0, badge.words.length, type.paint, inside).setIncludePad(false).setLineSpacing(type.extra.toFloat(), 1f).build()
        width = inside + 2 * side
    }

    private val height = words.height + type.extra + 2 * end

    /** From its upper edge to the line on which its first letters stand. */
    private val baseline = end + type.lead + words.getLineBaseline(0)

    override fun getSize(paint: Paint, text: CharSequence?, start: Int, end: Int, metrics: Paint.FontMetricsInt?): Int {
        if (metrics != null && words.lineCount > 1) {
            metrics.descent = maxOf(metrics.descent, height - baseline)
            metrics.bottom = maxOf(metrics.bottom, metrics.descent)
        }
        return width
    }

    override fun draw(canvas: Canvas, text: CharSequence?, start: Int, end: Int, x: Float, top: Int, y: Int, bottom: Int, paint: Paint) {
        val upper = (y - baseline).toFloat()
        Pens.fill.color = ground
        val round = minOf(radius, height / 2f)
        canvas.drawRoundRect(x, upper, x + width, upper + height, round, round, Pens.fill)
        canvas.withTranslation(x + side, upper + this.end + type.lead) { words.draw(this) }
    }

    private companion object {
        /** How strong the ground is: 14 percent of the color of its words. */
        const val GROUND = 36
    }
}

/**
 * A name on its ground, with the Fonso's picture in place of the "@". Its room is the same before the picture has come and before anybody knows the color,
 * so both can come later.
 */
private class NamePill(name: Wide.AName, private val type: Type, private val letters: Letters, typeface: Typeface, room: Int) : ReplacementSpan() {
    private val id = name.id
    private val paint = TextPaint(type.paint).apply { this.typeface = typeface }
    private val size = if (id == null) 0 else (letters.dp(17f) * minOf(letters.scale, 1.6f)).roundToInt()
    private val left = letters.dp(if (id == null) 6f else 3f)
    private val gap = if (id == null) 0 else letters.dp(4f)
    private val right = letters.dp(if (id == null) 6f else 8f)
    private val words: String
    private val width: Int
    private val radius = letters.dp(11f) * letters.scale

    init {
        val said = if (id == null) name.words else name.words.removePrefix("@")
        val inside = maxOf(1, room - left - size - gap - right).toFloat()
        words = TextUtils.ellipsize(said, paint, inside, TextUtils.TruncateAt.END).toString()
        width = left + size + gap + paint.measureText(words).up() + right
    }

    override fun getSize(paint: Paint, text: CharSequence?, start: Int, end: Int, metrics: Paint.FontMetricsInt?) = width

    override fun draw(canvas: Canvas, text: CharSequence?, start: Int, end: Int, x: Float, top: Int, y: Int, bottom: Int, paint: Paint) {
        val color = id?.let(Atoms.around::color)
        val upper = (y - type.baseline + letters.dp(1f)).toFloat()
        val lower = (y - type.baseline + type.line - letters.dp(1f)).toFloat()
        val round = minOf(radius, (lower - upper) / 2)
        Pens.fill.color = if (color == null) letters.chosen else color and 0xffffff or (GROUND shl 24)
        canvas.drawRoundRect(x, upper, x + width, lower, round, round, Pens.fill)
        if (id != null) {
            val middle = (upper + lower) / 2
            val area = RectF(x + left, middle - size / 2f, x + left + size, middle + size / 2f)
            val face = Atoms.around.face(id)
            if (face == null) {
                Pens.fill.color = (color ?: letters.faint) and 0xffffff or (QUIET shl 24)
                canvas.drawOval(area, Pens.fill)
            } else {
                val scale = minOf(area.width() / face.width, area.height() / face.height)
                val wide = face.width * scale / 2
                val high = face.height * scale / 2
                canvas.drawBitmap(face, Rect(0, 0, face.width, face.height), RectF(area.centerX() - wide, middle - high, area.centerX() + wide, middle + high), Pens.picture)
            }
        }
        this.paint.color = when {
            // Only a Fonso has an id. Without one, the name is that of the person who holds the phone or "@all": amber tells them that they are meant.
            id == null -> letters.amber
            color == null -> type.paint.color
            else -> letters.forWords(color)
        }
        canvas.drawText(words, x + left + size + gap, y.toFloat(), this.paint)
    }

    private companion object {
        /** How strong the ground is: 13 percent of the Fonso's color. */
        const val GROUND = 34

        /** The circle in place of a picture that hasn't come yet: a quarter of the color. */
        const val QUIET = 64
    }
}

/** What the main thread draws with. Nobody else may touch them. */
internal object Pens {
    val fill = Paint(Paint.ANTI_ALIAS_FLAG)
    val line = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.STROKE }
    val sign = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = 1.8f
        strokeCap = Paint.Cap.ROUND
        strokeJoin = Paint.Join.ROUND
    }
    val picture = Paint(Paint.ANTI_ALIAS_FLAG or Paint.FILTER_BITMAP_FLAG)
    val mark = Paint()
}

package io.cortexkit.alfonso.written

import android.annotation.SuppressLint
import android.content.Context
import android.content.res.Configuration
import android.content.res.Resources
import android.graphics.Paint
import android.graphics.Path
import android.graphics.Typeface
import android.os.Build
import android.text.TextPaint
import android.util.TypedValue
import io.cortexkit.alfonso.bridge.words.Ink
import io.cortexkit.alfonso.bridge.words.Tone
import io.cortexkit.alfonso.design.Face
import io.cortexkit.alfonso.design.R
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.forWords
import io.cortexkit.alfonso.words.Texts
import io.cortexkit.alfonso.words.textsOf
import java.util.concurrent.ConcurrentHashMap
import kotlin.math.ceil
import kotlin.math.roundToInt
import io.cortexkit.alfonso.words.R as Said

/** How large and in which ink words stand. */
enum class WordsLook {
    /** What a Fonso says to the person. */
    Body,

    /** What it thinks, or writes to nobody. */
    Soft,

    /** In a card among others: a post, a preview. */
    Small,

    /** What a Fonso asks: the title of its question. */
    Voice,

    /** An answer that the person has stopped. The model doesn't have these words, so they are grey, and nothing in them leads anywhere. */
    Stopped,
}

/**
 * One kind of letters in the pixels of this phone. [paint] never changes after it was made: threads measure with it while the main thread draws.
 *
 * @property line how high a line is. One with taller letters in it, such as Arabic or Thai ones, gets as much more as those need.
 */
internal class Type(val paint: TextPaint, val line: Int, val base: Base) {
    /** The typeface and weight from which bold, italic and code among the words are made. */
    class Base(val face: Face, val weight: Int)

    private val own = paint.fontMetricsInt

    /** What a line needs beyond the typeface's own height. Android adds it below each line but the last one. */
    val extra = line - (own.descent - own.ascent)

    /** Half of it belongs above the letters, so that they stand in the middle of their line. */
    val lead = Math.floorDiv(extra, 2)

    /** From the top of a line to the line on which the letters stand. */
    val baseline = lead - own.ascent
    val ascent = -own.ascent
    val descent = own.descent
}

/** A short text of the app itself that stands beside the words, always on one line. */
internal class Label(val text: String, val type: Type) {
    val width = ceil(type.paint.measureText(text)).toInt()
}

/** All kinds of letters that one text needs. */
internal class Types(
    val text: Type,
    /** For headings of the first two levels, and for the others. */
    val large: Type,
    val middle: Type,
    val cell: Type,
    val head: Type,
    val code: Type,
    /** What stands small and quiet beside the words: "This version can't draw a chart." */
    val aside: Type,
    /** Whether links and names lead somewhere. */
    val isAlive: Boolean,
)

/**
 * Every typeface, size, color and distance for one setting of the phone: how sharp its display is, how large and how bold the person reads,
 * light or dark. It never changes. When the setting does, there's a new one, and everything is measured again.
 *
 * Any thread may use it.
 */
class Letters private constructor(private val app: Context, private val resources: Resources, private val setting: Setting) {
    private data class Setting(val density: Int, val fontScale: Float, val bolder: Int, val isDark: Boolean, val language: String)

    /** Which letters a text gets: those of its look, softer in a quote, and a little smaller on a card inside of a text. */
    internal data class Kind(val look: WordsLook, val isSoft: Boolean = false, val isOnCard: Boolean = false)

    val isDark: Boolean get() = setting.isDark
    internal val density = resources.displayMetrics.density
    internal val texts: Texts = textsOf(resources)

    /** How much larger than usual the person reads. What grows with the letters beside it is measured in this. */
    internal val scale = sp(16f) / (16f * density)

    internal fun string(id: Int): String = resources.getString(id)

    // Colors

    internal val paper = color(R.color.paper)
    internal val ink = color(R.color.ink)
    internal val soft = color(R.color.soft)
    internal val faint = color(R.color.faint)
    internal val card = color(R.color.card)
    internal val reply = color(R.color.reply)
    internal val chosen = color(R.color.chosen)

    /** Behind code, whether it stands on lines of its own or among words. */
    internal val codeGround = color(R.color.bubble)
    internal val hairline = color(R.color.hairline)
    internal val amber = color(R.color.amber)
    private val brick = color(R.color.brick)
    private val moss = color(R.color.moss)
    private val link = color(R.color.link)

    private val inks = IntArray(Ink.entries.size) { color(INKS.getValue(Ink.entries[it])) }

    internal fun ink(ink: Ink): Int = inks[ink.ordinal]

    internal fun tone(tone: Tone): Int = when (tone) {
        Tone.Neutral, Tone.Muted -> soft
        Tone.Info -> link
        Tone.Success -> moss
        Tone.Warning -> amber
        Tone.Danger -> brick
    }

    private val readable = ConcurrentHashMap<Int, Int>()

    /** A Fonso's color for its name, as dark or as light as it has to be here to be read. */
    internal fun forWords(color: Int): Int = readable.getOrPut(color) { forWords(color, paper, card, ink) }

    // Distances

    internal fun dp(value: Float): Int = (value * density).roundToInt()

    /** The thinnest line. On any display it can be seen. */
    internal val hair = maxOf(1, dp(0.75f))

    // Letters

    private val types = ConcurrentHashMap<Kind, Types>()
    private val typefaces = ConcurrentHashMap<Int, Typeface>()

    internal fun types(kind: Kind): Types = types.getOrPut(kind) { make(kind) }

    private fun make(kind: Kind): Types {
        val look = kind.look
        val isQuiet = kind.isSoft || look == WordsLook.Soft || look == WordsLook.Stopped
        val color = if (isQuiet) soft else ink
        // On a card inside of a text everything is a step smaller, but nothing small gets smaller still.
        val isCard = kind.isOnCard && (look == WordsLook.Body || look == WordsLook.Stopped || look == WordsLook.Voice)
        val isSmall = look == WordsLook.Soft || look == WordsLook.Small
        fun phone(size: Float, line: Float, weight: Int = 400, color: Int = if (isQuiet) soft else ink) = type(Face.PHONE, size, line, weight, color)
        return Types(
            text = when {
                isCard -> phone(15f, 21f)
                isSmall -> phone(14f, 20f)
                look == WordsLook.Voice -> type(Face.VOICE, 22f, 29f, 500, color)
                else -> phone(16f, 23f)
            },
            large = if (isCard || isSmall) phone(16f, 21f, 600) else if (look == WordsLook.Voice) type(Face.VOICE, 24f, 31f, 600, color) else phone(18f, 24f, 600),
            middle = if (isCard || isSmall) phone(15f, 21f, 600) else if (look == WordsLook.Voice) type(Face.VOICE, 23f, 30f, 600, color) else phone(17f, 23f, 600),
            cell = if (isCard || isSmall) phone(14f, 19f) else phone(15f, 20f),
            head = if (isCard || isSmall) phone(14f, 19f, 600) else phone(15f, 20f, 600),
            code = if (isCard || isSmall) type(Face.CODE, 12.5f, 19f, 400, color) else type(Face.CODE, 13.5f, 20f, 400, color),
            aside = phone(13f, 18f, color = soft),
            isAlive = look != WordsLook.Stopped,
        )
    }

    private fun type(face: Face, size: Float, line: Float, weight: Int, color: Int): Type {
        val pixels = sp(size)
        val paint = TextPaint(Paint.ANTI_ALIAS_FLAG)
        paint.density = density
        paint.textSize = pixels
        paint.color = color
        paint.typeface = typeface(face, weight, isItalic = false)
        // Newer versions of Android enlarge large letters less than small ones. The line follows its own letters, or lines would drift apart or collide.
        return Type(paint, (pixels * line / size).roundToInt(), Type.Base(face, weight))
    }

    /** @param weight before the person's own setting for bolder text, which Android leaves to whoever draws by themselves. */
    internal fun typeface(face: Face, weight: Int, isItalic: Boolean): Typeface =
        typefaces.getOrPut(face.ordinal * 10_000 + weight * 2 + if (isItalic) 1 else 0) {
            val bolder = face.weightFor((weight + setting.bolder).coerceIn(100, 900))
            // The app's own typefaces have only the weights that their files name, and Android takes the nearest one.
            val upright = face.typeface(app, bolder)
            if (isItalic) Typeface.create(upright, bolder, true) else upright
        }

    private fun sp(value: Float): Float = TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_SP, value, resources.displayMetrics)

    private fun color(id: Int) = resources.getColor(id, null)

    // What stands beside the words

    internal val tick = Sign.Tick.onCanvas
    internal val sheets = Sign.Copy.onCanvas
    internal val chain = Sign.Link.onCanvas

    /** The sign of a card, by what the card means. */
    internal fun sign(tone: Tone): Path = when (tone) {
        Tone.Warning -> Sign.Warning.onCanvas
        Tone.Danger -> Sign.Bad.onCanvas
        Tone.Success -> Sign.Good.onCanvas
        Tone.Neutral, Tone.Info, Tone.Muted -> note
    }

    /** An "i" in a circle, as fine as the app's other signs. */
    private val note = Path().apply {
        addCircle(12f, 12f, 8.5f, Path.Direction.CW)
        moveTo(12f, 11.5f)
        lineTo(12f, 16f)
        moveTo(12f, 8f)
        lineTo(12f, 8.3f)
    }
    internal val title = phoneType(16f, 21f, 600, ink)
    internal val about = phoneType(14f, 19f, 400, soft)
    internal val small = phoneType(12.5f, 16f, 500, soft)
    internal val language = phoneType(12.5f, 18f, 500, soft)
    internal val more = phoneType(14f, 20f, 600, link)
    internal val copy = Label(resources.getString(Said.string.copy), language)
    internal val copied = Label(resources.getString(Said.string.copied), language)

    /** Words on a badge, in the color of what they mean. */
    internal val badges: Map<Tone, Type> = Tone.entries.associateWith { phoneType(12.5f, 16f, 500, tone(it)) }

    private fun phoneType(size: Float, line: Float, weight: Int, color: Int) = type(Face.PHONE, size, line, weight, color)

    companion object {
        /** Bold words stand out from those around them by their weight, also in a heading. */
        internal const val BOLD = 700

        /** The serif letters have no bolder weight. */
        internal const val BOLDEST_VOICE = 600

        /** Code among words is written this much smaller than they are, because its letters look larger. */
        internal const val CODE_IN_LINE = 0.875f

        private val INKS = mapOf(
            Ink.Keyword to R.color.code_keyword, Ink.String to R.color.code_string, Ink.Number to R.color.code_number, Ink.Comment to R.color.code_comment,
            Ink.Type to R.color.code_type, Ink.Function to R.color.code_function, Ink.Property to R.color.code_property,
            Ink.Punctuation to R.color.code_punctuation, Ink.Inserted to R.color.code_inserted, Ink.Deleted to R.color.code_deleted,
            Ink.Parameter to R.color.code_parameter, Ink.Heading to R.color.code_heading, Ink.Link to R.color.code_link,
            Ink.Operator to R.color.code_operator, Ink.Regex to R.color.code_regex, Ink.Attribute to R.color.code_attribute,
        )

        /** It holds the context of the whole app and no activity, so nothing is kept for longer than it would be anyway. */
        @SuppressLint("StaticFieldLeak")
        @Volatile
        private var last: Letters? = null

        /** The letters for how the phone is set now. As long as nothing is changed there, it's always the same object. */
        fun of(context: Context): Letters {
            val configuration = context.resources.configuration
            val setting = Setting(
                context.resources.displayMetrics.densityDpi, configuration.fontScale,
                if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) 0
                else configuration.fontWeightAdjustment.let { if (it == Configuration.FONT_WEIGHT_ADJUSTMENT_UNDEFINED) 0 else it },
                configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES, configuration.locales.toLanguageTags(),
            )
            last?.let { if (it.setting == setting) return it }
            // Not the activity's own resources: these letters live longer than it does.
            val app = context.applicationContext
            val resources = app.createConfigurationContext(Configuration(configuration)).resources
            return Letters(app, resources, setting).also { last = it }
        }
    }
}

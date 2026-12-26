package io.cortexkit.alfonso.diagram

import android.graphics.Paint
import android.graphics.Typeface
import android.icu.text.BreakIterator
import android.icu.util.ULocale

/**
 * The paint that measures and draws these letters, in the phone's own typefaces.
 *
 * Ordinary letters are fitted to the pixels of a screen, so ten of them in half the size aren't half as wide. These aren't
 * fitted. A diagram is measured once in the size of its layout and drawn in any other, and its words fit into their boxes
 * each time.
 */
internal fun paintOf(face: Face) = Paint(Paint.ANTI_ALIAS_FLAG or Paint.SUBPIXEL_TEXT_FLAG or Paint.LINEAR_TEXT_FLAG).apply {
    hinting = Paint.HINTING_OFF
    textSize = face.size
    typeface = Typeface.create(if (face.isCode) Typeface.MONOSPACE else Typeface.DEFAULT, face.weight, face.isSlanted)
}

/**
 * Measures words for one diagram, with what draws them later. Where a line may break is for Android to say, because that has
 * other rules in Japanese and Thai than in English. Only one thread may use it.
 */
internal class PhoneWords : Words {
    private val paints = HashMap<Face, Paint>()

    // The same for everybody: the language of the phone doesn't change where the lines of a Fonso's diagram break.
    private val places = BreakIterator.getLineInstance(ULocale.ROOT)

    override fun measure(text: String, size: Float, weight: Int, isSlanted: Boolean, isCode: Boolean): FloatArray {
        val paint = Face(size, weight, isSlanted, isCode).let { paints.getOrPut(it) { paintOf(it) } }
        // One call for the whole text. Asked part by part, a long label would be measured again for each of its words.
        val widths = FloatArray(text.length)
        paint.getTextWidths(text, widths)
        places.setText(text)
        return answer(text, widths, -paint.ascent(), paint.descent()) { places.next().takeIf { it != BreakIterator.DONE } }
    }
}

/**
 * Puts an answer for Rust together.
 *
 * @param widths of each unit of the text. Where several make one letter, the first has its width.
 * @param next the next place where the text may break, or `null` behind the end of the text.
 */
internal inline fun answer(text: String, widths: FloatArray, ascent: Float, descent: Float, next: () -> Int?): FloatArray {
    var answer = FloatArray(32)
    answer[0] = ascent
    answer[1] = descent
    var size = 2
    var at = 0
    var width = 0f
    // The width up to the last letter that isn't a space.
    var seen = 0f
    while (true) {
        val place = next() ?: break
        while (at < place) {
            width += widths[at]
            if (!text[at].isWhitespace()) seen = width
            at++
        }
        if (size + 3 > answer.size) answer = answer.copyOf(answer.size * 2)
        answer[size++] = place.toFloat()
        answer[size++] = width
        answer[size++] = seen
    }
    return answer.copyOf(size)
}

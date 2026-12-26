package io.cortexkit.alfonso.design

import android.content.Context
import android.content.res.Resources
import android.graphics.Paint
import android.graphics.Typeface
import android.util.TypedValue

/** The typefaces of the app. [resource] is a font family with all its weights, or null for one that the phone brings along. */
enum class Face(val resource: Int?, private val ofThePhone: Typeface?) {
    /** What a Fonso says and asks. */
    VOICE(R.font.voice, null),

    /** Small labels, times and numbers. */
    LABEL(R.font.label, null),

    /** Everything else is set in the phone's own typeface. */
    PHONE(null, Typeface.DEFAULT),

    CODE(null, Typeface.MONOSPACE),
    ;

    /** The first call for a typeface of the app reads its file, so it doesn't belong on the main thread. */
    fun typeface(context: Context, weight: Int): Typeface =
        Typeface.create(if (resource == null) ofThePhone else context.resources.getFont(resource), weightFor(weight), false)

    /**
     * The weight with which this typeface looks on this phone as [meant]. Everybody who names a weight for one of the phone's typefaces has to ask
     * here first.
     *
     * Many phones have no 600, among them all with Android 10 and 11. Of 500 and 700, which are equally near, Android takes 500 then, and titles,
     * names and buttons look nearly like the words around them.
     */
    fun weightFor(meant: Int): Int = if (this == PHONE && meant == 600 && !hasSemiBold) 700 else meant

    private companion object {
        /** Android doesn't say which weights a typeface has. But a letter of another weight has another width. */
        val hasSemiBold by lazy {
            val paint = Paint().apply { textSize = 1_000f }
            val (medium, semiBold, bold) = listOf(500, 600, 700).map { weight ->
                paint.typeface = Typeface.create(Typeface.DEFAULT, weight, false)
                paint.measureText("Hire Harbour-letters")
            }
            // A typeface in which all three are as wide says nothing, and keeps what was meant.
            semiBold != medium || medium == bold
        }
    }
}

/**
 * How one kind of text looks. The sizes live in the resources, where XML can use them, too.
 *
 * [line] is the height of a line, or null when the text stands alone and the typeface's own height is right.
 * [spacing] is the space between letters, as a part of the size of the text.
 */
class TextLook(val face: Face, val weight: Int, val size: Int, val line: Int?, val spacing: Float = 0f) {
    /**
     * The size as it is written in the resources, before the phone's setting for larger text. Android's own
     * getDimension returns pixels, from which the setting can't be taken out again, and Compose wants the number.
     */
    fun sizeSp(resources: Resources): Float = resources.writtenNumber(size)

    fun lineSp(resources: Resources): Float? = line?.let { resources.writtenNumber(it) }

    private fun Resources.writtenNumber(dimension: Int): Float {
        val value = TypedValue()
        getValue(dimension, value, true)
        return TypedValue.complexToFloat(value.data)
    }

    companion object {
        /** What a Fonso says at the top of its page. */
        val voice = TextLook(Face.VOICE, 400, R.dimen.text_voice, R.dimen.line_voice)

        /** A question on its own page. */
        val question = TextLook(Face.VOICE, 500, R.dimen.text_question, R.dimen.line_question)

        /** A question among others. */
        val questionInList = TextLook(Face.VOICE, 500, R.dimen.text_question_in_list, R.dimen.line_question_in_list)

        /** The name of a room in the list of them. */
        val roomName = TextLook(Face.VOICE, 600, R.dimen.text_question_in_list, R.dimen.line_question_in_list)

        /** What an approval is about. */
        val approval = TextLook(Face.PHONE, 600, R.dimen.text_approval, R.dimen.line_approval)

        /** The title of a page that lies on top. */
        val pageTitle = TextLook(Face.PHONE, 600, R.dimen.text_page_title, null)

        /** A Fonso's name, and the words on a large button. */
        val name = TextLook(Face.PHONE, 600, R.dimen.text_name, null)

        /** The title of a card. */
        val cardTitle = TextLook(Face.PHONE, 600, R.dimen.text_card_title, R.dimen.line_card_title)

        /** Messages, and what a person types. */
        val body = TextLook(Face.PHONE, 400, R.dimen.text_body, R.dimen.line_body)

        /** A notice in a list. */
        val notice = TextLook(Face.PHONE, 500, R.dimen.text_notice, R.dimen.line_notice)

        /** An answer to choose. */
        val option = TextLook(Face.PHONE, 600, R.dimen.text_option, R.dimen.line_option)

        /** The title of a row that has a button beside it. */
        val besideButton = TextLook(Face.PHONE, 600, R.dimen.text_beside_button, R.dimen.line_beside_button)

        /** The lines below a title. */
        val second = TextLook(Face.PHONE, 400, R.dimen.text_second, R.dimen.line_second)

        /** The words on a small button or a switch. */
        val smallButton = TextLook(Face.PHONE, 600, R.dimen.text_small_button, null)

        /** What a Fonso works on. */
        val tool = TextLook(Face.PHONE, 500, R.dimen.text_tool, null)

        /** The words beside it, and a Fonso's thinking. */
        val toolDetail = TextLook(Face.PHONE, 400, R.dimen.text_tool_detail, R.dimen.line_tool_detail)

        /** Code and changes to a file. */
        val code = TextLook(Face.CODE, 400, R.dimen.text_code, R.dimen.line_code)

        /** What a Fonso is doing, and filters. */
        val state = TextLook(Face.LABEL, 500, R.dimen.text_state, R.dimen.line_state)

        /** Times and other small facts. */
        val meta = TextLook(Face.LABEL, 500, R.dimen.text_meta, R.dimen.line_meta)

        /** The heading of a part of a page, in capitals. */
        val section = TextLook(Face.LABEL, 700, R.dimen.text_section, R.dimen.line_section, spacing = 0.092f)

        /** A number at the edge of a sign. */
        val badge = TextLook(Face.LABEL, 700, R.dimen.text_badge, R.dimen.line_badge)

        /** The title of a page with one thing to do, such as signing in. */
        val fullTitle = TextLook(Face.PHONE, 600, R.dimen.text_full_title, R.dimen.line_full_title)

        /** The title of a sheet. */
        val sheetTitle = TextLook(Face.PHONE, 600, R.dimen.text_sheet_title, R.dimen.line_sheet_title)

        /** The words below it. */
        val sheetWords = TextLook(Face.PHONE, 400, R.dimen.text_sheet_words, R.dimen.line_sheet_words)

        /** What a fact is called, at the left of its value. */
        val lineName = TextLook(Face.PHONE, 500, R.dimen.text_line_name, R.dimen.line_line_name)

        /** The value of a fact, at the right. */
        val value = TextLook(Face.PHONE, 400, R.dimen.text_value, R.dimen.line_value)

        /** What a field is for, above it, and the title of a tinted box with something to read. */
        val label = TextLook(Face.PHONE, 600, R.dimen.text_label, R.dimen.line_label)

        /** The words on the large button. */
        val button = TextLook(Face.PHONE, 600, R.dimen.text_button, R.dimen.line_button)

        /** The words on a button that shares its line with another one. */
        val halfButton = TextLook(Face.PHONE, 600, R.dimen.text_half_button, R.dimen.line_half_button)

        /** A word about something, in a small box beside its name. */
        val badgeWords = TextLook(Face.LABEL, 600, R.dimen.text_badge_words, R.dimen.line_badge_words)

        /** Why a page is empty. */
        val emptyTitle = TextLook(Face.VOICE, 500, R.dimen.text_empty_title, R.dimen.line_empty_title)

        /** What the app is doing while the person can only wait. */
        val waiting = TextLook(Face.PHONE, 600, R.dimen.text_waiting, R.dimen.line_waiting)

        /** That something has failed for good, in place of a whole page. */
        val failedTitle = TextLook(Face.PHONE, 600, R.dimen.text_failed_title, R.dimen.line_failed_title)

        /** A code that a person types or compares, digit by digit. */
        val typedCode = TextLook(Face.LABEL, 500, R.dimen.text_code_typed, R.dimen.line_code_typed, spacing = 0.077f)

        /** The words that a person carries from this phone to a computer. */
        val fourWords = TextLook(Face.LABEL, 500, R.dimen.text_four_words, R.dimen.line_four_words)

        /** With whom a call is. */
        val callName = TextLook(Face.PHONE, 600, R.dimen.text_call_name, R.dimen.line_call_name)

        /** What was said last on a call. As large as a Fonso's words, but these are spoken ones, also the person's. */
        val callSaid = TextLook(Face.PHONE, 400, R.dimen.text_voice, R.dimen.line_voice)

        /** Why a call is over. */
        val callEnd = TextLook(Face.PHONE, 600, R.dimen.text_call_end, R.dimen.line_call_end)
    }
}

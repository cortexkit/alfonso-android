package io.cortexkit.alfonso.page

import android.content.Context
import android.content.res.ColorStateList
import android.graphics.Color
import android.graphics.drawable.Drawable
import android.graphics.drawable.GradientDrawable
import android.graphics.drawable.RippleDrawable
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.widget.Button
import android.widget.TextView
import io.cortexkit.alfonso.design.R as Design
import io.cortexkit.alfonso.design.TextLook

/** The small parts that the page's bar, its messages and its sheets are made of. */
internal class PageLook(private val context: Context) {
    fun dp(value: Number): Int = TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, value.toFloat(), context.resources.displayMetrics).toInt()
    fun size(id: Int): Int = context.resources.getDimensionPixelSize(id)
    fun color(id: Int): Int = context.getColor(id)

    fun text(look: TextLook, color: Int, words: CharSequence? = null) = TextView(context).apply { dress(look, color, words) }

    private fun TextView.dress(look: TextLook, color: Int, words: CharSequence?) {
        typeface = look.face.typeface(context, look.weight)
        setTextSize(TypedValue.COMPLEX_UNIT_PX, resources.getDimension(look.size))
        look.line?.let { lineHeight = resources.getDimensionPixelSize(it) }
        letterSpacing = look.spacing
        setTextColor(color(color))
        text = words
        includeFontPadding = false
    }

    fun shape(fill: Int, line: Int? = null, radius: Float, width: Float = 0.75f): GradientDrawable = GradientDrawable().apply {
        setColor(color(fill))
        cornerRadius = radius
        if (line != null) setStroke(dp(width).coerceAtLeast(1), color(line))
    }

    fun pressable(shape: Drawable): Drawable = RippleDrawable(ColorStateList.valueOf(color(Design.color.hairline)), shape, null)

    /** A button with words. Without [fill] only the words are there. */
    fun button(words: Int, look: TextLook, color: Int, fill: Int? = null, line: Int? = null, height: Int, press: () -> Unit) = Button(context).apply {
        dress(look, color, context.getString(words))
        isAllCaps = false
        gravity = Gravity.CENTER
        minWidth = 0
        minimumWidth = 0
        minHeight = height
        minimumHeight = height
        setPadding(dp(16), 0, dp(16), 0)
        stateListAnimator = null
        background = if (fill == null) {
            RippleDrawable(ColorStateList.valueOf(color(Design.color.hairline)), null, shape(Design.color.card, radius = height / 2f))
        } else {
            pressable(shape(fill, line, height / 2f))
        }
        setOnClickListener { press() }
    }

    fun roundButton(sign: Int, words: Int, press: (View) -> Unit) = android.widget.ImageButton(context).apply {
        setImageResource(sign)
        contentDescription = context.getString(words)
        background = pressable(shape(Design.color.card, Design.color.hairline, size(Design.dimen.round_button) / 2f))
        elevation = dp(2).toFloat()
        outlineAmbientShadowColor = Color.TRANSPARENT
        setOnClickListener(press)
    }
}

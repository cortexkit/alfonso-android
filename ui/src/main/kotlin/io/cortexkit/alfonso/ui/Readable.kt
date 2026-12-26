package io.cortexkit.alfonso.ui

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.toArgb

/**
 * Somebody's own color as the color of words on the page or on a card. Many of them are too light for that by day, and some too dark in the
 * dark. Such a one gets just as much black or white as it needs for 4.5 to 1, and any other stays as it is. A sign or a line keeps the color
 * itself.
 */
fun Colors.forWords(color: Color): Color = forWords(color, paper, card) ?: ink

/** The same for something that is drawn without Compose, such as a name among written words: colors as Android has them. */
fun forWords(color: Int, paper: Int, card: Int, ink: Int): Int = forWords(Color(color), Color(paper), Color(card))?.toArgb() ?: ink

private fun forWords(color: Color, paper: Color, card: Color): Color? {
    val isDark = paper.luminance() < 0.5f
    val end = if (isDark) Color.White else Color.Black
    return (0..STEPS).firstNotNullOfOrNull { step -> lerp(color, end, step / STEPS.toFloat()).takeIf { it.on(paper) >= LEAST && it.on(card) >= LEAST } }
}

/** How much two colors differ, as the rules for readable pages count it: 1 for the same one, 21 for black on white. */
private fun Color.on(ground: Color): Float {
    val one = luminance() + 0.05f
    val other = ground.luminance() + 0.05f
    return maxOf(one, other) / minOf(one, other)
}

/** A little more than 4.5, because a pixel holds only whole numbers. */
private const val LEAST = 4.55f
private const val STEPS = 40

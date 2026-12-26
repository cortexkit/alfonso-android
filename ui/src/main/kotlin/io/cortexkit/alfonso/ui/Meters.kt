package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.dp

/** A strip of equal tiles. With larger text, fewer tiles fit and the others can be scrolled into view. */
@Composable
fun MeterStrip(content: LazyListScope.() -> Unit) {
    LazyRow(contentPadding = PaddingValues(start = 16.dp, end = 16.dp, bottom = 12.dp), horizontalArrangement = Arrangement.spacedBy(10.dp), content = content)
}

/** A ring and its words are one button. Without a fraction the ring has no colored arc. */
@Composable
fun MeterTile(title: Words, detail: Words, amount: Words?, part: Double?, tone: Tone, onTap: () -> Unit, sign: Sign? = null, press: Press = Press.Yes) {
    val wide = LocalDensity.current.fontScale > 1.3f
    val look = LocalLook.current
    Column(
        Modifier.width(if (wide) 150.dp else 102.dp).cardBack(look).pressed(press, 18.dp, onPress = onTap)
            .padding(horizontal = 6.dp, vertical = 10.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(3.dp),
    ) {
        val track = look.colors.chosen
        val arc = tone.color(look.colors)
        // A known zero still has a visible state. It must not look like the empty track of a missing reading.
        Box(
            Modifier.size(if (wide) 94.dp else 60.dp).drawBehind {
                val edge = 6.dp.toPx()
                val inset = Offset(edge, edge)
                val room = Size(size.width - 2 * edge, size.height - 2 * edge)
                val stroke = Stroke(edge, cap = StrokeCap.Round)
                drawArc(track, -90f, 360f, false, inset, room, style = stroke)
                if (part != null) {
                    val sweep = if (part == 0.0) 360f else (360 * part.coerceIn(0.0, 1.0)).toFloat()
                    drawArc(if (part == 0.0) arc.copy(alpha = 0.35f) else arc, -90f, sweep, false, inset, room, style = stroke)
                }
            }.padding(9.dp),
            contentAlignment = Alignment.Center,
        ) {
            if (amount != null) Paragraph(amount, Letters.Title, isCentered = true)
            else if (sign != null) SignOf(sign, tone = Tone.Soft)
        }
        Paragraph(title, Letters.Title, isCentered = true)
        Paragraph(detail, Letters.Small, isCentered = true)
        Reason(press)
    }
}

/** One equally wide meter per reading. Only the space for each meter is divided, never the readings. */
@Composable
fun Meter(parts: List<Double>, tone: Tone) {
    Row(horizontalArrangement = Arrangement.spacedBy(3.dp)) {
        for (part in parts) Box(Modifier.weight(1f)) { Meter(part.toFloat(), tone) }
    }
}

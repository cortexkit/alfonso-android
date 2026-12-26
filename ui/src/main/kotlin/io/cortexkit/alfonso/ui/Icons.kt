package io.cortexkit.alfonso.ui

import android.content.res.Resources
import android.graphics.Paint
import android.graphics.Typeface
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.R as Design

/**
 * All signs of Lucide, by the names under which a computer calls them. They come as a typeface, because a template can name any of the 1,640
 * and as drawings of their own they'd be ten times as large.
 */
class Icons private constructor(internal val typeface: Typeface, private val signs: Map<String, String>) {
    internal fun sign(name: String): String? = signs[name]

    companion object {
        /** Reads both files, so it doesn't belong on the main thread. */
        fun read(resources: Resources): Icons {
            val signs = HashMap<String, String>(2_200)
            resources.openRawResource(R.raw.lucide_names).bufferedReader().useLines { lines ->
                for (line in lines) signs[line.substringBefore(' ')] = line.substringAfter(' ').toInt(16).toChar().toString()
            }
            return Icons(resources.getFont(Design.font.lucide), signs)
        }
    }
}

/**
 * A sign that a computer has chosen for something of its own: a flow, a template, a package. It says the name of one of Lucide's. For the app's
 * own signs there's [SignOf].
 *
 * One that this version doesn't know is a quiet dot, and so is none. The name is never shown.
 *
 * @param size of the sign. The place around it is 2 larger, so that words behind it begin where they do behind a [SignOf].
 */
@Composable
fun Icon(name: String?, size: Dp = 20.dp, tone: Tone = Tone.Soft) {
    val faces = LocalFaces.current
    val icons = remember(faces) { faces.icons() }
    val color = tone.color(colors)
    val faint = colors.faint
    Spacer(
        Modifier.size(size + 2.dp).drawWithCache {
            val all = icons.value ?: return@drawWithCache onDrawBehind {}
            val sign = name?.let(all::sign) ?: return@drawWithCache onDrawBehind { drawCircle(faint, 3.dp.toPx()) }
            // Each sign fills a square as high as its letters are large, and stands on the line.
            val letters = Paint(Paint.ANTI_ALIAS_FLAG).apply {
                typeface = all.typeface
                textSize = size.toPx()
                this.color = color.toArgb()
            }
            val edge = 1.dp.toPx()
            onDrawBehind { drawIntoCanvas { it.nativeCanvas.drawText(sign, edge, edge + letters.textSize, letters) } }
        },
    )
}

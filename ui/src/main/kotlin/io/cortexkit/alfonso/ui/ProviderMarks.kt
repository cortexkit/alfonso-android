package io.cortexkit.alfonso.ui

import android.content.res.AssetManager
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathFillType
import androidx.compose.ui.graphics.drawscope.Fill
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.unit.Dp
import java.io.IOException

/** What is known about the mark of a provider. */
@Immutable
sealed interface MarkOfProvider {
    /** It's being read, which takes some milliseconds. */
    data object Coming : MarkOfProvider

    /** The app has none. The first letter of the name stands in its place. */
    data object None : MarkOfProvider

    /** Its shapes in a square, drawn in the color of the ink. `scripts/provider-marks.py` says how the files are written. */
    class Shapes internal constructor(internal val side: Float, internal val shapes: List<Shape>) : MarkOfProvider

    /** @property line how wide it's drawn. Null for one that is filled. */
    class Shape internal constructor(internal val path: Path, internal val alpha: Float, internal val line: Float?)
}

/** Reads the mark of a provider from the app's own files. Not on the main thread. */
fun markOfProvider(assets: AssetManager, provider: String): MarkOfProvider {
    // The id comes from a computer, and it's the name of a file here.
    if (!ID.matches(provider)) return MarkOfProvider.None
    val text = try {
        assets.open("marks/$provider").use { it.readBytes().decodeToString() }
    } catch (_: IOException) {
        return MarkOfProvider.None
    }
    val lines = text.trimEnd().split('\n')
    return MarkOfProvider.Shapes(lines.first().toFloat(), lines.drop(1).map(::shape))
}

private val ID = Regex("[a-z0-9][a-z0-9.-]*")

private fun shape(line: String): MarkOfProvider.Shape {
    val (how, lines) = line.split(' ', limit = 2)
    val look = how.substringBefore('@')
    val percent = how.substringAfter('@', "100").toInt()
    val path = PathParser().parsePathString(lines).toPath()
    if (look == "fe") path.fillType = PathFillType.EvenOdd
    return MarkOfProvider.Shape(path, percent / 100f, if (look.startsWith("s")) look.drop(1).toFloat() else null)
}

@Composable
internal fun Drawn(mark: MarkOfProvider.Shapes, size: Dp, color: Color) = Spacer(
    Modifier.size(size).drawBehind {
        val part = this.size.width / mark.side
        scale(part, part, Offset.Zero) {
            for (shape in mark.shapes) drawPath(shape.path, color, shape.alpha, shape.line?.let { Stroke(it) } ?: Fill)
        }
    },
)

package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.unit.Dp

/** A sign of somebody else, in their own colors, which are the same in the dark look. */
enum class Logo(private val size: Float, private val parts: List<Pair<Long, String>>) {
    Google(
        48f,
        listOf(
            0xffea4335 to "M24 9.5c3.5 0 6.7 1.2 9.2 3.6l6.9-6.9C35.9 2.4 30.5 0 24 0 14.6 0 6.5 5.4 2.6 13.2l8 6.2C12.4 13.7 17.7 9.5 24 9.5z",
            0xff4285f4 to "M47 24.6c0-1.6-.2-3.1-.4-4.6H24v9h12.9c-.6 3-2.3 5.5-4.8 7.2l7.7 6C44.4 38 47 31.8 47 24.6z",
            0xfffbbc05 to "M10.5 28.6c-.5-1.4-.8-3-.8-4.6s.3-3.2.8-4.6l-8-6.2C.9 16.5 0 20.1 0 24s.9 7.5 2.6 10.8l7.9-6.2z",
            0xff34a853 to "M24 48c6.5 0 11.9-2.1 15.9-5.8l-7.7-6c-2.2 1.4-4.9 2.3-8.2 2.3-6.3 0-11.6-4.2-13.5-9.9l-8 6.2C6.5 42.6 14.6 48 24 48z",
        ),
    ),
    ;

    internal val paths: List<Pair<Color, Path>> by lazy(LazyThreadSafetyMode.PUBLICATION) {
        parts.map { (color, lines) -> Color(color) to PathParser().parsePathString(lines).toPath() }
    }
    internal val whole get() = size
}

@Composable
internal fun Drawn(logo: Logo, size: Dp) = Spacer(
    Modifier.size(size).drawWithCache {
        val part = this.size.width / logo.whole
        onDrawBehind { scale(part, part, Offset.Zero) { for ((color, path) in logo.paths) drawPath(path, color) } }
    },
)

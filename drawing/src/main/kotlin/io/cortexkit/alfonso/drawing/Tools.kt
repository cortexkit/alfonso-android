package io.cortexkit.alfonso.drawing

import androidx.compose.runtime.Immutable

internal enum class Tool { Pen, Marker, Arrow, Box, Text }

/**
 * What a finger draws with.
 *
 * @property isCover which of its two looks the box has.
 */
@Immutable
internal data class Chosen(val tool: Tool, val ink: Ink, val width: Width = Width.Medium, val isCover: Boolean = false) {
    /** For the phone's memory, see [chosen]. */
    fun written() = "${tool.name} ${ink.name} ${width.name} $isCover"

    companion object {
        /** Before anybody has chosen something: red is seen on a photo, and black is what one writes with on paper. */
        fun first(isSheet: Boolean) = Chosen(Tool.Pen, if (isSheet) Ink.Black else Ink.Red)
    }
}

/** What [Chosen.written] has written. Null when it was written by a version of the app that knew other tools. */
internal fun chosen(written: String?): Chosen? {
    val parts = written?.split(' ') ?: return null
    if (parts.size != 4) return null
    return Chosen(
        Tool.entries.find { it.name == parts[0] } ?: return null,
        Ink.entries.find { it.name == parts[1] } ?: return null,
        Width.entries.find { it.name == parts[2] } ?: return null,
        parts[3].toBooleanStrictOrNull() ?: return null,
    )
}

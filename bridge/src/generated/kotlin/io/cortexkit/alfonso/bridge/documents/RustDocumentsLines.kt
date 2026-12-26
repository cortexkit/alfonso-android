// Made by rust/phone-mirror from rust/phone-documents/src/lines.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.documents

import io.cortexkit.alfonso.bridge.Part

/** A line of a text. */
data class Line(
    /** Its number in the whole text, counted from one. */
    val number: Long,
    /** The line without its end. Of a long one it's the beginning. */
    val text: String,
    /** So many of its bytes are missing here. When it isn't zero, the screen says that the line is cut. */
    val missing: Long,
    /** Where the whole line stands in the file, without its end, also when it's cut here. */
    val bytes: Part,
)

/** What a screen gets at a time. */
data class Window(
    /** The lines, at most 200 of them and at most 64 KB. There's always one at least, unless none was left. */
    val lines: List<Line>,
    /** There are lines before these that can be had without `Lines::show_above`. */
    val moreBefore: Boolean,
    /** There are lines behind these that can be had without `Lines::show_below`. */
    val moreBehind: Boolean,
)

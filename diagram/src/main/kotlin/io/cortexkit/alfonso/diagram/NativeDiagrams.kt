package io.cortexkit.alfonso.diagram

/** Lays a diagram out. The real one is [NativeDiagrams]; tests bring their own. */
internal fun interface Engine {
    /**
     * Asks [words] on this thread, as often as it needs to.
     *
     * @param source in UTF-8.
     * @param longest in milliseconds. When they're over, the layout ends itself, and there's no diagram.
     * @return the bytes for [diagramOf], or `null` when it can't be drawn exactly. It never throws.
     */
    fun draw(source: ByteArray, width: Float, isDark: Boolean, longest: Long, words: Words): ByteArray?
}

/**
 * Knows how wide words are. Rust finds `measure` by its name, so `consumer-rules.pro` keeps the shrinker from changing it.
 */
internal fun interface Words {
    /**
     * @param text is never empty and has no end of a line in it.
     * @return how far the letters go up and down from the line that they stand on, and then for each place where the text may
     *   break: the place, the width up to it, and this width without the spaces right before it. The last place is the end of
     *   the text. `null` ends the diagram, and so does an exception.
     */
    fun measure(text: String, size: Float, weight: Int, isSlanted: Boolean, isCode: Boolean): FloatArray?
}

/** The Rust side is `diagram/rust/alfonso-diagram-jni/src/lib.rs`. The first use loads the library. */
internal object NativeDiagrams : Engine {
    init {
        System.loadLibrary("alfonso_diagram")
    }

    external override fun draw(source: ByteArray, width: Float, isDark: Boolean, longest: Long, words: Words): ByteArray?
}

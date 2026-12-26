package io.cortexkit.alfonso.viewer.pdf

/**
 * Where a person is in a PDF. It means the same on every screen, in every direction, and however many pages have been
 * measured by then, so it can be written down and used after Android has ended the app.
 */
data class PdfPlace(
    /** The page at the upper edge of the view, counted from 0. */
    val page: Int = 0,
    /** How much of that page is above the edge, as a part of its height. Slightly over 1 when the edge is below the page. */
    val down: Float = 0f,
    /** What part of the page's width is left of the middle of the view. */
    val across: Float = 0.5f,
    /** How far the page is enlarged, from 1 to 5. */
    val zoom: Float = 1f,
) {
    /** For the page around to keep. [read] understands it. */
    fun written(): String = "$page $down $across $zoom"

    companion object {
        /** What [written] has made, or null when it's anything else. */
        fun read(written: String?): PdfPlace? {
            val parts = written?.split(' ')?.takeIf { it.size == 4 } ?: return null
            val page = parts[0].toIntOrNull()?.takeIf { it >= 0 } ?: return null
            val (down, across, zoom) = parts.drop(1).map { part -> part.toFloatOrNull()?.takeIf { it.isFinite() } ?: return null }
            return PdfPlace(page, down, across, zoom)
        }
    }
}

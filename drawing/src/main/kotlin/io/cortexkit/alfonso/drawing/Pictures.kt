package io.cortexkit.alfonso.drawing

import android.graphics.Bitmap
import android.graphics.ColorSpace
import android.graphics.ImageDecoder
import android.os.Build
import java.io.File
import java.io.IOException

/** What the first bytes of a photo say about it: its size as a person sees it, already turned, and its type. */
internal class Header(val paper: Paper, val type: String)

/** Ends the reading of a photo after its first bytes. */
private class HeaderRead(val header: Header) : RuntimeException(null, null, false, false)

/** @throws IOException when Android can't read it. */
internal fun headerOf(photo: File): Header = try {
    ImageDecoder.decodeBitmap(ImageDecoder.createSource(photo)) { _, info, _ -> throw HeaderRead(Header(Paper(info.size.width, info.size.height), info.mimeType)) }
    throw IOException()
} catch (e: HeaderRead) {
    e.header
}

/**
 * Reads a photo, turned the right way. Not on the main thread.
 *
 * @param longest its longest side at most.
 * @param isChanged it will be drawn on.
 * @throws IOException when Android can't read it, or only its beginning.
 */
internal fun photoOf(file: File, longest: Int, isChanged: Boolean): Bitmap {
    val bitmap = ImageDecoder.decodeBitmap(ImageDecoder.createSource(file)) { decoder, info, _ ->
        val paper = Paper(info.size.width, info.size.height).within(longest)
        decoder.setTargetSize(paper.width, paper.height)
        // Otherwise Android likes to keep it in the graphics memory, where nothing can be drawn on it and from where it can't be written.
        decoder.allocator = ImageDecoder.ALLOCATOR_SOFTWARE
        decoder.isMutableRequired = isChanged
        decoder.setTargetColorSpace(ColorSpace.get(ColorSpace.Named.SRGB))
    }
    bitmap.forgetsBrightness()
    return bitmap
}

/**
 * Newer phones put a second, small picture beside a photo, which says how bright each place is on very bright screens. It shows everything that
 * is in the photo, so it would show what somebody has covered.
 */
internal fun Bitmap.forgetsBrightness() {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) gainmap = null
}

/** The same shape with a longest side of at most [longest], and never larger than it is. */
internal fun Paper.within(longest: Int): Paper {
    val now = maxOf(width, height)
    if (now <= longest) return this
    fun part(side: Int) = Math.round(side * longest / now.toDouble()).toInt().coerceAtLeast(1)
    return Paper(part(width), part(height))
}

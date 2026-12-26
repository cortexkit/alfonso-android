package io.cortexkit.alfonso.flows

import androidx.compose.runtime.Immutable
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import io.cortexkit.alfonso.bridge.run.Opens
import io.cortexkit.alfonso.bridge.run.Picture
import io.cortexkit.alfonso.bridge.run.Point

// Where the picture of a run stands on the screen: only numbers, so that everything about it can be tested without a screen.

/**
 * Which part of a run is seen.
 *
 * @property middle the point of the picture that is in the middle of the room, in dp of the picture.
 * @property scale 1 is the size at which the steps are read.
 */
@Immutable
internal data class Camera(val middle: Offset, val scale: Float)

/**
 * The room in which a run is seen, and how far it can be moved in it.
 *
 * @property size of the room, in dp.
 * @property lower what Android's bar and the fade take at the lower end. The last step can be moved above that.
 */
@Immutable
internal data class Room(val size: Size, val lower: Float, val picture: Size) {
    /** Everything is on the screen at once. A small run is never made larger for that. */
    val whole: Float = if (picture.width <= 0f || picture.height <= 0f || size.isEmpty()) 1f
    else minOf(1f, (size.width - 2 * SIDE) / picture.width, (size.height - UPPER - lower) / picture.height).coerceAtLeast(SMALLEST)

    /** The part of the picture that is seen, in its own dp. */
    fun seen(camera: Camera): Rect {
        val wide = size.width / camera.scale / 2
        val high = size.height / camera.scale / 2
        return Rect(camera.middle.x - wide, camera.middle.y - high, camera.middle.x + wide, camera.middle.y + high)
    }

    /** Where this point of the room lies in the picture. */
    fun inPicture(point: Offset, camera: Camera): Offset = camera.middle + (point - Offset(size.width / 2, size.height / 2)) / camera.scale

    /**
     * Moves so far as there's something to see. A picture that is smaller than the room stands in its middle from left to right, and at its upper
     * end.
     *
     * @param from where it was. When a new answer has pushed it over an edge, it isn't torn back: it can only be moved the right way.
     */
    fun held(to: Camera, from: Camera? = null): Camera {
        val scale = to.scale.coerceIn(whole, LARGEST)
        val x = along(to.middle.x, from?.middle?.x, picture.width, size.width, SIDE, SIDE, scale, isCentered = true)
        val y = along(to.middle.y, from?.middle?.y, picture.height, size.height, UPPER, lower, scale, isCentered = false)
        return Camera(Offset(x, y), scale)
    }

    private fun along(to: Float, from: Float?, length: Float, room: Float, before: Float, behind: Float, scale: Float, isCentered: Boolean): Float {
        // The middle of the room, when the picture's beginning is at the beginning of the room, and when its end is at the end.
        val first = (room / 2 - before) / scale
        val last = length - (room / 2 - behind) / scale
        val fits = if (isCentered) length * scale <= room else last <= first
        val still = if (isCentered) length / 2 else first
        val least = if (fits) still else first
        val most = if (fits) still else last
        return to.coerceIn(minOf(least, from ?: least), maxOf(most, from ?: most))
    }

    /** Where a page opens that hasn't shown this run yet, and where "What's running" leads: that step stands in the upper third. */
    fun opens(picture: Picture): Camera = when (val opens = picture.opens) {
        is Opens.Card -> picture.cards.getOrNull(opens.card.toInt())?.place?.let { place ->
            held(Camera(Offset(place.left + place.width / 2, place.top + size.height * (0.5f - THIRD)), 1f))
        }
        is Opens.Top -> null
    } ?: held(Camera(Offset((picture.opens as? Opens.Top)?.middle ?: (picture.width / 2), 0f), 1f))

    /** After a double tap: everything at once, or this point at the size at which it's read. */
    fun turned(camera: Camera, at: Offset): Camera {
        val isReadable = camera.scale > whole * 1.05f
        if (isReadable) return held(Camera(camera.middle, whole))
        return held(Camera(inPicture(at, camera), 1f))
    }

    /** After two fingers have moved: what lay between them still does. */
    fun pinched(camera: Camera, by: Float, around: Offset, moved: Offset): Camera {
        val scale = (camera.scale * by).coerceIn(whole, LARGEST)
        val point = inPicture(around, camera)
        val middle = point - (around + moved - Offset(size.width / 2, size.height / 2)) / scale
        return held(Camera(middle, scale), camera)
    }

    /** Whether a finger finds a single step. Smaller ones are only looked at, and a tap leads to them. */
    fun canPress(scale: Float, height: Float): Boolean = height * scale >= FINGER

    companion object {
        const val LARGEST = 2f

        /** Below this no step would be a dot any more. A run of a thousand steps in a row is seen in parts even then. */
        const val SMALLEST = 0.02f
        private const val FINGER = 48f
        private const val SIDE = 9f
        private const val UPPER = 20f
        private const val THIRD = 0.3f
    }
}

/**
 * How far everything has moved for somebody who has seen [before] with this point in the middle of the room. When this picture takes the
 * place of the other one, the middle has to move as far, and then the step nearest to it stays exactly where it was. If that step isn't in this
 * picture, it's the next nearest one that is.
 *
 * The same rule stands in `rust/phone-run` (`Picture::moved_since`), and both are held against the same cases. It's needed here in the frame in
 * which the new picture is drawn, when only Kotlin knows where the finger has left it.
 */
internal fun Picture.movedSince(before: Picture, middle: Offset): Offset {
    val now = cards.associateBy { it.id }
    val (old, new) = before.cards.mapNotNull { card -> now[card.id]?.let { card.place to it.place } }
        // Between two at the same distance the nearer middle decides.
        .minWithOrNull(compareBy({ (place, _) -> place.farFrom(middle) }, { (place, _) -> (place.middle() - middle).getDistanceSquared() })) ?: return Offset.Zero
    return new.middle() - old.middle()
}

/** Whether words are drawn on the steps. On smaller ones nobody could read them, and there each step has only the sign of its state. */
internal fun hasWords(scale: Float) = scale >= 1f / 3

/**
 * Whether "What's running" is offered to somebody who sees this part at this size: something runs or waits for an answer, and none of those steps
 * is in sight with its words. In sight is one whose middle is. `rust/phone-run` has the same rule (`Picture::offers_whats_running`), and both are
 * held against the same cases.
 */
internal fun Picture.offersWhatsRunning(sees: Rect, scale: Float): Boolean = whatsRunning.isNotEmpty() && !(hasWords(scale) && whatsRunning.any { sees.has(it) })

private fun Rect.has(point: Point) = point.x in left..right && point.y in top..bottom
private fun io.cortexkit.alfonso.bridge.run.Rect.middle() = Offset(left + width / 2, top + height / 2)

/** How far a place is from this point, squared. 0 for a point in it. */
private fun io.cortexkit.alfonso.bridge.run.Rect.farFrom(point: Offset): Float {
    val x = maxOf(left - point.x, point.x - (left + width), 0f)
    val y = maxOf(top - point.y, point.y - (top + height), 0f)
    return x * x + y * y
}

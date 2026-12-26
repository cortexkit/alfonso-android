package io.cortexkit.alfonso.drawing

import kotlin.math.hypot

/** What the fingers mean. All places are in pixels of the board. */
internal interface Means {
    /** A finger or the pen has come down to draw. */
    fun begins(x: Float, y: Float)
    fun goesOn(x: Float, y: Float)

    /** It was lifted, and what it has drawn stays. */
    fun ends()

    /** It wasn't meant: nothing of it stays. */
    fun drops()

    /** The photo follows the fingers: it's moved by this much, and gets larger around this place. */
    fun moves(byX: Float, byY: Float, larger: Float, aroundX: Float, aroundY: Float)

    /** The photo lies still again. */
    fun rests()
}

/**
 * Decides what the fingers on the board mean.
 *
 * - One finger draws. Two move the photo and make it larger.
 * - Nobody puts two fingers down at once. So what the first one had begun goes away when the second one comes within [PINCH] milliseconds, or
 *   when the first one has hardly moved until then. A line that is older goes on, and the second finger counts for nothing.
 * - Once a pen has touched, only the pen draws, and a finger moves the photo. While the pen is down, fingers do nothing at all: they are the
 *   ball of the hand.
 * - What Android takes back, because it was a palm or its own gesture, leaves nothing.
 *
 * @param still so many pixels a finger can move and still have stood still.
 * @param draws false on a page where a photo is only looked at.
 */
internal class Hand(private val still: Float, private val draws: Boolean, private val means: Means) {
    private class Finger(val id: Int, var x: Float, var y: Float)

    /** The finger or the pen that draws. */
    private var drawing: Finger? = null
    private var isPenDrawing = false
    private var began = 0L
    private var beganX = 0f
    private var beganY = 0f
    private var hasMoved = false

    /** The one or two fingers that move the photo. */
    private val moving = ArrayList<Finger>(2)

    /** One finger alone has to go a little before the photo follows. Two don't. */
    private var follows = false
    private var hasPen = false

    fun down(id: Int, x: Float, y: Float, time: Long, isPen: Boolean) {
        if (isPen && draws) return penDown(id, x, y, time)
        val drawer = drawing
        when {
            drawer != null -> if (!isPenDrawing && (time - began < PINCH || !hasMoved)) {
                drawing = null
                means.drops()
                moving += drawer
                moving += Finger(id, x, y)
                follows = true
            }
            moving.size == 1 -> {
                moving += Finger(id, x, y)
                follows = true
            }
            moving.isEmpty() && (hasPen || !draws) -> {
                moving += Finger(id, x, y)
                follows = false
                beganX = x
                beganY = y
            }
            moving.isEmpty() -> begin(id, x, y, time, isPen = false)
        }
    }

    private fun penDown(id: Int, x: Float, y: Float, time: Long) {
        hasPen = true
        if (drawing != null) {
            if (isPenDrawing) return
            // The hand has touched before the pen in it.
            means.drops()
        }
        letGo()
        begin(id, x, y, time, isPen = true)
    }

    private fun begin(id: Int, x: Float, y: Float, time: Long, isPen: Boolean) {
        drawing = Finger(id, x, y)
        isPenDrawing = isPen
        began = time
        beganX = x
        beganY = y
        hasMoved = false
        means.begins(x, y)
    }

    /** A place where the finger that draws has been. Every one that Android knows of has to come through here, in their order. */
    fun drew(id: Int, x: Float, y: Float) {
        val drawer = drawing?.takeIf { it.id == id } ?: return
        if (drawer.x == x && drawer.y == y) return
        drawer.x = x
        drawer.y = y
        if (hypot(x - beganX, y - beganY) > still) hasMoved = true
        means.goesOn(x, y)
    }

    fun isDrawing(id: Int) = drawing?.id == id

    /** Where all fingers are now. For the ones that move the photo only this counts. */
    fun moved(place: (id: Int) -> Pair<Float, Float>?) {
        val one = moving.getOrNull(0) ?: return
        val other = moving.getOrNull(1)
        val (x, y) = place(one.id) ?: return
        if (other == null) {
            if (!follows && hypot(x - beganX, y - beganY) <= still) return
            // Without a jump by the way that it has gone until now.
            if (follows) means.moves(x - one.x, y - one.y, 1f, x, y)
            follows = true
            one.x = x
            one.y = y
            return
        }
        val (otherX, otherY) = place(other.id) ?: return
        val before = hypot(other.x - one.x, other.y - one.y)
        val now = hypot(otherX - x, otherY - y)
        val centerX = (x + otherX) / 2
        val centerY = (y + otherY) / 2
        // Two fingers that nearly touch would make it jump.
        val larger = if (before < 1f || now < 1f) 1f else now / before
        means.moves(centerX - (one.x + other.x) / 2, centerY - (one.y + other.y) / 2, larger, centerX, centerY)
        one.x = x
        one.y = y
        other.x = otherX
        other.y = otherY
    }

    /** @param isTakenBack Android says that it was a palm. */
    fun up(id: Int, isTakenBack: Boolean = false) {
        if (drawing?.id == id) {
            drawing = null
            if (isTakenBack) means.drops() else means.ends()
        }
        // The finger that stays goes on moving the photo. It must not begin to draw in the middle of that.
        if (moving.removeAll { it.id == id } && moving.isEmpty()) means.rests()
    }

    /** All fingers were lifted, or Android has taken the whole gesture for itself. */
    fun lost() {
        if (drawing != null) means.drops()
        drawing = null
        letGo()
    }

    private fun letGo() {
        if (moving.isEmpty()) return
        moving.clear()
        means.rests()
    }

    companion object {
        const val PINCH = 100L
    }
}

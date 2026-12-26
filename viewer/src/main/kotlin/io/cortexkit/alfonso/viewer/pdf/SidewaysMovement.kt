package io.cortexkit.alfonso.viewer.pdf

import kotlin.math.abs

/**
 * Decides whether a finger that moves sideways moves the enlarged page or belongs to the view around, which then shows
 * the next attachment: only when the page has come to its edge and the finger goes on.
 */
internal class SidewaysMovement(private val slop: Float) {
    private var past = 0f
    private var down = 0f

    fun start() {
        past = 0f
        down = 0f
    }

    /**
     * Returns true when the view around may have the movement.
     *
     * @param left how much of the sideways movement was left over at the edge.
     * @param dy the movement up or down. Somebody who reads along the edge moves a little sideways all the time.
     */
    fun moved(dx: Float, left: Float, dy: Float): Boolean {
        val staysAtEdge = left != 0f || dx == 0f && past != 0f
        val turnsBack = left * past < 0
        if (!staysAtEdge || turnsBack) start()
        if (!staysAtEdge) return false
        past += left
        down += abs(dy)
        return abs(past) > slop && abs(past) > down
    }
}

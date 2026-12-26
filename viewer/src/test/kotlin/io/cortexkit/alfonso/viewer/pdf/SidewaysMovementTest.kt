package io.cortexkit.alfonso.viewer.pdf

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class SidewaysMovementTest {
    private val movement = SidewaysMovement(16f).apply { start() }

    @Test
    fun onlyPastTheEdge() {
        repeat(50) { assertFalse(movement.moved(20f, 0f, 1f)) }
        assertFalse(movement.moved(20f, 10f, 0f))
        assertTrue(movement.moved(20f, 20f, 0f))
    }

    @Test
    fun turningBackStartsOver() {
        assertFalse(movement.moved(15f, 15f, 0f))
        assertFalse("back into the page", movement.moved(-5f, 0f, 0f))
        assertFalse(movement.moved(15f, 10f, 0f))
        assertFalse("the other edge of a page that isn't enlarged", movement.moved(-15f, -15f, 0f))
    }

    @Test
    fun readingAlongTheEdgeIsNoWish() {
        repeat(100) { assertFalse(movement.moved(1f, 1f, 9f)) }
    }
}

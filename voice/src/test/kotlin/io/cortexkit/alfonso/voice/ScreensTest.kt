package io.cortexkit.alfonso.voice

import org.junit.Assert.assertEquals
import org.junit.Test

class ScreensTest {
    private val told = mutableListOf<Boolean>()
    private val later = mutableListOf<Runnable>()
    private val screens = Screens({ _, work -> later += work }, told::add)

    @Test
    fun theLastScreenThatGoesTakesTheAppWithIt() {
        screens.started()
        screens.started()
        screens.stopped(isTurned = false)
        assertEquals(listOf(true, true), told)
        screens.stopped(isTurned = false)
        assertEquals("at once", listOf(true, true, false), told)
    }

    @Test
    fun aTurnOfThePhoneIsNoLeaving() {
        screens.started()
        screens.stopped(isTurned = true)
        screens.started()
        later.forEach(Runnable::run)
        assertEquals(listOf(true, true), told)
    }

    @Test
    fun aTurnAfterWhichNoScreenComesIsOne() {
        screens.started()
        screens.stopped(isTurned = true)
        assertEquals(listOf(true), told)
        later.forEach(Runnable::run)
        assertEquals(listOf(true, false), told)
    }

    @Test
    fun aScreenFromBeforeTheCountingIsLeftOut() {
        screens.stopped(isTurned = false)
        screens.started()
        assertEquals(listOf(true), told)
    }
}

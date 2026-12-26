package io.cortexkit.alfonso.call

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class HeldGateTest {
    private var now = 1_000L
    private val gate = HeldGate { now }

    private fun open(call: CallNumber = ONE, sound: Boolean = true, picture: Boolean = true, until: Long = 100_000) =
        gate.set(Order.Gate(call, sound, picture, until))

    private fun isOpen(call: CallNumber = ONE) = gate.letsSound(call) to gate.letsPicture(call)

    private fun openForLong() {
        gate.give(ONE)
        open()
        now += OLD_SOUND
        assertTrue(isOpen() == (true to true))
    }

    @Test
    fun nothingLeavesBeforeAnOrderAndTheSound() {
        assertTrue(isOpen() == (false to false))
        gate.give(ONE)
        now += OLD_SOUND
        assertTrue("Android's sound alone opens nothing", isOpen() == (false to false))
        gate.take()
        open()
        now += OLD_SOUND
        assertTrue("the core's order alone opens nothing, either", isOpen() == (false to false))
    }

    @Test
    fun itShutsByItselfAtTheMomentThatWasSaid() {
        openForLong()
        now = 99_999
        assertTrue(isOpen() == (true to true))
        now = 100_000
        assertTrue(isOpen() == (false to false))
    }

    @Test
    fun aLaterMomentKeepsItOpenWithoutAGap() {
        openForLong()
        open(until = 200_000)
        assertTrue(isOpen() == (true to true))
        now = 150_000
        assertTrue(isOpen() == (true to true))
    }

    @Test
    fun soundAndPictureAreTwoThings() {
        openForLong()
        open(sound = false)
        assertTrue(isOpen() == (false to true))
        open(picture = false)
        now += OLD_SOUND
        assertTrue(isOpen() == (true to false))
    }

    @Test
    fun itIsForOneCallOnly() {
        openForLong()
        assertTrue(isOpen(TWO) == (false to false))
        open(call = TWO)
        now += OLD_SOUND
        assertTrue("the first one has the sound, and the order is for the second", isOpen() == (false to false))
        assertTrue(isOpen(TWO) == (false to false))
    }

    @Test
    fun onHoldNothingLeavesWhateverTheOrderSays() {
        openForLong()
        gate.take()
        assertTrue(isOpen() == (false to false))
        open(until = 200_000)
        now += OLD_SOUND
        assertTrue("an order that was given a moment before the hold", isOpen() == (false to false))
    }

    @Test
    fun shutForACallStaysShut() {
        openForLong()
        gate.shut(TWO)
        assertTrue("the end of another call changes nothing", isOpen() == (true to true))
        gate.shut(ONE)
        assertTrue(isOpen() == (false to false))
        gate.give(ONE)
        now += OLD_SOUND
        assertTrue(isOpen() == (false to false))
    }

    @Test
    fun whatWasSaidWhileMutedStaysInside() {
        openForLong()
        open(sound = false)
        now += 5_000
        open()
        assertFalse("the last word may still be on its way through the phone", gate.letsSound(ONE))
        now += OLD_SOUND - 1
        assertFalse(gate.letsSound(ONE))
        now += 1
        assertTrue(gate.letsSound(ONE))
    }
}

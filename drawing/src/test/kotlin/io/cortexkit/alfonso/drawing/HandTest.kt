package io.cortexkit.alfonso.drawing

import org.junit.Assert.assertEquals
import org.junit.Test

/** What the fingers mean. */
class HandTest {
    private val heard = ArrayList<String>()
    private val means = object : Means {
        override fun begins(x: Float, y: Float) = say("begins $x $y")
        override fun goesOn(x: Float, y: Float) = say("to $x $y")
        override fun ends() = say("ends")
        override fun drops() = say("drops")
        override fun moves(byX: Float, byY: Float, larger: Float, aroundX: Float, aroundY: Float) = say("moves $byX $byY × $larger around $aroundX $aroundY")
        override fun rests() = say("rests")
        private fun say(what: String) {
            heard += what
        }
    }
    private val hand = Hand(still = 20f, draws = true, means)

    private fun said() = heard.joinToString().also { heard.clear() }
    private fun at(vararg places: Pair<Int, Pair<Float, Float>>) = hand.moved(places.toMap()::get)

    @Test
    fun `one finger draws`() {
        hand.down(0, 10f, 10f, 0, isPen = false)
        hand.drew(0, 11f, 12f)
        hand.drew(0, 11f, 12f)
        hand.drew(0, 90f, 12f)
        hand.up(0)
        assertEquals("begins 10.0 10.0, to 11.0 12.0, to 90.0 12.0, ends", said())
    }

    @Test
    fun `a pinch leaves nothing`() {
        hand.down(0, 100f, 100f, 0, isPen = false)
        hand.drew(0, 140f, 100f)
        hand.down(1, 200f, 100f, 99, isPen = false)
        assertEquals("begins 100.0 100.0, to 140.0 100.0, drops", said())
        at(0 to (130f to 100f), 1 to (250f to 100f))
        assertEquals("moves 20.0 0.0 × 2.0 around 190.0 100.0", said())
        hand.up(1)
        hand.drew(0, 500f, 500f)
        at(0 to (140f to 100f))
        assertEquals("the finger that stays moves it, and never draws", "moves 10.0 0.0 × 1.0 around 140.0 100.0", said())
        hand.up(0)
        assertEquals("rests", said())
    }

    @Test
    fun `two fingers that come slowly are a pinch, too, as long as the first one stood still`() {
        hand.down(0, 100f, 100f, 0, isPen = false)
        hand.drew(0, 110f, 100f)
        hand.down(1, 200f, 100f, 900, isPen = false)
        assertEquals("begins 100.0 100.0, to 110.0 100.0, drops", said())
    }

    @Test
    fun `a second finger doesn't end a line`() {
        hand.down(0, 100f, 100f, 0, isPen = false)
        hand.drew(0, 200f, 100f)
        hand.down(1, 300f, 300f, 101, isPen = false)
        hand.drew(0, 210f, 100f)
        at(0 to (210f to 100f), 1 to (400f to 400f))
        hand.up(1)
        hand.drew(0, 220f, 100f)
        hand.up(0)
        assertEquals("begins 100.0 100.0, to 200.0 100.0, to 210.0 100.0, to 220.0 100.0, ends", said())
    }

    @Test
    fun `beside the pen a hand is nothing, and once it was there fingers only move`() {
        // The hand lies down first and has already begun a line.
        hand.down(0, 500f, 900f, 0, isPen = false)
        hand.drew(0, 530f, 900f)
        hand.down(1, 100f, 100f, 300, isPen = true)
        assertEquals("begins 500.0 900.0, to 530.0 900.0, drops, begins 100.0 100.0", said())
        hand.drew(1, 150f, 100f)
        hand.down(2, 600f, 950f, 320, isPen = false)
        at(0 to (900f to 900f), 1 to (150f to 100f), 2 to (300f to 300f))
        hand.up(1)
        at(0 to (900f to 100f), 2 to (300f to 700f))
        hand.up(0)
        hand.up(2)
        assertEquals("to 150.0 100.0, ends", said())

        hand.down(0, 100f, 100f, 2_000, isPen = false)
        at(0 to (110f to 100f))
        assertEquals("it stands still", "", said())
        at(0 to (130f to 100f))
        at(0 to (140f to 105f))
        hand.up(0)
        assertEquals("moves 10.0 5.0 × 1.0 around 140.0 105.0, rests", said())
    }

    @Test
    fun `the pen ends what a finger moves`() {
        hand.down(0, 0f, 0f, 0, isPen = true)
        hand.up(0)
        hand.down(0, 100f, 100f, 100, isPen = false)
        hand.down(1, 200f, 100f, 110, isPen = false)
        said()
        hand.down(2, 50f, 50f, 200, isPen = true)
        at(0 to (0f to 0f), 1 to (900f to 900f), 2 to (50f to 50f))
        assertEquals("rests, begins 50.0 50.0", said())
    }

    @Test
    fun `what Android takes back leaves nothing`() {
        hand.down(0, 0f, 0f, 0, isPen = false)
        hand.drew(0, 90f, 0f)
        hand.up(0, isTakenBack = true)
        hand.down(0, 0f, 0f, 500, isPen = false)
        hand.lost()
        hand.up(0)
        assertEquals("begins 0.0 0.0, to 90.0 0.0, drops, begins 0.0 0.0, drops", said())
    }

    @Test
    fun `where a photo is only looked at nothing is drawn`() {
        val looks = Hand(still = 20f, draws = false, means)
        looks.down(0, 0f, 0f, 0, isPen = true)
        looks.drew(0, 100f, 0f)
        looks.moved { 100f to 0f }
        looks.moved { 105f to 0f }
        looks.up(0)
        assertEquals("moves 5.0 0.0 × 1.0 around 105.0 0.0, rests", said())
    }
}

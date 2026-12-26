package io.cortexkit.alfonso.voice

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** Points are two pixels wide here. The button has 40 points on each side, and a touch is a hold after 400 ms. */
class HoldTest {
    private var isAllowed = true
    private val hold = Hold(density = 2f, holdAfter = 400) { isAllowed }

    private fun down(now: Long) = hold.down(80, 80, now)

    /** Holds the button at 1,000 and records since 1,400. */
    private fun begin() {
        assertNull(down(1_000))
        assertEquals(1_400L, hold.wakeAt)
        assertEquals(HoldSays.Begin, hold.tick(1_400))
        assertEquals(recording(), hold.state)
    }

    private fun recording(letGoCancels: Boolean = false) = HoldState.Recording(1_400, letGoCancels, hasButtons = false)

    @Test
    fun aShortTouchIsATap() {
        down(1_000)
        assertNull(hold.tick(1_399))
        assertEquals(HoldState.Touched, hold.state)
        assertEquals(HoldSays.Tap, hold.up(10f, 10f, 1_399))
        assertEquals(HoldState.Idle, hold.state)
        assertNull(hold.wakeAt)
    }

    @Test
    fun letGoOnTheButton() {
        begin()
        assertNull(hold.move(50f, 60f, 2_000))
        assertEquals(HoldSays.LetGo, hold.up(50f, 60f, 3_000))
        assertEquals(HoldState.Idle, hold.state)
        assertNull("once", hold.up(50f, 60f, 3_001))
    }

    @Test
    fun theFingerHas44PointsOnEachSide() {
        begin()
        val inside = listOf(-88f to 40f, 168f to 40f, 40f to -88f, 40f to 168f)
        val outside = listOf(-89f to 40f, 169f to 40f, 40f to -89f, 40f to 169f)
        for ((x, y) in inside) {
            hold.move(x, y, 2_000)
            assertEquals("$x, $y", recording(), hold.state)
        }
        for ((x, y) in outside) {
            hold.move(x, y, 2_000)
            assertEquals("$x, $y", recording(letGoCancels = true), hold.state)
        }
    }

    @Test
    fun releaseToCancelAndTheWayBack() {
        begin()
        hold.move(400f, 0f, 2_000)
        hold.move(0f, 0f, 2_100)
        assertEquals(recording(), hold.state)
        assertEquals("the last place counts", HoldSays.Discard, hold.up(400f, 0f, 2_200))
        assertEquals(HoldState.Idle, hold.state)
    }

    @Test
    fun lessThanHalfASecondIsNothing() {
        begin()
        assertEquals(HoldSays.TooShort, hold.up(0f, 0f, 1_899))
        begin()
        assertEquals(HoldSays.LetGo, hold.up(0f, 0f, 1_900))
        begin()
        assertEquals(HoldSays.TooShort, hold.takenAway(1_899))
    }

    @Test
    fun tenMinutesOnTheButtonAreLikeLettingGo() {
        begin()
        assertEquals(601_400L, hold.wakeAt)
        assertNull(hold.tick(601_399))
        assertEquals(HoldSays.LetGo, hold.tick(601_400))
        assertEquals(HoldState.Idle, hold.state)
        // The finger is still there.
        assertNull(hold.move(400f, 0f, 601_500))
        assertNull(hold.up(400f, 0f, 601_600))
    }

    /** Nobody has decided to throw ten minutes away. */
    @Test
    fun tenMinutesWithTheFingerAwayThrowNothingAway() {
        begin()
        hold.move(400f, 0f, 2_000)
        assertEquals(HoldSays.TimeIsUp, hold.tick(601_400))
        assertNull(hold.up(400f, 0f, 601_500))

        begin()
        hold.move(400f, 0f, 2_000)
        assertEquals("the recorder was faster", HoldSays.TimeIsUp, hold.timeIsUp())
        assertNull(hold.timeIsUp())
        begin()
        assertEquals(HoldSays.LetGo, hold.timeIsUp())

        begin()
        assertEquals("no tick came, and the finger goes up away from it", HoldSays.TimeIsUp, hold.up(400f, 0f, 601_400))
    }

    @Test
    fun aTouchThatIsTakenAwayEndsAndKeeps() {
        begin()
        hold.move(400f, 0f, 2_000)
        assertEquals(HoldSays.CutOff, hold.takenAway(3_000))
        assertEquals(HoldState.Idle, hold.state)

        down(5_000)
        assertNull("nothing had begun", hold.takenAway(5_100))
        assertNull(hold.up(0f, 0f, 5_200))

        begin()
        assertEquals("the end of the last touch was never told", HoldSays.CutOff, down(3_000))
    }

    @Test
    fun aFingerThatSlipsAwayBeforeTheHoldMeansNothing() {
        down(1_000)
        assertNull(hold.move(400f, 0f, 1_100))
        assertNull(hold.wakeAt)
        assertNull(hold.move(0f, 0f, 1_500))
        assertNull(hold.up(0f, 0f, 1_600))
    }

    @Test
    fun aBusyMainThreadMakesNoTapOutOfAHold() {
        down(1_000)
        assertNull(hold.up(0f, 0f, 1_400))
        assertEquals(HoldState.Idle, hold.state)

        down(2_000)
        assertEquals("the move comes before the tick", HoldSays.Begin, hold.move(0f, 0f, 2_450))
        assertEquals(HoldState.Recording(2_450, letGoCancels = false, hasButtons = false), hold.state)
        assertNull(hold.tick(2_460))
    }

    @Test
    fun theFirstHoldOnlyAsks() {
        isAllowed = false
        down(1_000)
        assertEquals(HoldSays.AskForMicrophone, hold.tick(1_400))
        assertEquals(HoldState.Idle, hold.state)
        isAllowed = true
        assertNull("the same touch doesn't record afterwards", hold.move(0f, 0f, 2_000))
        assertNull(hold.up(0f, 0f, 3_000))
        begin()
    }

    @Test
    fun whoCannotHoldHasButtons() {
        assertEquals(HoldSays.Begin, hold.startWithoutHolding(1_000))
        assertEquals(HoldState.Recording(1_000, letGoCancels = false, hasButtons = true), hold.state)
        assertNull("it runs already", hold.startWithoutHolding(1_100))
        // Touches of the button mean nothing meanwhile.
        assertNull(down(2_000))
        assertNull(hold.move(400f, 0f, 2_100))
        assertNull(hold.up(400f, 0f, 2_200))
        assertNull(hold.takenAway(2_300))
        assertEquals(HoldSays.LetGo, hold.stop(3_000))
        assertNull(hold.stop(3_001))

        hold.startWithoutHolding(5_000)
        assertEquals(HoldSays.Discard, hold.cancel())
        hold.startWithoutHolding(6_000)
        assertEquals(HoldSays.TooShort, hold.stop(6_499))
        hold.startWithoutHolding(7_000)
        assertEquals(HoldSays.LetGo, hold.tick(607_000))
        isAllowed = false
        assertEquals(HoldSays.AskForMicrophone, hold.startWithoutHolding(700_000))
    }

    @Test
    fun theButtonsBelongOnlyToARecordingWithoutAHold() {
        begin()
        assertNull(hold.stop(3_000))
        assertNull(hold.cancel())
        assertEquals(recording(), hold.state)
    }

    @Test
    fun afterAnEndFromOutsideTheFingerMeansNothing() {
        begin()
        hold.ended()
        assertEquals(HoldState.Idle, hold.state)
        assertNull(hold.move(0f, 0f, 3_000))
        assertNull(hold.up(0f, 0f, 4_000))
        begin()
    }
}

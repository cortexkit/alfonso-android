package io.cortexkit.alfonso.home

import android.graphics.Canvas
import androidx.core.graphics.createBitmap
import java.lang.management.ManagementFactory
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.GraphicsMode

/** How the dock moves, without a screen around it. One pixel is one dp here, so a creature has 48 of them. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class DockTest {
    private val heard = ArrayList<String>()
    private val hears = object : DockHears {
        override fun inMiddle(at: Int, isByHand: Boolean) {
            heard += if (isByHand) "passes $at" else "goes to $at"
        }
        override fun rests(at: Int) {
            heard += "rests $at"
        }
        override fun touched(isOn: Boolean) = Unit
        override fun looksDifferent() = Unit
        override fun moves() = Unit
    }
    private val look = DockLook(1f, -1, 0xffc96d12.toInt(), 0xffc24538.toInt(), -1, true, null, 10f)

    private fun creatures(ids: List<Any>, number: String? = "2") = Array(ids.size) { DockCreature(ids[it], createBitmap(96, 90), 0, number, false, null, false) }
    private fun dock(count: Int, first: Int = 0, hears: DockHears = this.hears) = Dock(look, hears).apply {
        resize(360)
        show(creatures(List(count) { it }), first)
    }

    /** Lets it move to its end, 60 times in a second, and says how many frames that took. */
    private fun Dock.moves(): Int {
        var frames = 0
        while (frame(frames * 16_666_667L)) frames++
        return frames
    }

    private fun Dock.drags(by: Float, steps: Int = 10, each: Long = 16, waits: Long = 0) {
        val from = if (by < 0) 300f else 60f
        down(from, 0)
        for (at in 1..steps) move(from + by * at / steps, at * each)
        up(from + by, steps * each + waits)
    }

    @Test
    fun `a drag that is let go rests on the nearest one`() {
        val dock = dock(7, 3)
        dock.drags(-6f - 48 * 1.4f, waits = 100)
        assertEquals(4.4f, dock.place, 0.01f)
        dock.moves()
        assertEquals(4f, dock.place, 0f)
        assertEquals(listOf("passes 4", "rests 4"), heard)
    }

    @Test
    fun `a throw goes as far as it carries, passes each one on its way, and rests on one`() {
        val dock = dock(40)
        dock.drags(-120f, steps = 6)
        dock.moves()
        assertEquals(dock.middle.toFloat(), dock.place, 0f)
        assertTrue("${dock.middle}", dock.middle in 8..20)
        assertEquals((1..dock.middle).map { "passes $it" } + "rests ${dock.middle}", heard)
    }

    @Test
    fun `a slow finger throws nothing`() {
        val dock = dock(7, 3)
        dock.drags(-20f, steps = 10, each = 20)
        dock.moves()
        assertEquals(3, dock.middle)
    }

    @Test
    fun `it stops at both ends`() {
        val dock = dock(5)
        dock.drags(200f, steps = 3)
        dock.moves()
        assertEquals(0f, dock.place, 0f)
        dock.drags(-280f, steps = 2)
        dock.moves()
        assertEquals(4f, dock.place, 0f)
    }

    @Test
    fun `one alone comes back, and an empty dock takes a finger, too`() {
        dock(1).apply {
            drags(-90f)
            moves()
            assertEquals(0f, place, 0f)
        }
        dock(0).apply {
            drags(-90f)
            assertFalse(frame(0))
        }
    }

    @Test
    fun `a tap goes there without the ones between`() {
        val dock = dock(7, 3)
        dock.down(180f + 48 * 2, 0)
        dock.up(180f + 48 * 2, 60)
        assertEquals(listOf("goes to 5"), heard)
        dock.moves()
        assertEquals(listOf("goes to 5", "rests 5"), heard)
        assertEquals(5f, dock.place, 0f)
    }

    @Test
    fun `a finger that stops a throw doesn't choose what is below it`() {
        val dock = dock(40)
        dock.drags(-120f, steps = 6)
        repeat(5) { dock.frame(it * 16_666_667L) }
        val near = Math.round(dock.place)
        dock.down(320f, 500)
        dock.up(320f, 540)
        dock.moves()
        assertEquals(near, dock.middle)
    }

    @Test
    fun `without animations it's there at once`() {
        val dock = dock(7, 3)
        dock.isStill = true
        dock.goTo(6)
        assertEquals(6f, dock.place, 0f)
        assertEquals(listOf("goes to 6", "rests 6"), heard)
    }

    @Test
    fun `another order waits until it rests, and the one in the middle stays there`() {
        val dock = dock(7, 3)
        dock.down(180f, 0)
        dock.move(120f, 10)
        dock.show(creatures(listOf(9, 4, 3, 0, 1)))
        assertEquals(4, dock.idAt(4))
        dock.up(120f, 200)
        dock.moves()
        assertEquals(1, dock.middle)
        assertEquals(4, dock.idAt(1))
        // Who is gone leaves the first one there.
        dock.show(creatures(listOf(9, 3)))
        assertEquals(0, dock.middle)
    }

    /** Holds an object, so that Java can't leave out making it. */
    @Volatile private var kept: Any? = null

    @Test
    fun `it makes no objects while it moves`() {
        // Without a list that writes down what it hears.
        val dock = dock(40, 5, Silent)
        val canvas = Canvas(createBitmap(360, 100))
        val counts = ManagementFactory.getThreadMXBean() as com.sun.management.ThreadMXBean
        val me = Thread.currentThread().threadId()
        // Java itself makes some objects now and then, when it loads a class or compiles a function. What the dock makes in each frame is there in
        // every round, so the round with the fewest has all of it and nothing else.
        fun made(does: () -> Unit): Long = (1..8).minOf {
            val before = counts.getThreadAllocatedBytes(me)
            does()
            counts.getThreadAllocatedBytes(me) - before
        }
        val counting = made {}
        assertTrue("one object for each frame is noticed", made { repeat(100) { kept = Any() } } >= counting + 1_600)
        var time = 0L
        val moving = made {
            repeat(50) { round ->
                val way = if (round % 2 == 0) -4f else 4f
                dock.down(180f, time)
                for (at in 1..30) dock.move(180f + way * at, time + at * 4)
                dock.up(180f + way * 30, time + 121)
                time += 1_000
                var frame = time * 1_000_000
                while (dock.frame(frame)) frame += 16_666_667
            }
        }
        assertEquals("moving", counting, moving)
        // Robolectric itself may make objects when Android's own functions are called, so those are counted for the same number of calls alone.
        val paint = android.graphics.Paint()
        val area = android.graphics.RectF(0f, 0f, 44f, 44f)
        val picture = createBitmap(96, 90)
        val androids = made { repeat(100) { repeat(40) { canvas.drawBitmap(picture, null, area, paint) } } }
        val drawing = made { repeat(100) { dock.draw(canvas) } }
        assertTrue("drawing makes $drawing bytes in 100 frames, Android's own calls $androids", drawing <= androids + counting)
    }
}

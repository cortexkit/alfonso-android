package io.cortexkit.alfonso.viewer.pdf

import java.util.Random
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

private const val MEGABYTE = 1024 * 1024
private const val ROOM = 24 * MEGABYTE - BYTES_ON_THE_WAY

class PiecesTest {
    /** A view with its pictures. Drawing takes no time here, so [settle] draws until nothing is missing. */
    private class World(val width: Int, val height: Int, count: Int, ratio: Float = 1.415f) {
        val layout = PdfLayout(count, 32f, PdfPlace()).apply {
            resize(this@World.width, this@World.height)
            measured(0, IntArray(2 * count) { if (it % 2 == 0) 1000 else (1000 * ratio).toInt() })
        }
        val sizes = Sizes(width, height, ROOM)
        val base = sizes.base
        var sharp = 0
        val drawn = ArrayList<Piece>()
        val released = ArrayList<Piece>()
        val shelf = Shelf<Piece>({ ROOM }, released::add)
        var most = 0

        fun plan() = plan(layout, sizes, sharp)
        fun cut(piece: Piece) = sizes.cut(piece.pageWidth, layout.ratio(piece.page))

        fun step(): Boolean {
            val next = shelf.next(plan(), ::cut) ?: return false
            drawn += next
            shelf.add(next, cut(next), next)
            most = maxOf(most, shelf.bytes)
            assertTrue("${shelf.bytes} bytes", shelf.bytes <= ROOM)
            return true
        }

        fun settle() {
            var steps = 0
            while (step()) assertTrue("it comes to an end", steps++ < 1000)
        }

        fun zoom(to: Float) {
            layout.zoomTo(to, width / 2f, height / 2f)
            sharp = sizes.sharp(layout.zoom)
        }
    }

    private val screens = listOf(720 to 1640, 1640 to 720, 1080 to 2400, 2400 to 1080, 1440 to 3200, 1600 to 2560, 480 to 800)

    @Test
    fun thePiecesCoverThePageWithoutAGapAndFitTheSharedMemory() {
        for (width in listOf(1, 333, 720, 1080, 2560, 5 * 1440)) for (ratio in listOf(0.0001f, 0.7f, 1.414f, 950f)) for (most in listOf(width, maxOf(1, width / 7))) {
            val cut = Cut(width, ratio, most, most)
            assertEquals(width, (0 until cut.columns).sumOf(cut::width))
            assertEquals(cut.pageHeight, cut.top(cut.rows))
            for (row in listOf(0, cut.rows / 2, cut.rows - 1)) for (column in 0 until cut.columns) {
                assertTrue(cut.width(column) > 0 && cut.height(row) > 0)
                assertTrue(cut.width(column) * cut.height(row) <= MOST_POINTS)
            }
        }
    }

    @Test
    fun onAPhoneWith720PointsAPageIsOnePicture() {
        val sizes = Sizes(720, 1640, ROOM)
        assertEquals("nothing is coarser", 720 to 3 * 720, sizes.base to sizes.sharp(3f))
        val cut = sizes.cut(720, 1.415f)
        assertEquals(1 to 1, cut.columns to cut.rows)
    }

    @Test
    fun threeHundredPagesFromOneEndToTheOther() {
        val world = World(720, 1640, 300)
        world.settle()
        while (world.layout.canMoveUpOrDown(1)) {
            world.layout.moveBy(0f, 97f)
            world.settle()
            val far = world.shelf.held.map { it.piece.page }.filter { it !in world.layout.firstVisible - 1..world.layout.lastVisible + 1 }
            assertEquals("nothing of a page that is far away", emptyList<Int>(), far)
            assertTrue("the visible ones are there", world.plan().visible.all { it in world.shelf })
        }
        assertEquals("each page once", (0 until 300).toList(), world.drawn.map { it.page })
        assertEquals("all others were let go", 300 - world.shelf.held.size, world.released.size)
    }

    @Test
    fun everythingVisibleFitsOnEveryScreen() {
        val random = Random(1)
        for ((width, height) in screens) {
            val world = World(width, height, 40)
            repeat(300) {
                when (random.nextInt(5)) {
                    0 -> world.zoom(1 + 4 * random.nextFloat())
                    1 -> world.zoom(1f)
                    else -> world.layout.moveBy(random.nextInt(2 * width) - width.toFloat(), random.nextInt(4 * height) - 2f * height)
                }
                // Sometimes the person goes on before everything is drawn.
                if (random.nextBoolean()) repeat(random.nextInt(4)) { world.step() } else {
                    world.settle()
                    val missing = world.plan().visible.count { it !in world.shelf }
                    assertEquals("$width × $height, enlarged ${world.layout.zoom}", 0, missing)
                }
            }
        }
    }

    @Test
    fun goingBackALittleDrawsNothingAgain() {
        val world = World(720, 1640, 20)
        world.zoom(3f)
        world.layout.moveBy(0f, 5_000f)
        world.settle()
        world.layout.moveBy(0f, 200f)
        world.settle()
        val drawn = world.drawn.size
        repeat(10) {
            world.layout.moveBy(0f, -200f)
            world.settle()
            world.layout.moveBy(0f, 200f)
            world.settle()
        }
        assertEquals(drawn, world.drawn.size)
        assertEquals("none twice", world.drawn.size, world.drawn.toSet().size)
    }

    @Test
    fun thePictureOfTheSizeBeforeStaysUntilTheSharpOnesAreThere() {
        val world = World(720, 1640, 5)
        world.settle()
        world.zoom(2f)
        val visible = world.layout.firstVisible..world.layout.lastVisible
        while (world.plan().visible.any { it !in world.shelf }) {
            for (page in visible) assertTrue(world.shelf.held.any { it.piece.page == page && it.piece.pageWidth == world.base })
            assertTrue(world.step())
        }
        world.settle()
        world.zoom(4f)
        val before = world.shelf.held.count { it.piece.pageWidth == 1440 }
        assertTrue(before > 0)
        world.step()
        assertTrue("most of them still stand in", world.shelf.held.count { it.piece.pageWidth == 1440 } > before / 2)
        world.settle()
        assertEquals("then they go", 0, world.shelf.held.count { it.piece.pageWidth == 1440 })
    }

    @Test
    fun aPageAsLongAsAStreetIsDrawnOnlyWhereItIsSeen() {
        val world = World(720, 1640, 3, ratio = 952.8f)
        world.settle()
        assertTrue("${world.drawn.size} pieces", world.drawn.size in 2..6)
        world.layout.moveBy(0f, 300_000f)
        world.settle()
        assertTrue(world.plan().visible.all { it in world.shelf })
        world.zoom(5f)
        world.settle()
        assertTrue(world.plan().visible.all { it in world.shelf })
    }

    @Test
    fun anUnmeasuredPageIsMeasuredBeforeItIsDrawn() {
        val layout = PdfLayout(10, 32f, PdfPlace(4)).apply { resize(720, 1640) }
        val sizes = Sizes(720, 1640, ROOM)
        val plan = plan(layout, sizes, 0)
        assertEquals(4, plan.unmeasured)
        assertEquals(emptyList<Piece>(), plan.visible)
        layout.measured(4, intArrayOf(0, 0, 595, 842))
        assertEquals("nothing is drawn of one that can't be read", listOf(5), plan(layout, sizes, 0).visible.map { it.page })
    }

    @Test
    fun lessMemoryIsLetGoAtOnce() {
        var most = ROOM
        val world = World(720, 1640, 10)
        val shelf = Shelf<Piece>({ most }, {})
        world.layout.moveBy(0f, 3_000f)
        while (true) shelf.next(world.plan(), world::cut)?.let { shelf.add(it, world.cut(it), it) } ?: break
        assertTrue(shelf.bytes > 12 * MEGABYTE)
        most = 10 * MEGABYTE
        assertNull(shelf.next(world.plan(), world::cut))
        assertTrue(shelf.bytes <= most)
        assertTrue(world.plan().visible.first() in shelf)
    }
}

package io.cortexkit.alfonso.drawing

import java.util.Random
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** The rules, without anything of Android. */
class RulesTest {
    private val paper = Paper(3_000, 4_000)

    /** Each letter half as wide as it's high, in one line. */
    private val letters = Letters { it.text.length * it.width.letters / 2 to it.width.letters }

    // ---- Undo ----

    @Test
    fun `undo and redo go back and forth over every tool`() {
        val random = Random(259)
        repeat(50) {
            // What lay on the board after each step, written down beside it.
            val before = arrayListOf(emptyList<Mark>())
            var at = 0
            var drawing = Drawing()
            repeat(60) {
                val texts = drawing.slots.indices.filter { drawing.slots[it] is Mark.Writing }
                when {
                    random.nextInt(3) == 0 -> {
                        assertEquals(at > 0, drawing.canUndo)
                        drawing = drawing.undo()
                        at = maxOf(0, at - 1)
                    }
                    random.nextInt(3) == 0 -> {
                        assertEquals(at < before.size - 1, drawing.canRedo)
                        drawing = drawing.redo()
                        at = minOf(before.size - 1, at + 1)
                    }
                    else -> {
                        while (before.size > at + 1) before.removeAt(before.size - 1)
                        if (texts.isNotEmpty() && random.nextBoolean()) {
                            val slot = texts[random.nextInt(texts.size)]
                            val old = drawing.slots[slot] as Mark.Writing
                            val place = before[at].indexOfFirst { it === old }
                            val new = if (random.nextInt(4) == 0) null else old.copy(text = "text ${random.nextInt()}")
                            drawing = drawing.change(slot, new)
                            before += before[at].toMutableList().also { if (new == null) it.removeAt(place) else it[place] = new }
                        } else {
                            val mark = random.mark()
                            drawing = drawing.add(mark)
                            before += before[at] + mark
                        }
                        at++
                    }
                }
                assertEquals(before[at], drawing.marks)
            }
        }
    }

    @Test
    fun `the same text again is no step`() {
        val text = Mark.Writing(Ink.Red, Width.Thin, Spot(0, 0), ONE, "here")
        val drawing = Drawing().add(text)
        assertTrue(drawing === drawing.change(0, text.copy()))
    }

    // ---- What is there ----

    @Test
    fun `a line beside the photo is nothing`() {
        val beside = Mark.Arrow(Ink.Red, Width.Thin, Spot(-9_000, 0), Spot(-2_000, 500))
        assertFalse(Drawing().isAnything(paper, letters))
        assertFalse(Drawing().add(beside).isAnything(paper, letters))
        assertTrue(Drawing().add(beside.copy(to = Spot(2_000, 500))).isAnything(paper, letters))
        assertFalse(Drawing().add(beside.copy(to = Spot(2_000, 500))).undo().isAnything(paper, letters))
    }

    @Test
    fun `a finger finds the upper one of two texts, and none below a cover`() {
        val low = Mark.Writing(Ink.Red, Width.Medium, Spot(1_000, 1_000), ONE, "lower")
        val high = low.copy(at = Spot(3_000, 1_000), text = "upper")
        val drawing = Drawing().add(low).add(high)
        assertEquals(1, drawing.textAt(Spot(3_100, 1_500), 0f, letters))
        assertEquals(0, drawing.textAt(Spot(1_100, 1_500), 0f, letters))
        assertNull(drawing.textAt(Spot(1_100, 20_000), 0f, letters))
        assertEquals("a little beside it", 0, drawing.textAt(Spot(900, 1_500), 200f, letters))
        val box = Mark.Box(Ink.Black, Width.Medium, Spot(5_000, 5_000), Spot(500, 500), isCover = true)
        assertNull(drawing.add(box).textAt(Spot(1_100, 1_500), 0f, letters))
        assertEquals(0, drawing.add(box.copy(isCover = false)).textAt(Spot(1_100, 1_500), 0f, letters))
    }

    @Test
    fun `the head of an arrow grows with its line, and never beyond half of the arrow`() {
        fun head(width: Width, length: Int) = Mark.Arrow(Ink.Red, width, Spot(0, 0), Spot(length, 0)).let { it.head.first.to(it.to) }
        assertEquals(4.8f * Width.Thin.line, head(Width.Thin, ONE), 2f)
        assertEquals(4.8f * Width.Thick.line, head(Width.Thick, ONE), 2f)
        assertEquals(500f, head(Width.Thick, 1_000), 2f)
    }

    @Test
    fun `a smooth line goes through the middles, and it's the same one in one go and point by point`() {
        val x = intArrayOf(0, 100, 200, 260, 90)
        val y = intArrayOf(0, 0, 80, 300, 310)
        fun way(steps: List<Int>): List<String> {
            val said = ArrayList<String>()
            val way = object : Way {
                override fun begins(x: Float, y: Float) = say("begins $x $y")
                override fun straight(x: Float, y: Float) = say("straight $x $y")
                override fun bends(overX: Float, overY: Float, x: Float, y: Float) = say("over $overX $overY to $x $y")
                private fun say(what: String) {
                    said += what
                }
            }
            var from = 0
            for (to in steps) {
                way.follows(from, to, { x[it].toFloat() }, { y[it].toFloat() })
                from = to
            }
            return said
        }
        val all = way(listOf(5))
        assertEquals(listOf("begins 0.0 0.0", "straight 50.0 0.0", "over 100.0 0.0 to 150.0 40.0"), all.take(3))
        assertEquals(all, way(listOf(1, 2, 3, 4, 5)))
        assertEquals(all, way(listOf(2, 5)))
    }

    // ---- What is saved ----

    @Test
    fun `what was saved comes back exactly`() {
        val random = Random(7)
        repeat(50) {
            var drawing = Drawing()
            repeat(20) { drawing = drawing.add(random.mark()) }
            val slot = drawing.slots.indexOfFirst { it is Mark.Writing }
            if (slot >= 0) drawing = drawing.change(slot, (drawing.slots[slot] as Mark.Writing).copy(text = "”größer” 🦊\nand more")).change(slot, null)
            repeat(random.nextInt(4)) { drawing = drawing.undo() }
            val saved = Saved(paper, drawing, Unfinished(null, Spot(-5, 70_000), 1_234, "half a wo"))
            val bytes = saved.written()
            assertTrue("${bytes.size} bytes, and it was thought ${Saved.size(drawing)}", bytes.size <= Saved.size(drawing) + 100)
            val read = Saved.read(bytes)!!
            assertEquals(paper, read.paper)
            assertEquals(drawing.marks, read.drawing.marks)
            assertEquals(drawing.steps, read.drawing.steps)
            assertEquals(drawing.done, read.drawing.done)
            assertEquals(saved.unfinished, read.unfinished)
            assertNull("the end is missing", Saved.read(bytes.copyOf(bytes.size - 3)))
        }
        assertNull(Saved.read(ByteArray(0)))
        assertNull(Saved.read(byteArrayOf(9, 9, 9)))
        assertNull(Saved.read(Saved(null, Drawing(), null).written())!!.paper)
    }

    @Test
    fun `the tools are remembered, and one that this version doesn't know is forgotten`() {
        val all = Tool.entries.map { Chosen(it, Ink.Amber, Width.Thick, isCover = it == Tool.Box) }
        assertEquals(all, all.map { chosen(it.written()) })
        assertNotNull(chosen("Pen Red Medium false"))
        for (wrong in listOf(null, "", "Pen", "Brush Red Medium false", "Pen Pink Medium false", "Pen Red Medium maybe")) assertNull(chosen(wrong))
        assertEquals(Chosen(Tool.Pen, Ink.Red, Width.Medium), Chosen.first(isSheet = false))
        assertEquals(Chosen(Tool.Pen, Ink.Black, Width.Medium), Chosen.first(isSheet = true))
    }

    // ---- Where the photo lies ----

    @Test
    fun `a photo is as large as possible between the bars, and stays there`() {
        val frame = Frame(paper, Room(0, 300, 1_080, 2_100))
        assertEquals(1_080f, paper.wide * frame.fit.scale, 1f)
        assertEquals(300f + (1_800 - 1_440) / 2, frame.fit.y, 1f)
        assertEquals("never smaller", frame.fit, frame.moved(frame.fit, 50f, -80f, 0.5f, 500f, 900f))
        assertEquals("nor moved while it's small", frame.fit, frame.moved(frame.fit, 50f, -80f, 1f, 500f, 900f))
        val large = frame.moved(frame.fit, 0f, 0f, 3f, 200f, 1_000f)
        assertEquals("what is below the fingers stays there", frame.fit.spot(200f, 1_000f), large.spot(200f, 1_000f))
        val largest = frame.moved(large, 0f, 0f, 100f, 200f, 1_000f)
        assertEquals(8 * frame.fit.scale, largest.scale, 1e-6f)
        val far = frame.moved(largest, 99_999f, -99_999f, 1f, 0f, 0f)
        assertEquals(0f, far.x, 0.5f)
        assertEquals(2_100f, far.y(paper.high.toFloat()), 2f)
    }

    @Test
    fun `the same part is seen when the phone was turned`() {
        val upright = Frame(paper, Room(0, 300, 1_080, 2_100))
        val view = upright.moved(upright.fit, 0f, 0f, 8f, 700f, 1_500f)
        val aside = Frame(paper, Room(0, 200, 2_300, 900))
        val seen = aside.like(upright, view)
        val before = view.spot(540f, 1_200f)
        val after = seen.spot(1_150f, 550f)
        assertEquals(before.x.toFloat(), after.x.toFloat(), 60f)
        assertEquals(before.y.toFloat(), after.y.toFloat(), 60f)
        assertEquals(aside.fit, aside.like(upright, upright.fit))
    }
}

/** Any of the things that can be drawn, somewhere on a photo. */
internal fun Random.mark(): Mark {
    fun spot() = Spot(nextInt(ONE), nextInt(ONE * 4 / 3))
    val ink = Ink.entries[nextInt(Ink.entries.size)]
    val width = Width.entries[nextInt(Width.entries.size)]
    return when (nextInt(6)) {
        0 -> Mark.Arrow(ink, width, spot(), spot())
        1 -> Mark.Box(ink, width, spot(), spot(), isCover = false)
        2 -> Mark.Box(ink, width, spot(), spot(), isCover = true)
        3 -> Mark.Writing(ink, width, spot(), ONE / 2, "this one ${nextInt(100)}?")
        else -> {
            val points = GrowingPoints()
            var spot = spot()
            repeat(1 + nextInt(60)) {
                points.add(spot)
                spot = Spot(spot.x + nextInt(1_600) - 800, spot.y + nextInt(1_600) - 800)
            }
            Mark.Line(ink, width, nextBoolean(), points.finished())
        }
    }
}

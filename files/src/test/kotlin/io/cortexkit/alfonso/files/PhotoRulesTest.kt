package io.cortexkit.alfonso.files

import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test

class PhotoRulesTest {
    private val both = setOf(JPEG, PNG)
    private val painted = mutableListOf<Int>()
    private val written = mutableListOf<String>()
    private var open = 0

    /** A photo whose files have so many bytes for each thousand points. */
    private inner class Fake(
        override val sides: Sides,
        private val jpeg: Int,
        private val png: Int,
        override val seesThrough: Boolean,
    ) : Painted {
        private var white = false

        init {
            assertEquals("photos in the memory at the same time", 1, ++open)
        }

        override fun write(type: String, mostBytes: Long): Long? {
            if (type == PNG) assertEquals("a PNG keeps what is transparent", false, white)
            if (type == JPEG) assertEquals("a JPEG has white there", seesThrough, white)
            val size = sides.width.toLong() * sides.height / 1000 * (if (type == PNG) png else jpeg)
            return size.takeIf { it <= mostBytes }.also { written += if (it == null) "$type ended" else type }
        }

        override fun layOnWhite() {
            white = true
        }

        override fun close() {
            open--
        }
    }

    private fun make(
        of: Sides = Sides(4000, 3000),
        longest: Int = 2000,
        mostBytes: Long = Long.MAX_VALUE,
        types: Set<String> = both,
        jpeg: Int = 200,
        png: Int = 1500,
        seesThrough: Boolean = false,
        memoryFor: Int = Int.MAX_VALUE,
    ) = makePhoto(longest, mostBytes, types) { side ->
        painted += side
        if (side > memoryFor) throw OutOfMemoryError()
        Fake(of.within(side), jpeg, png, seesThrough)
    }

    @Test
    fun aPhotoBecomesAJpegOfTheAskedSizeInOneGo() {
        assertEquals(Made(JPEG, Sides(2000, 1500)), make())
        assertEquals(listOf(2000), painted)
        assertEquals("the PNG is given up early", listOf(JPEG, "$PNG ended"), written)
    }

    @Test
    fun aPngIsTakenUpToOneAndAHalfTimesTheJpeg() {
        assertEquals(PNG, make(jpeg = 200, png = 300).type)
        assertEquals(JPEG, make(jpeg = 200, png = 301).type)
        assertEquals(PNG, make(jpeg = 200, png = 300, seesThrough = true).type)
        assertEquals(JPEG, make(jpeg = 200, png = 301, seesThrough = true).type)
    }

    @Test
    fun onlyWhatTheChatTakes() {
        assertEquals(JPEG, make(jpeg = 200, png = 100, types = setOf(JPEG)).type)
        assertEquals(PNG, make(types = setOf(PNG)).type)
        assertEquals(PNG, make(types = setOf(PNG), seesThrough = true).type)
        assertEquals(JPEG, make(types = setOf(JPEG), png = 100, seesThrough = true).type)
    }

    @Test
    fun theFileThatFitsIsTaken() {
        // 2000 by 1500 are 3,000 thousand points: a JPEG of 600,000 bytes and a PNG of 840,000.
        assertEquals(JPEG, make(jpeg = 200, png = 280, mostBytes = 700_000).type)
        assertEquals(PNG, make(jpeg = 200, png = 100, mostBytes = 500_000).type)
        assertEquals(listOf(2000, 2000), painted)
    }

    @Test
    fun tooManyBytesMakeItSmallerByAFifthFiveTimesAtMost() {
        // At the full size 600,000 bytes, and each time 0.64 of it.
        assertEquals(Made(JPEG, Sides(1280, 960)), make(mostBytes = 300_000))
        assertEquals(listOf(2000, 1600, 1280), painted)

        painted.clear()
        assertThrows(StillTooLargeException::class.java) { make(mostBytes = 1_000) }
        assertEquals(listOf(2000, 1600, 1280, 1024, 819, 655), painted)
        assertEquals(0, open)
    }

    @Test
    fun withoutEnoughMemoryHalfTheSizeOnce() {
        assertEquals(Made(JPEG, Sides(1000, 750)), make(memoryFor = 1000))
        assertEquals(listOf(2000, 1000), painted)

        painted.clear()
        assertThrows(OutOfMemoryError::class.java) { make(memoryFor = 999) }
        assertEquals(listOf(2000, 1000), painted)
    }

    @Test
    fun theShapeStaysAndNothingGrows() {
        assertEquals(Sides(2560, 1920), Sides(8160, 6120).within(2560))
        assertEquals(Sides(1, 2560), Sides(2, 20_000).within(2560))
        assertEquals(Sides(300, 200), Sides(300, 200).within(2560))
    }

    @Test
    fun aPhoneWithLittleMemoryMakesSmallerPhotos() {
        val gigabyte = 1024L * 1024 * 1024
        assertEquals(2560, longestSide(8000, memory = 2 * gigabyte))
        assertEquals("sold with 3 GB", 2560, longestSide(8000, memory = 29 * gigabyte / 10))
        assertEquals("sold with 4 GB", 4096, longestSide(8000, memory = 35 * gigabyte / 10))
        assertEquals("the chat takes less", 1568, longestSide(1568, memory = 8 * gigabyte))
    }
}

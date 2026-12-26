package io.cortexkit.alfonso.scan

import com.google.zxing.qrcode.decoder.ErrorCorrectionLevel
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.random.Random

class CodeReaderTest {
    private val missed = mutableListOf<String>()

    @After
    fun everyCodeWasFound() = assertTrue("not found:\n${missed.joinToString("\n")}", missed.isEmpty())

    private val sizes = listOf(200, 300, 400, 550, 700, 800)
    private val texts = listOf(USUAL, LONGEST)

    @Test
    fun theMadeUpTextsHaveTheLengthOfRealOnes() {
        assertEquals(221, LONGEST.length)
        assertTrue(USUAL.length in 100..140)
        assertTrue(texts.all { it.matches(Regex("ckpair:1/[A-Za-z0-9_-]+")) })
    }

    @Test
    fun straightInEverySize() = finds("straight") { it }

    // Below 300 points a square of the longest code is hardly three points wide. Any of the following is then too much.

    @Test
    fun softFocus() = finds("soft", sizes.filter { it >= 300 }) { it.blurred(1.0) }

    @Test
    fun grain() = finds("grain", sizes.filter { it >= 300 }) { it.noisy(18.0) }

    @Test
    fun shadow() = finds("shadow") { it.withShadow().noisy(6.0) }

    @Test
    fun turned() {
        for (degrees in listOf(7.0, 90.0, 180.0, 270.0)) {
            finds("turned by $degrees", listOf(200, 300, 450), Lying(0, turned = degrees)) { it.noisy(6.0) }
        }
        for (degrees in listOf(20.0, 45.0, 133.0)) {
            finds("turned by $degrees", listOf(300, 450), Lying(0, turned = degrees)) { it.noisy(6.0) }
        }
    }

    @Test
    fun askew() {
        for (degrees in listOf(0.0, 30.0, 90.0)) {
            finds("a little askew and turned by $degrees", listOf(300, 400, 480), Lying(0, askew = 0.1, turned = degrees)) { it.noisy(6.0) }
        }
        finds("askew", listOf(300, 400, 480), Lying(0, askew = 0.2)) { it.noisy(6.0) }
    }

    @Test
    fun glareInACorner() {
        // In the one corner without a large square. Without one of those three, nobody finds a code. A long text
        // fills more of its code and so has less to spare.
        for ((text, share) in listOf(USUAL to 14.0, LONGEST to 25.0)) for (size in listOf(300, 450, 600)) {
            val corner = size * 2 / 5
            finds("glare", listOf(size), texts = listOf(text)) {
                it.withGlare(it.width / 2 + corner, it.height / 2 + corner, size / share).noisy(6.0)
            }
        }
    }

    @Test
    fun asATerminalPrintsIt() {
        for (gap in listOf(0.0, 0.05, 0.1)) {
            for (safety in listOf(ErrorCorrectionLevel.L, ErrorCorrectionLevel.M)) {
                finds("half blocks with a gap of $gap", listOf(300, 400, 600), safety = safety, gap = gap) { it.noisy(6.0) }
            }
        }
    }

    @Test
    fun nothingIsFoundWhereNoCodeIs() {
        val random = Random(3)
        val pictures = mapOf(
            "an empty wall" to Picture(),
            "a dark room" to Picture(brightness = 4).noisy(3.0),
            "noise" to Picture().change { _, _, _ -> random.nextInt(256) },
            "stripes" to Picture().change { x, _, _ -> if (x / 9 % 2 == 0) 20 else 230 },
            "a chessboard" to Picture().change { x, y, _ -> if ((x / 12 + y / 12) % 2 == 0) 20 else 230 },
            "lines of text" to Picture(brightness = 230).change { x, y, light ->
                if (y / 14 % 2 == 0 && Random(x / 5 * 1000 + y / 5).nextInt(3) == 0) 30 else light
            },
            "half a code" to Picture().draw(codeOf(USUAL), Lying(500)).change { x, _, brightness -> if (x > 640) 110 else brightness },
        )
        for ((what, picture) in pictures) {
            val reader = CodeReader()
            repeat(2) { assertNull(what, reader.read(picture)) }
        }
    }

    /** Within two pictures, because every second one is searched more thoroughly. */
    private fun finds(
        what: String,
        sizes: List<Int> = this.sizes,
        lying: Lying = Lying(0),
        safety: ErrorCorrectionLevel = ErrorCorrectionLevel.M,
        gap: Double = 0.0,
        texts: List<String> = this.texts,
        change: (Picture) -> Picture,
    ) {
        for (text in texts) for (size in sizes) for (lightOnDark in listOf(false, true)) {
            val picture = change(Picture().draw(codeOf(text, safety, gap = gap), lying.copy(size = size, lightOnDark = lightOnDark)))
            val reader = CodeReader()
            val read = List(2) { reader.read(picture) }.filterNotNull().distinct()
            if (read != listOf(text)) missed += "$what: ${text.length} characters at $size points, light on dark: $lightOnDark"
        }
    }
}

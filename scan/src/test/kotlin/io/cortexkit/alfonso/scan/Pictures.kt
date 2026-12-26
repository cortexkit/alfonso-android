package io.cortexkit.alfonso.scan

import com.google.zxing.BarcodeFormat
import com.google.zxing.EncodeHintType
import com.google.zxing.common.BitMatrix
import com.google.zxing.qrcode.QRCodeWriter
import com.google.zxing.qrcode.decoder.ErrorCorrectionLevel
import java.nio.ByteBuffer
import java.util.Base64
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.exp
import kotlin.math.floor
import kotlin.math.hypot
import kotlin.math.roundToInt
import kotlin.math.sin
import kotlin.random.Random

/** The prefix of the codes that a computer shows for a pairing. */
private const val PREFIX = "ckpair:1/"

/**
 * A text with the length and the letters of a real pairing code, filled by a random generator. It is no key of
 * anything. The fixed bytes are version, key, secret, end, and the two lengths; each address takes six more.
 */
internal fun pairingText(nameLength: Int, addresses: Int, seed: Int = 7): String {
    val bytes = Random(seed).nextBytes(1 + 32 + 32 + 4 + 1 + nameLength + 1 + 6 * addresses)
    return PREFIX + Base64.getUrlEncoder().withoutPadding().encodeToString(bytes)
}

/** What most computers will show: a short name and two addresses. */
internal val USUAL = pairingText(nameLength = 10, addresses = 2)

/** The longest one that the format allows: 221 characters. */
internal val LONGEST = pairingText(nameLength = 64, addresses = 4)

/** How a code lies in front of the camera. */
internal data class Lying(
    /** The length of a side in the picture, with the empty margin of four squares that belongs to a code. */
    val size: Int,
    /** In degrees. */
    val turned: Double = 0.0,
    /** How much the far side is smaller than the near one, as a share: 0.1 is about 15 degrees beside, 0.2 about 30. */
    val askew: Double = 0.0,
    val lightOnDark: Boolean = false,
)

/** What the camera of a phone sees: 1280 by 720 points, one byte of brightness each. */
internal class Picture(val width: Int = 1280, val height: Int = 720, brightness: Int = 110) {
    val points = ByteArray(width * height) { brightness.toByte() }

    operator fun get(x: Int, y: Int) = points[y * width + x].toInt() and 0xff
    operator fun set(x: Int, y: Int, brightness: Int) {
        points[y * width + x] = brightness.coerceIn(0, 255).toByte()
    }

    fun change(change: (x: Int, y: Int, brightness: Int) -> Int): Picture {
        for (y in 0 until height) for (x in 0 until width) this[x, y] = change(x, y, this[x, y])
        return this
    }

    /** Draws a code into the middle. Each point is the mean of nine places in it, as it is for a camera. */
    fun draw(code: Modules, lying: Lying): Picture {
        val turn = lying.turned * PI / 180
        val scale = code.width / lying.size.toDouble()
        val reach = (lying.size * 1.2).toInt()
        val dark = if (lying.lightOnDark) 215 else 35
        val light = if (lying.lightOnDark) 35 else 215
        for (y in maxOf(0, height / 2 - reach) until minOf(height, height / 2 + reach)) {
            for (x in maxOf(0, width / 2 - reach) until minOf(width, width / 2 + reach)) {
                var sum = 0
                var inside = 0
                for (part in 0 until 9) {
                    val px = x + (part % 3) / 3.0 + 1 / 6.0 - width / 2.0
                    val py = y + (part / 3) / 3.0 + 1 / 6.0 - height / 2.0
                    // Seen from the side, the points of the far edge lie closer together.
                    val depth = 1 / (1 - lying.askew * px / lying.size)
                    val sx = px * depth
                    val sy = py * depth
                    val cx = (sx * cos(turn) + sy * sin(turn)) * scale + code.width / 2.0
                    val cy = (-sx * sin(turn) + sy * cos(turn)) * scale + code.height / 2.0
                    val isDark = code[floor(cx).toInt(), floor(cy).toInt(), cy - floor(cy)] ?: continue
                    sum += if (isDark) dark else light
                    inside++
                }
                if (inside > 0) this[x, y] = (sum + this[x, y] * (9 - inside)) / 9
            }
        }
        return this
    }

    /** A soft picture, as from a lens that hasn't focused yet. [radius] is the width of the bell curve in points. */
    fun blurred(radius: Double): Picture {
        val reach = (radius * 3).roundToInt()
        val weights = DoubleArray(2 * reach + 1) { exp(-(it - reach) * (it - reach) / (2 * radius * radius)) }
        val sum = weights.sum()
        fun smooth(at: (Int) -> Int) = weights.indices.sumOf { weights[it] * at(it - reach) }.div(sum).roundToInt()
        val before = points.map { it.toInt() and 0xff }.toIntArray()
        change { x, y, _ -> smooth { before[y * width + (x + it).coerceIn(0, width - 1)] } }
        val half = points.map { it.toInt() and 0xff }.toIntArray()
        return change { x, y, _ -> smooth { half[(y + it).coerceIn(0, height - 1) * width + x] } }
    }

    /** The grain of a cheap camera in a dim room. */
    fun noisy(strength: Double, seed: Int = 1): Picture {
        val random = java.util.Random(seed.toLong())
        return change { _, _, brightness -> (brightness + random.nextGaussian() * strength).roundToInt() }
    }

    /** A lamp that shines from the screen, with its middle at this place. */
    fun withGlare(atX: Int, atY: Int, radius: Double): Picture = change { x, y, brightness ->
        val near = exp(-hypot((x - atX).toDouble(), (y - atY).toDouble()).let { it * it } / (2 * radius * radius))
        (brightness + (255 - brightness) * near * 1.2).roundToInt()
    }

    /** Darker towards one side, as a room with one window. */
    fun withShadow(): Picture = change { x, _, brightness -> (brightness * (0.35 + 0.65 * x / width)).roundToInt() }
}

/** The squares of a code with the margin around it. */
internal class Modules(
    private val matrix: BitMatrix,
    /** The share of each line of text that stays empty, when a terminal leaves a gap between its lines. */
    private val gap: Double = 0.0,
) {
    val width = matrix.width
    val height = matrix.height

    /** Whether it's dark there, or null beside the code. [part] is how far down in the square the place is. */
    operator fun get(x: Int, y: Int, part: Double): Boolean? = when {
        x !in 0 until width || y !in 0 until height -> null
        // Half blocks: two rows of squares are one line of text, so the gap comes after every second one.
        y % 2 == 1 && part > 1 - 2 * gap -> true
        else -> matrix[x, y]
    }
}

internal fun codeOf(text: String, safety: ErrorCorrectionLevel = ErrorCorrectionLevel.M, margin: Int = 4, gap: Double = 0.0): Modules {
    val hints = mapOf(EncodeHintType.ERROR_CORRECTION to safety, EncodeHintType.MARGIN to margin)
    return Modules(QRCodeWriter().encode(text, BarcodeFormat.QR_CODE, 0, 0, hints), gap)
}

/** Reads a picture as the camera hands it over: with a few unused bytes at the end of each row. */
internal fun CodeReader.read(picture: Picture): String? {
    val rowLength = picture.width + 64
    // The last row isn't filled up, as with real cameras.
    val buffer = ByteBuffer.allocateDirect(rowLength * (picture.height - 1) + picture.width)
    for (row in 0 until picture.height) {
        buffer.position(row * rowLength)
        buffer.put(picture.points, row * picture.width, picture.width)
    }
    buffer.rewind()
    return read(buffer, rowLength, picture.width, picture.height)
}

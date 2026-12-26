package io.cortexkit.alfonso.diagram

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/** The library on a real Android, with the phone's own typefaces. Everything else is tried in an ordinary Java program. */
@RunWith(AndroidJUnit4::class)
class DiagramOnPhoneTest {
    private val source = """
        flowchart TD
          A[A boat comes in from the open sea and looks for a place] --> B{Is there room?}
          B -->|Yes| C["`pier.assign(boat)`"]
          B -->|No| D[日本の港で待っている船 รอจนกว่าจะมีที่ว่าง]
          D -.-> B
    """.trimIndent()

    @Test
    fun aDiagramIsLaidOutAndDrawnAndItsWordsLieInTheirBoxes() {
        val diagram = checkNotNull(Diagrams().draw(source, 360f, isDark = false)) { "it isn't drawn" }
        assertEquals("A boat comes in from the open sea and looks for a place", diagram.words.single { it.startsWith("A boat") })

        val boxes = diagram.items.filterIsInstance<Item.Shape>().filter { it.fill != 0 }.map { shape ->
            val points = shape.contours[0].points
            val x = points.filterIndexed { at, _ -> at % 2 == 0 }
            x.min()..x.max()
        }
        for (line in diagram.items.filterIsInstance<Item.Line>()) {
            val last = line.pieces.last()
            val right = line.x + (last.x + paintOf(last.face).measureText(last.text)) * line.scale
            assertTrue("\"${last.text}\" goes from ${line.x} to $right", boxes.any { line.x in it && right in it })
        }

        val painter = DiagramPainter(diagram)
        for (scale in listOf(0.5f, 1f, 3f)) {
            val width = (diagram.width * scale).toInt()
            val picture = Bitmap.createBitmap(width, (diagram.height * scale).toInt(), Bitmap.Config.ARGB_8888)
            picture.eraseColor(Color.WHITE)
            painter.draw(Canvas(picture), width.toFloat())
            val pixels = IntArray(picture.width * picture.height)
            picture.getPixels(pixels, 0, picture.width, 0, 0, picture.width, picture.height)
            // Words and lines are dark.
            val dark = pixels.count { Color.luminance(it) < 0.3f }
            assertTrue("$dark dark pixels of ${pixels.size} at $scale", dark > pixels.size / 200 && dark < pixels.size / 3)
            val folder = InstrumentationRegistry.getInstrumentation().targetContext.getExternalFilesDir(null)
            File(folder, "diagram-$scale.png").outputStream().use { picture.compress(Bitmap.CompressFormat.PNG, 100, it) }
        }
    }
}

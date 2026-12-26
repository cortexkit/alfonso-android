package io.cortexkit.alfonso.written

import android.graphics.Bitmap
import android.graphics.Canvas
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import java.io.File

/** Draws all recorded replies beside each other into `target/`, for a person who looks over them. They are too many for the repository, and nothing is compared. */
@RunWith(RobolectricTestRunner::class)
class SheetTest {
    @Test
    fun `all replies on one sheet`() {
        for ((name, look, dark) in listOf(Triple("light", WordsLook.Body, false), Triple("dark-small", WordsLook.Small, true))) {
            RuntimeEnvironment.setQualifiers("w360dp-h820dp-${if (dark) "night" else "notnight"}-xhdpi")
            val letters = Letters.of(RuntimeEnvironment.getApplication())
            val all = Replies.all.distinctBy { it.words }.map { Laid.of(it.words, Room(656, look, 32), letters) }.filter { it.height > 0 }
            // Columns of about the same height, two pixels for each dp.
            val tall = maxOf(all.sumOf { it.height + GAP } / COLUMNS, all.maxOf { it.height }) + 400
            val bitmap = Bitmap.createBitmap(COLUMNS * 720, tall, Bitmap.Config.ARGB_8888)
            bitmap.eraseColor(letters.paper)
            val canvas = Canvas(bitmap)
            var column = 0
            var y = GAP
            for (laid in all) {
                if (y + laid.height > tall && column < COLUMNS - 1) {
                    column++
                    y = GAP
                }
                for (block in laid.blocks) {
                    canvas.save()
                    canvas.translate(column * 720f + 32, (y + block.top).toFloat())
                    canvas.clipRect(-32, 0, 688, block.height)
                    block.drawn!!.draw(canvas, block.number)
                    canvas.restore()
                }
                y += laid.height + GAP
                Pens.fill.color = letters.hairline
                canvas.drawRect(column * 720f, y - GAP / 2f, (column + 1) * 720f, y - GAP / 2f + 2, Pens.fill)
            }
            val file = File(System.getProperty("alfonso.written")!!, "sheet/$name.png")
            file.parentFile!!.mkdirs()
            assertTrue(file.outputStream().use { bitmap.compress(Bitmap.CompressFormat.PNG, 100, it) })
        }
    }

    private companion object {
        const val COLUMNS = 8
        const val GAP = 48
    }
}

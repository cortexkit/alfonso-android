package io.cortexkit.alfonso.viewer

import android.content.Intent
import android.os.IBinder
import android.os.ParcelFileDescriptor
import android.os.Process
import android.os.SharedMemory
import android.os.SystemClock
import io.cortexkit.alfonso.viewer.pdf.PdfService
import kotlin.concurrent.thread

/** The real service, except for one thing that it does wrong. */
internal class MisbehavingService : PdfService() {
    override fun onBind(intent: Intent): IBinder {
        val how = How.valueOf(intent.getStringExtra("how")!!)
        return object : Reader() {
            override fun open(file: ParcelFileDescriptor, memory: SharedMemory): Int {
                if (how == How.HangsAtOpening) SystemClock.sleep(3_600_000)
                if (how == How.HasTooManyPages) return Int.MAX_VALUE
                return super.open(file, memory)
            }

            override fun measure(from: Int): IntArray = when {
                how == How.Lies -> IntArray(100) { if (it % 2 == 0) Int.MIN_VALUE else Int.MAX_VALUE }
                how == How.SaysNothing -> IntArray(0)
                how == How.DiesMeasuringPage5 && from + 1 > 5 -> die()
                how == How.DiesMeasuringPage5 -> super.measure(from).take(2).toIntArray()
                else -> super.measure(from)
            }

            override fun draw(page: Int, pageWidth: Int, left: Int, top: Int, width: Int, height: Int): Boolean {
                when (how) {
                    How.DiesDrawing -> {
                        // In the middle of it, and not before.
                        thread {
                            SystemClock.sleep(2)
                            die()
                        }
                        while (true) super.draw(page, pageWidth, left, top, width, height)
                    }
                    How.DiesDrawingPage3 -> if (page == 3) die()
                    How.CrashesDrawing -> thread { error("on purpose") }.join()
                    How.HangsDrawing -> while (true) SystemClock.sleep(1000)
                    How.DiesAfterDrawing -> thread {
                        SystemClock.sleep(1_500)
                        die()
                    }
                    else -> Unit
                }
                return super.draw(page, pageWidth, left, top, width, height)
            }
        }
    }

    private fun die(): Nothing {
        Process.killProcess(Process.myPid())
        while (true) Thread.yield()
    }

    enum class How {
        Works, HangsAtOpening, HasTooManyPages, Lies, SaysNothing, DiesMeasuringPage5, DiesDrawing, DiesDrawingPage3, CrashesDrawing,
        HangsDrawing, DiesAfterDrawing,
    }
}

package io.cortexkit.alfonso.writing

import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.Kind

// What the fields need of the rest of the app, as small as a test can play it. All of it belongs to the main thread.

/** The core. */
fun interface ToCore {
    /**
     * @param then hears once what became of it. It never comes when the phone leaves its account meanwhile.
     * @return the number of the command, under which the next process finds it if this one ends before the answer.
     */
    fun give(kind: Kind, computer: ComputerKey?, then: (End) -> Unit): Long
}

/** Something that happens later unless somebody calls it off. */
interface Later {
    /** The clock of Android's touches, in milliseconds. */
    fun now(): Long

    /** @return calls it off. */
    fun after(milliseconds: Long, does: () -> Unit): () -> Unit
}

internal object OnMain : Later {
    private val main = Handler(Looper.getMainLooper())

    override fun now() = SystemClock.uptimeMillis()

    override fun after(milliseconds: Long, does: () -> Unit): () -> Unit {
        val run = Runnable(does)
        main.postDelayed(run, milliseconds)
        return { main.removeCallbacks(run) }
    }
}

package io.cortexkit.alfonso

import android.content.Context
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.content.edit
import io.cortexkit.alfonso.bridge.AppFacts
import io.cortexkit.alfonso.bridge.Stage
import java.util.concurrent.Executor

/**
 * Whether the app has shown its home page when it was open last. It decides what stands on the screen until the core has opened its files: the
 * empty places of that page, or only paper. Somebody who is signed out must not see a dock.
 *
 * @param worker does the reading and writing, because the main thread never waits for a file.
 */
@Stable
internal class LastTime(context: Context, private val worker: Executor, main: Executor) {
    private val file by lazy { context.getSharedPreferences("last_time", Context.MODE_PRIVATE) }

    /** False until the file was read, which is a few milliseconds after the first frame at the latest. */
    var wasHome by mutableStateOf(false)
        private set
    private var isKnown = false

    init {
        worker.execute {
            val was = file.getBoolean(HOME, false)
            main.execute { if (!isKnown) wasHome = was }
        }
    }

    /** What the core says now. While it's still opening its files it says nothing about that. */
    fun stands(facts: AppFacts?) = when (facts?.stage) {
        null, Stage.Starting, is Stage.CantOpen -> Unit
        Stage.Ready -> keep(facts.joining == null)
        Stage.SignedOut, Stage.NoComputer -> keep(false)
    }

    fun forget() = keep(false)

    private fun keep(isHome: Boolean) {
        if (isKnown && isHome == wasHome) return
        isKnown = true
        wasHome = isHome
        worker.execute { file.edit { putBoolean(HOME, isHome) } }
    }

    private companion object {
        const val HOME = "home"
    }
}

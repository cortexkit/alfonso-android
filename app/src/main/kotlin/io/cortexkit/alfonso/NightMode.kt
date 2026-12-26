package io.cortexkit.alfonso

import android.app.UiModeManager
import android.content.Context
import android.content.res.Configuration
import android.os.Build
import androidx.core.content.edit
import io.cortexkit.alfonso.settings.Appearance

/**
 * Light or dark, or as the rest of the phone. It's kept in a file of its own and not in the database of the app's Rust part, because the first
 * thing that is drawn has it already, long before that part has opened anything.
 */
internal class NightMode(private val context: Context) {
    private val file by lazy { context.getSharedPreferences("look", Context.MODE_PRIVATE) }

    /** Reads a file, so not on the main thread. */
    fun read(): Appearance = file.getString(APPEARANCE, null).let { saved -> Appearance.entries.find { it.name == saved } } ?: Appearance.System

    /**
     * Android then makes the screens anew by itself. Before Android 12 it can't, and whoever calls this has to do it.
     *
     * @return whether that is so.
     */
    fun choose(appearance: Appearance): Boolean {
        file.edit(commit = true) { putString(APPEARANCE, appearance.name) }
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return true
        val mode = when (appearance) {
            // For one app this doesn't mean "by the time of day", but as the phone is.
            Appearance.System -> UiModeManager.MODE_NIGHT_AUTO
            Appearance.Light -> UiModeManager.MODE_NIGHT_NO
            Appearance.Dark -> UiModeManager.MODE_NIGHT_YES
        }
        // Android remembers it, and even the empty window before the first page has the right color.
        context.getSystemService(UiModeManager::class.java).setApplicationNightMode(mode)
        return false
    }

    /** What a screen has to be told before it draws anything, on an Android that doesn't remember it. Null when there's nothing to tell. */
    fun ofOldAndroid(): Configuration? {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) return null
        // The start of the process has begun to read the file (Screens.kt), so this waits for a few letters at most. Without them the screen
        // would begin in the wrong colors.
        val mode = when (read()) {
            Appearance.System -> return null
            Appearance.Light -> Configuration.UI_MODE_NIGHT_NO
            Appearance.Dark -> Configuration.UI_MODE_NIGHT_YES
        }
        // A new configuration says that letters have their ordinary size. 0 means that nothing is said about them.
        return Configuration().apply { fontScale = 0f; uiMode = mode }
    }

    private companion object {
        const val APPEARANCE = "appearance"
    }
}

package io.cortexkit.alfonso.ui

import android.app.Activity
import android.os.Build
import android.view.Window
import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import java.util.WeakHashMap

/**
 * Protects a page or a sheet on which a tap allows something. For as long as this is called there, no other app can lay a window over the app's own
 * and make the person press something else than they see. From Android 12 on such windows are hidden. Before it, and for windows that Android itself
 * lets through, a touch that has come through one does nothing.
 *
 * The app needs Android's permission `HIDE_OVERLAY_WINDOWS` for it.
 */
@Composable
fun OnlyThisWindow() {
    val activity = LocalActivity.current ?: return
    DisposableEffect(activity) {
        Alone.come(activity)
        onDispose { Alone.go(activity) }
    }
}

private object Alone {
    /** Two such things can be there at once: a sheet over an approval, or a page that slides over another one. */
    private val counts = WeakHashMap<Window, Int>()

    fun come(activity: Activity) = set(activity, +1)
    fun go(activity: Activity) = set(activity, -1)

    private fun set(activity: Activity, by: Int) {
        val now = ((counts[activity.window] ?: 0) + by).coerceAtLeast(0)
        counts[activity.window] = now
        // At the window's own view: the one in which Compose draws takes its touches without asking for this.
        activity.window.decorView.filterTouchesWhenObscured = now > 0
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) activity.window.setHideOverlayWindows(now > 0)
    }
}

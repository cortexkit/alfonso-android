package io.cortexkit.alfonso.measured

import android.app.Activity
import android.app.Application
import android.content.ContentProvider
import android.content.ContentValues
import android.database.Cursor
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Looper
import android.view.MotionEvent
import android.view.ViewTreeObserver
import android.view.Window
import io.cortexkit.alfonso.AlfonsoApplication
import io.cortexkit.alfonso.MainActivity
import io.cortexkit.alfonso.asksForSixtyPictures
import io.cortexkit.alfonso.words.R
import java.io.File

/** What the scenes are recorded with. There's one, for the app's own window. */
internal object Recording {
    private var activity: Activity? = null
    private var frames: FrameLog? = null

    /** When the app's first frame was handed to the display, and when the home page or the page before it stood in one. In nanoseconds, 0 while it hasn't happened. */
    private var firstFrame = 0L
    private var homeShown = 0L

    /** The scene in which a chat opens, while one is recorded. */
    private var opening: Opening? = null

    /** The app's window is about to be made. Everything here has to be cheap: it stands on the way to the first frame. */
    fun begins(activity: Activity) {
        this.activity = activity
        frames?.close()
        frames = FrameLog(activity.window)
        // The limits are meant for 60 pictures a second, also on a phone that the app itself would let show more.
        activity.asksForSixtyPictures()
        activity.window.callback = Touched(activity.window.callback)
        if (firstFrame != 0L) return
        val core = (activity.application as AlfonsoApplication).core
        val decor = activity.window.decorView
        decor.viewTreeObserver.addOnPreDrawListener(object : ViewTreeObserver.OnPreDrawListener {
            override fun onPreDraw(): Boolean {
                decor.viewTreeObserver.removeOnPreDrawListener(this)
                decor.viewTreeObserver.registerFrameCommitCallback { firstFrame = System.nanoTime() }
                return true
            }
        })
        fun name() = core.pages.home.value?.let { home -> home.rows.find { it.fonso == home.facts.chosen } ?: home.rows.firstOrNull() }?.name
        // After the very first start, the page about approvals comes before the home page.
        val before by lazy {
            listOf(R.string.approvals_fingerprint_title, R.string.approvals_title_fingerprint, R.string.approvals_title_face, R.string.approvals_title_screen_lock).map(activity::getString)
        }
        Words(activity.window, { name() != null }, { it == name() || it in before }) { homeShown = it }.begin()
    }

    fun isGone(activity: Activity) {
        if (this.activity !== activity) return
        this.activity = null
        frames?.close()
        frames = null
    }

    /**
     * Records from now on.
     *
     * @param opensChat the scene is the opening of a chat, so its touch, its first words and the longest block of the main thread are recorded, too.
     */
    fun starts(opensChat: Boolean): Boolean {
        val window = activity?.window ?: return false
        opening?.end()
        opening = if (opensChat) Opening(window).also(Opening::begin) else null
        frames?.start()
        return true
    }

    /** Ends the recording. [written] gets the path of the file, or null. */
    fun stops(written: (String?) -> Unit) {
        val activity = activity ?: return written(null)
        val frames = frames ?: return written(null)
        val file = File(activity.getExternalFilesDir(null) ?: return written(null), "frames.csv")
        val notes = LinkedHashMap<String, Any>()
        notes["package"] = activity.packageName
        @Suppress("DEPRECATION") // The newer way doesn't exist on Android 10.
        notes["display_rate"] = activity.windowManager.defaultDisplay.refreshRate
        notes["api"] = Build.VERSION.SDK_INT
        opening?.let {
            it.end()
            notes += it.notes()
        }
        opening = null
        frames.stop(file, notes) { isThere -> written(file.path.takeIf { isThere }) }
    }

    /** How long after the first frame the home page stood there, in nanoseconds, or null while it doesn't. */
    fun homeAfterFirstFrame(): Long? = if (firstFrame == 0L || homeShown == 0L) null else maxOf(0, homeShown - firstFrame)

    /** Hears of the finger before the page does. */
    private class Touched(private val inner: Window.Callback) : Window.Callback by inner {
        override fun dispatchTouchEvent(event: MotionEvent): Boolean {
            opening?.isTouched(event.actionMasked)
            return inner.dispatchTouchEvent(event)
        }
    }
}

/** The opening of a chat, from the finger on the glass until the page stands. All of it runs on the main thread. */
private class Opening(window: Window) {
    private var touched = 0L
    private var lifted = 0L
    private var shown = 0L
    private var longest = 0L
    private var began = 0L
    private val app = window.context.applicationContext as AlfonsoApplication
    private val words = Words(window, { touched != 0L && app.core.pages.chat.value?.rows?.isNotEmpty() == true }, MARKED::containsMatchIn) { shown = it }

    fun begin() {
        words.begin()
        // Android says before and after each piece of work of this thread what it is. Only the time between the two is wanted.
        Looper.getMainLooper().setMessageLogging { line ->
            if (line.startsWith(">")) began = System.nanoTime()
            else if (began != 0L && touched != 0L) longest = maxOf(longest, System.nanoTime() - began)
        }
    }

    fun end() {
        words.end()
        Looper.getMainLooper().setMessageLogging(null)
    }

    fun isTouched(action: Int) {
        if (action == MotionEvent.ACTION_DOWN && touched == 0L) touched = System.nanoTime()
        if (action == MotionEvent.ACTION_UP && lifted == 0L) lifted = System.nanoTime()
    }

    fun notes(): Map<String, Any> = mapOf("touched_ns" to touched, "lifted_ns" to lifted, "shown_ns" to shown, "longest_block_ns" to longest)

    private companion object {
        /** Every text in the chats of this world has a long number in brackets, see `rust/phone-demo/src/test_world/long/texts.rs`. No other page has. */
        val MARKED = Regex("""\(\d{7,}\)""")
    }
}

/** Is made with the process, and tells [Recording] of the app's window. */
class Begins : ContentProvider() {
    override fun onCreate(): Boolean {
        val application = context?.applicationContext as? Application ?: return false
        application.registerActivityLifecycleCallbacks(object : Application.ActivityLifecycleCallbacks {
            override fun onActivityCreated(activity: Activity, savedInstanceState: Bundle?) {
                if (activity is MainActivity) Recording.begins(activity)
            }

            override fun onActivityDestroyed(activity: Activity) = Recording.isGone(activity)
            override fun onActivityStarted(activity: Activity) = Unit
            override fun onActivityResumed(activity: Activity) = Unit
            override fun onActivityPaused(activity: Activity) = Unit
            override fun onActivityStopped(activity: Activity) = Unit
            override fun onActivitySaveInstanceState(activity: Activity, outState: Bundle) = Unit
        })
        return true
    }

    override fun query(uri: Uri, projection: Array<String>?, selection: String?, selectionArgs: Array<String>?, sortOrder: String?): Cursor? = null
    override fun getType(uri: Uri): String? = null
    override fun insert(uri: Uri, values: ContentValues?): Uri? = null
    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<String>?) = 0
    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<String>?) = 0
}

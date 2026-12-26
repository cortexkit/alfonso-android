package io.cortexkit.alfonso.page

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Rect
import android.os.ParcelFileDescriptor
import android.os.SystemClock
import android.view.InputDevice
import android.view.MotionEvent
import android.view.accessibility.AccessibilityNodeInfo
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import org.json.JSONObject
import org.junit.Assert.fail

internal val instrumentation = InstrumentationRegistry.getInstrumentation()
internal val context: Context = instrumentation.targetContext

/** Runs a command with the rights of `adb shell`, and returns what it printed. */
internal fun shell(command: String): String =
    ParcelFileDescriptor.AutoCloseInputStream(instrumentation.uiAutomation.executeShellCommand(command))
        .use { it.readBytes().toString(Charsets.UTF_8) }

/** Turns the phone's dark look on, and says whether that has worked: before Android 11, `adb shell` may do that only after `adb root`. */
internal fun turnsDark(): Boolean = "yes" in shell("cmd uimode night yes")

internal fun <T> onMain(work: () -> T): T {
    var result: Result<T>? = null
    instrumentation.runOnMainSync { result = runCatching(work) }
    return result!!.getOrThrow()
}

/** [found] says what is there instead, for a phone that nobody can look at. */
internal fun waitUntil(what: String, seconds: Int = 60, found: () -> String = { "" }, condition: () -> Boolean) {
    val end = SystemClock.uptimeMillis() + seconds * 1000L
    while (!condition()) {
        if (SystemClock.uptimeMillis() >= end) {
            keepPicture(what)
            fail("waited $seconds seconds for: $what. ${found()}")
        }
        SystemClock.sleep(50)
    }
}

/** Gradle fetches what lies in this folder, and a test on GitHub keeps it with its report. */
private fun keepPicture(of: String) {
    val folder = InstrumentationRegistry.getArguments().getString("additionalTestOutputDir") ?: return
    val name = of.filter { it.isLetterOrDigit() || it == ' ' }.replace(' ', '-').take(60)
    File(folder, "$name.png").outputStream().use { screenshot().compress(Bitmap.CompressFormat.PNG, 100, it) }
}

/** What a page did, as TrialWatcher has written it down. */
internal data class Seen(val what: String, val detail: String)

/** What a page says that it got. */
internal data class Said(val way: String, val result: String, val detail: String)

internal fun seen(): List<Seen> = TrialWatcher.log(context).takeIf { it.exists() }?.readLines().orEmpty()
    // The other process may be in the middle of a line.
    .mapNotNull { line -> runCatching { JSONObject(line) }.getOrNull() }
    .map { Seen(it.getString("what"), it.getString("detail")) }

internal fun said(): List<Said> = seen().filter { it.what == "console" && it.detail.startsWith("TRIAL {") }
    .map { JSONObject(it.detail.removePrefix("TRIAL ")) }
    .map { Said(it.getString("way"), it.getString("result"), it.getString("detail")) }

/** The processes that show pages: with network, and without. */
internal val PAGES = listOf("page", "page_alone")

/** The names of this app's processes that are alive, without the first part. */
internal fun processes(): List<String> = shell("ps -A -o NAME").lines().filter { it.startsWith("${context.packageName}:") }.map { it.substringAfter(':') }

/** Whether Android could make this screen again without its process. */
internal fun isKept(screen: String): Boolean = shell("dumpsys activity activities").split(Regex("Hist +#")).drop(1)
    .find { it.lineSequence().first().contains(".$screen ") }?.contains("aveState=true") == true

private fun find(below: AccessibilityNodeInfo?, words: String): AccessibilityNodeInfo? {
    if (below == null) return null
    val own = listOf(below.text, below.contentDescription, below.hintText)
    if (own.any { it?.toString().equals(words, ignoreCase = true) } && below.isVisibleToUser) return below
    for (index in 0 until below.childCount) find(below.getChild(index), words)?.let { return it }
    return null
}

/** Where on the screen something with these words is, also inside a page. */
internal fun place(words: String): Rect? = find(instrumentation.uiAutomation.rootInActiveWindow, words)?.let { node -> Rect().also(node::getBoundsInScreen) }

/** With a real finger, as far as Android can tell. */
internal fun tap(words: String) {
    var place: Rect? = null
    waitUntil("\"$words\" is on the screen", 20) { place = place(words); place != null }
    // A menu that is just opening has its words before it takes a finger. A page that never rests is tapped all the same.
    runCatching { instrumentation.uiAutomation.waitForIdle(300, 3_000) }
    place = place(words) ?: place
    tap(place!!.centerX(), place!!.centerY())
}

internal fun tap(x: Int, y: Int) {
    val start = SystemClock.uptimeMillis()
    for (action in listOf(MotionEvent.ACTION_DOWN, MotionEvent.ACTION_UP)) {
        val event = MotionEvent.obtain(start, SystemClock.uptimeMillis(), action, x.toFloat(), y.toFloat(), 0)
        event.source = InputDevice.SOURCE_TOUCHSCREEN
        instrumentation.uiAutomation.injectInputEvent(event, true)
        event.recycle()
        SystemClock.sleep(40)
    }
}

internal fun screenshot(): Bitmap = instrumentation.uiAutomation.takeScreenshot().copy(Bitmap.Config.ARGB_8888, false)

package io.cortexkit.alfonso.viewer

import android.content.Context
import android.graphics.Bitmap
import android.os.ParcelFileDescriptor
import android.os.SystemClock
import android.util.Log
import android.view.View
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import org.junit.Assert.assertTrue

internal val instrumentation = InstrumentationRegistry.getInstrumentation()
internal val context: Context = instrumentation.targetContext

/** Runs a command with the rights of `adb shell`, and returns what it printed. */
internal fun shell(command: String): String =
    ParcelFileDescriptor.AutoCloseInputStream(instrumentation.uiAutomation.executeShellCommand(command))
        .use { it.readBytes().toString(Charsets.UTF_8) }

internal fun <T> onMain(work: () -> T): T {
    var result: Result<T>? = null
    instrumentation.runOnMainSync { result = runCatching(work) }
    return result!!.getOrThrow()
}

internal fun openPage(): ViewerPage {
    shell("input keyevent KEYCODE_WAKEUP")
    shell("wm dismiss-keyguard")
    val result = shell("am start -W -n ${context.packageName}/${ViewerPage::class.java.name}")
    assertTrue("the page opens: $result", "Status: ok" in result)
    waitUntil("the page is in front") { ViewerPage.page?.hasWindowFocus() == true }
    return ViewerPage.page!!
}

internal fun pressHome() {
    shell("input keyevent KEYCODE_HOME")
}

internal fun waitUntil(what: String, seconds: Int = 60, now: () -> Any? = { null }, condition: () -> Boolean) {
    val end = SystemClock.uptimeMillis() + seconds * 1000L
    while (!condition()) {
        if (SystemClock.uptimeMillis() >= end) throw AssertionError("waited $seconds seconds for: $what, now ${now()}")
        SystemClock.sleep(20)
    }
}

/** A line for the report of a run: `adb logcat -s viewer-test`. */
internal fun note(what: String) {
    Log.i("viewer-test", what)
}

/** One of the files that samples/make.py has made, as a file of the app. */
internal fun sample(name: String): File {
    val file = File(context.cacheDir, name)
    context.assets.open(name).use { input -> file.outputStream().use(input::copyTo) }
    return file
}

internal fun File.readOnly(): ParcelFileDescriptor = ParcelFileDescriptor.open(this, ParcelFileDescriptor.MODE_READ_ONLY)

/** What the person sees, also what the system draws in a surface of its own. */
internal fun screenshot(): Bitmap = instrumentation.uiAutomation.takeScreenshot().copy(Bitmap.Config.ARGB_8888, false)

/** The color at a part of the view's width and height. */
internal fun View.colorAt(across: Float, down: Float): Int {
    val place = IntArray(2)
    onMain { getLocationOnScreen(place) }
    return screenshot().getPixel(place[0] + (width * across).toInt(), place[1] + (height * down).toInt())
}

/** The isolated processes of this app that are alive. */
internal fun isolatedProcesses(): List<String> = shell("ps -A -o PID,NAME").lines().filter { "${context.packageName}:" in it }

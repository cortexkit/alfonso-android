package io.cortexkit.alfonso.voice

import android.app.Application
import android.content.Context
import android.os.ParcelFileDescriptor
import android.os.SystemClock
import android.view.accessibility.AccessibilityNodeInfo
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertTrue

internal val instrumentation = InstrumentationRegistry.getInstrumentation()
internal val context: Context = instrumentation.targetContext

/** Runs a command with the rights of `adb shell`, and returns what it printed. */
internal fun shell(command: String): String =
    ParcelFileDescriptor.AutoCloseInputStream(instrumentation.uiAutomation.executeShellCommand(command))
        .use { it.readBytes().toString(Charsets.UTF_8) }

internal val recorder: Recorder by lazy {
    lateinit var made: Recorder
    instrumentation.runOnMainSync { made = Recorder(context.applicationContext as Application) }
    made
}

/** Also makes the recorder, because it has to be there before the first page starts. */
internal fun openPage() {
    recorder
    shell("input keyevent KEYCODE_WAKEUP")
    shell("wm dismiss-keyguard")
    val result = shell("am start -W -n ${context.packageName}/${VoicePage::class.java.name}")
    assertTrue("the page opens: $result", "Status: ok" in result)
}

internal fun pressHome() {
    shell("input keyevent KEYCODE_HOME")
}

internal fun waitUntil(what: String, condition: () -> Boolean) {
    val end = SystemClock.uptimeMillis() + 60_000
    while (!condition()) {
        assertTrue("waited 60 seconds for: $what", SystemClock.uptimeMillis() < end)
        SystemClock.sleep(50)
    }
}

/** Presses the first of these buttons that is on the screen, by its id. The words on it depend on the language. */
internal fun press(vararg ids: String) = waitUntil("a button like ${ids.first()}") {
    fun find(id: String, node: AccessibilityNodeInfo?): AccessibilityNodeInfo? {
        if (node == null) return null
        if (node.viewIdResourceName?.endsWith(":id/$id") == true && node.isVisibleToUser) return node
        return (0 until node.childCount).firstNotNullOfOrNull { find(id, node.getChild(it)) }
    }
    val window = instrumentation.uiAutomation.rootInActiveWindow
    ids.firstNotNullOfOrNull { find(it, window) }?.performAction(AccessibilityNodeInfo.ACTION_CLICK) == true
}

/** Gives the permission and opens the second switch below it, which stays closed on Android 10 after a refusal. */
internal fun giveTheMicrophone() {
    instrumentation.uiAutomation.grantRuntimePermission(context.packageName, android.Manifest.permission.RECORD_AUDIO)
    switchTheMicrophone("allow")
}

internal fun switchTheMicrophone(mode: String) {
    shell("appops set --uid ${context.packageName} RECORD_AUDIO $mode")
}

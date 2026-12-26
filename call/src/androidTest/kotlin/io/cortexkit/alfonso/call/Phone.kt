package io.cortexkit.alfonso.call

import android.Manifest
import android.app.Activity
import android.content.Context
import android.os.Bundle
import android.os.ParcelFileDescriptor
import android.os.SystemClock
import android.widget.FrameLayout
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertTrue

internal val instrumentation = InstrumentationRegistry.getInstrumentation()
internal val context: Context = instrumentation.targetContext

/** Runs a command with the rights of `adb shell`, and returns what it printed. */
internal fun shell(command: String): String =
    ParcelFileDescriptor.AutoCloseInputStream(instrumentation.uiAutomation.executeShellCommand(command))
        .use { it.readBytes().toString(Charsets.UTF_8) }

/** A call begins only while the app is on the screen, so the tests need a page. It has a place for the own picture. */
class CallPage : Activity() {
    lateinit var place: FrameLayout

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        place = FrameLayout(this)
        setContentView(place)
        page = this
    }

    companion object {
        @Volatile var page: CallPage? = null
    }
}

internal fun openPage() {
    shell("input keyevent KEYCODE_WAKEUP")
    shell("wm dismiss-keyguard")
    val result = shell("am start -W -n ${context.packageName}/${CallPage::class.java.name}")
    assertTrue("the page opens: $result", "Status: ok" in result)
    waitUntil("the page") { CallPage.page?.hasWindowFocus() == true }
}

internal fun waitUntil(what: String, condition: () -> Boolean) {
    val end = SystemClock.uptimeMillis() + 60_000
    while (!condition()) {
        assertTrue("waited 60 seconds for: $what", SystemClock.uptimeMillis() < end)
        SystemClock.sleep(20)
    }
}

/** Gives the permission and opens the second switch below it. */
internal fun allow(permission: String) {
    instrumentation.uiAutomation.grantRuntimePermission(context.packageName, permission)
    switch(permission, "allow")
}

internal fun switch(permission: String, mode: String) {
    val name = if (permission == Manifest.permission.CAMERA) "CAMERA" else "RECORD_AUDIO"
    shell("appops set --uid ${context.packageName} $name $mode")
}

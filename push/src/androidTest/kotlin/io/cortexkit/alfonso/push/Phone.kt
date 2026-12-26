package io.cortexkit.alfonso.push

import android.Manifest
import android.accessibilityservice.AccessibilityServiceInfo
import android.app.NotificationManager
import android.graphics.Rect
import android.os.Build
import android.os.ParcelFileDescriptor
import android.os.SystemClock
import android.service.notification.StatusBarNotification
import android.util.Base64
import android.view.accessibility.AccessibilityNodeInfo
import androidx.test.platform.app.InstrumentationRegistry
import io.cortexkit.alfonso.bridge.Came
import io.cortexkit.alfonso.host.Answer
import io.cortexkit.alfonso.host.Host
import io.cortexkit.alfonso.host.Question
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import java.io.File
import java.util.concurrent.CompletableFuture
import java.util.concurrent.TimeUnit

internal val instrumentation = InstrumentationRegistry.getInstrumentation()
internal val app: SmallApp get() = instrumentation.targetContext.applicationContext as SmallApp

/** Runs a command with the rights of `adb shell`, and returns what it printed. */
internal fun shell(command: String): String =
    ParcelFileDescriptor.AutoCloseInputStream(instrumentation.uiAutomation.executeShellCommand(command))
        .use { it.readBytes().toString(Charsets.UTF_8) }

internal fun waitUntil(what: String, condition: () -> Boolean) {
    val end = SystemClock.uptimeMillis() + 60_000
    while (!condition()) {
        assertTrue("waited 60 seconds for: $what", SystemClock.uptimeMillis() < end)
        SystemClock.sleep(50)
    }
}

/** What the test build of the Rust library can do. It's internal in `bridge/`, so it's called by name. */
private object Hooks {
    private val hooks: Any = Class.forName("io.cortexkit.alfonso.bridge.TestHooks").getField("INSTANCE").get(null)!!

    fun call(name: String, vararg given: Any): Any? {
        val function = hooks.javaClass.methods.single { it.name == name }
        try {
            return function.invoke(hooks, *given)
        } catch (e: java.lang.reflect.InvocationTargetException) {
            assumeTrue("built without -Palfonso.hooks=true", e.targetException !is UnsatisfiedLinkError)
            throw e
        }
    }
}

/** The key of a computer that is paired in the demo's world. Alerts of any other one would be forgotten at the next start of a core. */
private const val COMPUTER = "e859145bcdc83090ed5ef1e82900189fc23c34b00eb8a3ac282f725d12932ffc"

private val wrapped: Pair<ByteArray, ByteArray> by lazy {
    val key = ByteArray(32) { (it * 7).toByte() }
    lateinit var host: Host
    instrumentation.runOnMainSync { host = Host(app) {} }
    val answer = CompletableFuture<Answer>()
    host.ask(Question.WrapKey(key.copyOf()), answer::complete)
    key to (answer.get(30, TimeUnit.SECONDS) as Answer.KeyWrapped).wrapped
}

/** From here on, a sealed alert opens: the file has the keys that a core and a paired computer would have put there. */
internal fun prepareAlerts() {
    val (key, asWrapped) = wrapped
    val folder = File(app.noBackupFilesDir, "core/alerts").path
    Hooks.call("prepareAlerts", folder, VERSION, COMPUTER, key, asWrapped)
}

/** A question, as a computer would seal it. */
internal fun question(id: String, words: String = "Which one?", at: Long = 5): Came.Message {
    val text = """{"kind": "delivery", "askId": "$id", "eventAtMs": $at, "question": "$words", "agentName": "Mila"}"""
    val sealed = Base64.encodeToString(Hooks.call("seal", text.toByteArray()) as ByteArray, Base64.NO_WRAP)
    return Came.Message(listOf("v" to "1", "kind" to "delivery", "id" to id, "cks" to sealed))
}

private val manager get() = app.getSystemService(NotificationManager::class.java)

/** The app's notifications, without the ones that Android adds when it bundles several. Those have no tag. */
internal fun showing(): List<StatusBarNotification> = manager.activeNotifications.filter { it.tag != null }

internal fun one(tag: String): StatusBarNotification {
    // Android takes a moment to put it there.
    waitUntil("the notification $tag") { showing().any { it.tag == tag } }
    return showing().single { it.tag == tag }
}

internal fun clearAll() {
    manager.cancelAll()
    waitUntil("an empty screen") { showing().isEmpty() }
}

internal fun allow() {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
        instrumentation.uiAutomation.grantRuntimePermission(app.packageName, Manifest.permission.POST_NOTIFICATIONS)
    }
}

internal fun openPage(extras: String = "") {
    shell("input keyevent KEYCODE_WAKEUP")
    shell("wm dismiss-keyguard")
    val before = StartPage.starts.get()
    val result = shell("am start -W -n ${app.packageName}/${StartPage::class.java.name} $extras")
    waitUntil("the page: $result") { StartPage.starts.get() > before && StartPage.isInFront }
}

internal fun leavePage() {
    shell("input keyevent KEYCODE_HOME")
    waitUntil("the page is gone") { !StartPage.isInFront }
}

/** Otherwise a test couldn't see what isn't of the app: the notifications, the locked screen, Android's questions. */
internal fun seeEverything() {
    instrumentation.uiAutomation.serviceInfo = instrumentation.uiAutomation.serviceInfo.apply {
        flags = flags or AccessibilityServiceInfo.FLAG_REPORT_VIEW_IDS or AccessibilityServiceInfo.FLAG_RETRIEVE_INTERACTIVE_WINDOWS
    }
}

private fun find(node: AccessibilityNodeInfo?, isIt: (AccessibilityNodeInfo) -> Boolean): AccessibilityNodeInfo? {
    if (node == null) return null
    if (node.isVisibleToUser && isIt(node)) return node
    return (0 until node.childCount).firstNotNullOfOrNull { find(node.getChild(it), isIt) }
}

private fun findAnywhere(isIt: (AccessibilityNodeInfo) -> Boolean) = instrumentation.uiAutomation.windows.firstNotNullOfOrNull { find(it.root, isIt) }

internal fun isOnScreen(words: String) = findAnywhere { it.text?.contains(words) == true } != null

/** Presses the first of these buttons that is there, by its id. The words on it depend on the language. */
internal fun press(vararg ids: String) = waitUntil("a button like ${ids.first()}") {
    ids.firstNotNullOfOrNull { id -> findAnywhere { it.viewIdResourceName?.endsWith(":id/$id") == true } }
        ?.performAction(AccessibilityNodeInfo.ACTION_CLICK) == true
}

/** Opens the list of notifications and touches the one with these words, as a person would. */
internal fun tapNotification(words: String) {
    shell("cmd statusbar expand-notifications")
    var place: Rect? = null
    waitUntil("\"$words\" in the list of notifications") {
        val now = findAnywhere { it.text?.contains(words) == true }?.let { Rect().apply(it::getBoundsInScreen) }
        // The list is still moving as long as the place changes.
        (now != null && now == place).also {
            place = now
            SystemClock.sleep(200)
        }
    }
    shell("input tap ${place!!.centerX()} ${place!!.centerY()}")
}

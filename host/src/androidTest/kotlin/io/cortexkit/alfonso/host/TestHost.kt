package io.cortexkit.alfonso.host

import android.app.Application
import android.app.KeyguardManager
import android.os.Looper
import android.os.ParcelFileDescriptor
import android.os.SystemClock
import androidx.test.platform.app.InstrumentationRegistry
import java.util.concurrent.CompletableFuture
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.TimeUnit
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue

private val instrumentation = InstrumentationRegistry.getInstrumentation()
internal val application = instrumentation.targetContext.applicationContext as Application

/** Runs a command with the rights of `adb shell`, and returns what it printed. */
internal fun shell(command: String): String =
    ParcelFileDescriptor.AutoCloseInputStream(instrumentation.uiAutomation.executeShellCommand(command))
        .use { it.readBytes().toString(Charsets.UTF_8) }

/** Behind a lock screen no activity starts, and then every test here would wait in vain for a signal. */
internal fun requireUnlockedPhone() {
    shell("input keyevent KEYCODE_WAKEUP")
    shell("wm dismiss-keyguard")
    val guard = application.getSystemService(KeyguardManager::class.java)
    val end = SystemClock.uptimeMillis() + 5_000
    while (guard.isKeyguardLocked && SystemClock.uptimeMillis() < end) SystemClock.sleep(50)
    assertFalse("The phone is locked: take off its PIN and unlock it, then start the tests again.", guard.isKeyguardLocked)
}

internal fun openScreen() {
    val result = shell("am start -W -n ${application.packageName}/${TestScreen::class.java.name}")
    assertTrue("the test screen opens: $result", "Status: ok" in result)
}

internal fun pressHome() {
    shell("input keyevent KEYCODE_HOME")
}

internal fun waitUntil(what: String, condition: () -> Boolean) {
    // A simulated phone sometimes needs half a minute to join its Wi-Fi again.
    val end = SystemClock.uptimeMillis() + 60_000
    while (!condition()) {
        assertTrue("waited 60 seconds for: $what", SystemClock.uptimeMillis() < end)
        SystemClock.sleep(50)
    }
}

/** A real host on the real phone, which writes down its signals. */
internal class TestHost {
    private val signals = CopyOnWriteArrayList<Signal>()
    private val host = onMain {
        Host(application) {
            assertTrue("signals come on the main thread", Looper.getMainLooper().isCurrentThread)
            signals += it
        }
    }

    fun ask(question: Question, then: (Answer) -> Unit) = host.ask(question, then)

    fun answerTo(question: Question): Answer =
        CompletableFuture<Answer>().also { future -> ask(question) { future.complete(it) } }.get(30, TimeUnit.SECONDS)

    fun open() = answerTo(Question.OpeningState) as Answer.OpeningState

    /** Forgets the signals so far. */
    fun forget() = signals.clear()

    /** Waits for the expected signals, and then long enough for one too many to show up. */
    fun assertTold(vararg expected: Signal, settle: Long = 3_000) {
        val end = SystemClock.uptimeMillis() + 30_000
        while (signals.size < expected.size && SystemClock.uptimeMillis() < end) SystemClock.sleep(50)
        SystemClock.sleep(settle)
        assertEquals(expected.toList(), signals.toList())
        forget()
    }

    /** All network states told since the last look, once nothing more has come for [settle]. */
    fun toldNetworks(settle: Long): List<NetworkState> {
        waitUntil("a signal") { signals.isNotEmpty() }
        do {
            val before = signals.size
            SystemClock.sleep(settle)
        } while (signals.size != before)
        return signals.map { (it as Signal.Network).state }.also { forget() }
    }

    fun stop() = onMain { host.stop() }

    private fun <T : Any> onMain(work: () -> T): T {
        lateinit var result: T
        instrumentation.runOnMainSync { result = work() }
        return result
    }
}

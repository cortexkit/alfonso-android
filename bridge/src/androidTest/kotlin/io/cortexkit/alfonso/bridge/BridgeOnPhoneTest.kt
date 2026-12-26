package io.cortexkit.alfonso.bridge

import android.app.Application
import android.os.SystemClock
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import io.cortexkit.alfonso.bridge.bytes.Reader
import io.cortexkit.alfonso.bridge.bytes.write
import io.cortexkit.alfonso.host.Signal as PhoneSignal
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File

/**
 * The bridge with a real Android around it: its key store, its clocks and its way of loading a library. Everything else is
 * tested without a phone, in WholeBridgeTest and CoreTest. That a hang ends the process and Android brings the screen back
 * can only be seen from outside of the process.
 *
 * `-Palfonso.hooks=true` adds the test that needs a planted panic.
 */
@RunWith(AndroidJUnit4::class)
class BridgeOnPhoneTest {
    private val application = InstrumentationRegistry.getInstrumentation().targetContext.applicationContext as Application

    /** Only stops a test that hangs. */
    private fun eventually(what: String, done: () -> Boolean) {
        val end = SystemClock.uptimeMillis() + 60_000
        while (!done()) {
            assertTrue("never happened: $what", SystemClock.uptimeMillis() < end)
            Thread.sleep(10)
        }
    }

    /** Runs with the one core that a process can have, so everything about it is in this test. */
    @Test
    fun theFonsosComeWithTheKeysOfARealPhone() {
        File(application.noBackupFilesDir, "core").deleteRecursively()
        lateinit var core: Core
        InstrumentationRegistry.getInstrumentation().runOnMainSync { core = startCore(application, "test", NoNotifications, SIZES, "story")!! }
        // No screen begins it here.
        core.command(Kind.Show(View.Home))
        eventually("the first facts") { core.pages.app.value != null }
        // No screen of this test is in front, and the core is told so. The demo's computers are connected only in front.
        core.signal(PhoneSignal.Front)
        eventually("the Fonsos") { core.pages.home.value?.rows?.size == 20 }
        assertEquals(Stage.Ready, core.pages.app.value?.facts?.stage)
        core.close()
    }

    /** The core and the app count its life on the same clock. If they didn't, a healthy core would look as if it hung. */
    @Test
    fun rustReadsTheClockThatAndroidCallsUptime() {
        val before = SystemClock.uptimeMillis()
        val handle = NativeLibrary.open(opening(File(application.cacheDir, "clock"), "story").write())
        val next = Reader().next(NativeLibrary.nextBatch(handle, ByteArray(0))).next
        assertTrue("${next.loopRan} isn't from $before on", next.loopRan in before..SystemClock.uptimeMillis())
        NativeLibrary.close(handle)
    }

    @Test
    fun aPanicOnAPhoneIsCaughtAndReachesNobody() {
        val hooks = runCatching { TestHooks.plant(0, TestHooks.WORKS) }
        assumeTrue("built without -Palfonso.hooks=true", hooks.isSuccess)
        val handle = NativeLibrary.open(opening(File(application.cacheDir, "panic"), "story").write())
        TestHooks.plant(handle, TestHooks.PANICS)
        NativeLibrary.signal(handle, Signal.LowMemory.write())
        val reader = Reader()
        val stopped = generateSequence { reader.next(NativeLibrary.nextBatch(handle, ByteArray(0))).next.given }.first { it is Given.Stopped && it.gone }
        assertEquals("a planted panic", (stopped as Given.Stopped).why)
        NativeLibrary.close(handle)
        assertEquals(Given.Closed, reader.next(NativeLibrary.nextBatch(handle, ByteArray(0))).next.given)
    }
}

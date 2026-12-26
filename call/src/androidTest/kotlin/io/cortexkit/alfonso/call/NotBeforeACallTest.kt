package io.cortexkit.alfonso.call

import androidx.test.ext.junit.runners.AndroidJUnit4
import java.io.File
import org.junit.Assert.assertFalse
import org.junit.Assume.assumeFalse
import org.junit.Test
import org.junit.runner.RunWith

/** Needs a process in which no call has been made yet. To be sure of that, run it alone. */
@RunWith(AndroidJUnit4::class)
class NotBeforeACallTest {
    private fun isWebRtcLoaded() = "libjingle_peerconnection_so" in File("/proc/self/maps").readText()

    @Test
    fun theStartOfTheAppCostsNothing() {
        assumeFalse(isWebRtcLoaded())
        val core = MadeUpCore()
        core.calls.give(Order.Gate.Shut)
        assertFalse(isWebRtcLoaded())
        assertFalse(Thread.getAllStackTraces().keys.any { it.name == "calls" })
    }
}

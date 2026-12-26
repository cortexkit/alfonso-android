package io.cortexkit.alfonso.scan

import android.app.UiAutomation
import android.content.res.Configuration
import android.hardware.camera2.CameraManager
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.view.Surface
import androidx.test.ext.junit.runners.AndroidJUnit4
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.atomic.AtomicInteger
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class ScannerOnPhoneTest {
    /** What Android tells every app about the cameras. So it's true whatever the scanner believes. */
    private val inUse = ConcurrentHashMap.newKeySet<String>()
    private val opened = AtomicInteger()
    private val watcher = object : CameraManager.AvailabilityCallback() {
        override fun onCameraUnavailable(id: String) {
            if (inUse.add(id)) opened.incrementAndGet()
        }

        override fun onCameraAvailable(id: String) {
            inUse -= id
        }
    }
    private val cameras = context.getSystemService(CameraManager::class.java)

    @Before
    fun start() {
        giveTheCamera()
        pressHome()
        cameras.registerAvailabilityCallback(watcher, Handler(Looper.getMainLooper()))
    }

    @After
    fun tidyUp() {
        pressHome()
        instrumentation.uiAutomation.setRotation(UiAutomation.ROTATION_UNFREEZE)
        cameras.unregisterAvailabilityCallback(watcher)
    }

    private fun waitForPictures() {
        ScanPage.pictures.clear()
        waitUntil("the camera is on and gives pictures") { ScanPage.states.lastOrNull() is ScannerState.Looking && ScanPage.pictures.size >= 3 }
    }

    private fun waitForFree() {
        waitUntil("the scanner is off") { ScanPage.states.last() == ScannerState.Off }
        val start = SystemClock.uptimeMillis()
        waitUntil("the camera is free") { inUse.isEmpty() }
        assertTrue("CameraX holds it for a second at most", SystemClock.uptimeMillis() - start < 5_000)
    }

    @Test
    fun thePageLeftAndEnteredTwentyTimes() {
        repeat(20) {
            openPage()
            waitForPictures()
            pressHome()
            waitForFree()
            val pictures = ScanPage.pictures.size
            SystemClock.sleep(100)
            assertEquals("no picture while nobody looks", pictures, ScanPage.pictures.size)
        }
        assertTrue("opened ${opened.get()} times", opened.get() in 20..21)
        assertEquals(emptyList<ScannerState>(), ScanPage.states.filter { it == ScannerState.NotFree || it == ScannerState.NoCamera })
    }

    @Test
    fun picturesAreOfTheAskedSize() {
        openPage()
        waitForPictures()
        val picture = ScanPage.pictures.last()
        assertEquals(1280 to 720, picture.width to picture.height)
    }

    @Test
    fun stopLetsGoWhileThePageStays() {
        openPage()
        waitForPictures()
        val page = ScanPage.page!!
        repeat(3) {
            instrumentation.runOnMainSync { page.scanner.stop() }
            assertEquals(ScannerState.Off, ScanPage.states.last())
            waitForFree()
            instrumentation.runOnMainSync { page.scanner.start() }
            waitForPictures()
        }
        // Stopped and started within the same moment, it goes on.
        instrumentation.runOnMainSync { repeat(5) { page.scanner.stop(); page.scanner.start() } }
        waitForPictures()
    }

    @Test
    fun aTurnOfThePhoneGoesOn() {
        openPage()
        waitForPictures()
        val before = ScanPage.page
        for (turn in listOf(Surface.ROTATION_90 to Configuration.ORIENTATION_LANDSCAPE, Surface.ROTATION_0 to Configuration.ORIENTATION_PORTRAIT)) {
            instrumentation.uiAutomation.setRotation(turn.first)
            waitUntil("a new page") { ScanPage.page != before && ScanPage.page!!.resources.configuration.orientation == turn.second }
            waitForPictures()
        }
    }

    @Test
    fun aTapAndTheLightAreTaken() {
        openPage()
        waitForPictures()
        val view = ScanPage.page!!.scanner.view
        shell("input tap ${view.width / 2} ${view.height / 2}")
        instrumentation.runOnMainSync {
            ScanPage.page!!.scanner.light(true)
            ScanPage.page!!.scanner.light(false)
        }
        waitForPictures()
    }
}

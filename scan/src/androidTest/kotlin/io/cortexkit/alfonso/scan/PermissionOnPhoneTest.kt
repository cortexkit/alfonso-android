package io.cortexkit.alfonso.scan

import android.Manifest
import android.accessibilityservice.AccessibilityServiceInfo
import android.app.Activity
import android.content.pm.PackageManager
import androidx.test.ext.junit.runners.AndroidJUnit4
import java.util.concurrent.CompletableFuture
import java.util.concurrent.TimeUnit
import org.junit.Assert.assertEquals
import org.junit.Assume.assumeTrue
import org.junit.Test
import org.junit.runner.RunWith

/**
 * Goes through all states, so it needs an app that was never asked. Android ends an app whose permission is taken
 * away, so the test can't go back by itself. Before each run: `adb shell pm clear io.cortexkit.alfonso.scan.test`.
 */
@RunWith(AndroidJUnit4::class)
class PermissionOnPhoneTest {
    private fun look(activity: Activity): CameraPermission {
        val answer = CompletableFuture<CameraPermission>()
        instrumentation.runOnMainSync { CameraPermission.look(activity, answer::complete) }
        return answer.get(30, TimeUnit.SECONDS)
    }

    /** Asks, presses the first of these buttons that is there, and waits until the page has got the answer. */
    private fun askAndPress(activity: Activity, vararg buttons: String) {
        val answers = ScanPage.answers.get()
        instrumentation.runOnMainSync { CameraPermission.ask(activity) }
        press(*buttons)
        waitUntil("an answer") { ScanPage.answers.get() == answers + 1 }
    }

    @Test
    fun fromNeverAskedToRefusedForGoodToGiven() {
        assumeTrue(context.checkSelfPermission(Manifest.permission.CAMERA) == PackageManager.PERMISSION_DENIED)
        // Otherwise the test couldn't see the ids of the buttons in Android's question.
        instrumentation.uiAutomation.serviceInfo = instrumentation.uiAutomation.serviceInfo.apply {
            flags = flags or AccessibilityServiceInfo.FLAG_REPORT_VIEW_IDS or
                AccessibilityServiceInfo.FLAG_RETRIEVE_INTERACTIVE_WINDOWS
        }
        openPage()
        val page = ScanPage.page!!
        waitUntil("the scanner says that it may not") { ScanPage.states.lastOrNull() == ScannerState.NotAllowed }
        assertEquals(CameraPermission.NeverAsked, look(page))

        askAndPress(page, "permission_deny_button")
        assertEquals(CameraPermission.Refused, look(page))

        // Android 10 has a button of its own for it. From Android 11 on, the second refusal is for good.
        askAndPress(page, "permission_deny_and_dont_ask_again_button", "permission_deny_button")
        assertEquals(CameraPermission.RefusedForGood, look(page))
        val answers = ScanPage.answers.get()
        instrumentation.runOnMainSync { CameraPermission.ask(page) }
        waitUntil("an answer without a question") { ScanPage.answers.get() == answers + 1 }
        assertEquals(CameraPermission.RefusedForGood, look(page))

        giveTheCamera()
        assertEquals(CameraPermission.Given, look(page))
        switchTheCamera("ignore")
        assertEquals(CameraPermission.RefusedForGood, look(page))
        instrumentation.runOnMainSync { page.scanner.start() }
        assertEquals(ScannerState.NotAllowed, ScanPage.states.last())
        switchTheCamera("allow")
        instrumentation.runOnMainSync { page.scanner.start() }
        waitUntil("the camera is on") { ScanPage.states.last() is ScannerState.Looking }
        pressHome()
        waitUntil("the camera is off") { ScanPage.states.last() == ScannerState.Off }
    }
}

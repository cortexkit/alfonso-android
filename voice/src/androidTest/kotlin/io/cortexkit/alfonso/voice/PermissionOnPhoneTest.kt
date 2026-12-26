package io.cortexkit.alfonso.voice

import android.Manifest
import android.accessibilityservice.AccessibilityServiceInfo
import android.app.Activity
import android.content.pm.PackageManager
import android.hardware.SensorPrivacyManager
import android.os.Build
import androidx.test.ext.junit.runners.AndroidJUnit4
import java.util.concurrent.CompletableFuture
import java.util.concurrent.TimeUnit
import org.junit.Assert.assertEquals
import org.junit.Assume.assumeTrue
import org.junit.Test
import org.junit.runner.RunWith

/**
 * Goes through all states, so it needs an app that was never asked. Android ends an app whose permission is taken
 * away, so the test can't go back by itself. Before each run: `adb shell pm clear io.cortexkit.alfonso.voice.test`, and
 * run it before the other tests, which give the permission.
 */
@RunWith(AndroidJUnit4::class)
class PermissionOnPhoneTest {
    private fun look(activity: Activity): MicrophonePermission {
        val answer = CompletableFuture<MicrophonePermission>()
        instrumentation.runOnMainSync { MicrophonePermission.look(activity, answer::complete) }
        return answer.get(30, TimeUnit.SECONDS)
    }

    /** Asks, presses the first of these buttons that is there, and waits until the page has got the answer. */
    private fun askAndPress(activity: Activity, vararg buttons: String) {
        val answers = VoicePage.answers.get()
        instrumentation.runOnMainSync { MicrophonePermission.ask(activity) }
        press(*buttons)
        waitUntil("an answer") { VoicePage.answers.get() == answers + 1 }
    }

    @Test
    fun fromNeverAskedToRefusedForGoodToGiven() {
        assumeTrue(context.checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_DENIED)
        // Otherwise the test couldn't see the ids of the buttons in Android's question.
        instrumentation.uiAutomation.serviceInfo = instrumentation.uiAutomation.serviceInfo.apply {
            flags = flags or AccessibilityServiceInfo.FLAG_REPORT_VIEW_IDS or
                AccessibilityServiceInfo.FLAG_RETRIEVE_INTERACTIVE_WINDOWS
        }
        openPage()
        waitUntil("the page") { VoicePage.page != null }
        val page = VoicePage.page!!
        val told = Told()
        recorder.start(context.filesDir.resolve("voice/refused"), told)
        waitUntil("the recorder says that it may not") { told.ends.isNotEmpty() }
        assertEquals(RecordingEnd.NotBegun(Why.NotAllowed), told.ends.single())
        assertEquals(MicrophonePermission.NeverAsked, look(page))

        askAndPress(page, "permission_deny_button")
        assertEquals(MicrophonePermission.Refused, look(page))

        // Android 10 has a button of its own for it. From Android 11 on, the second refusal is for good.
        askAndPress(page, "permission_deny_and_dont_ask_again_button", "permission_deny_button")
        assertEquals(MicrophonePermission.RefusedForGood, look(page))
        val answers = VoicePage.answers.get()
        instrumentation.runOnMainSync { MicrophonePermission.ask(page) }
        waitUntil("an answer without a question") { VoicePage.answers.get() == answers + 1 }
        assertEquals(MicrophonePermission.RefusedForGood, look(page))

        giveTheMicrophone()
        assertEquals(MicrophonePermission.Given, look(page))
        switchTheMicrophone("ignore")
        // Where all apps have a common switch, the two can't be told apart, and the recorder finds out.
        val hasCommonSwitch = Build.VERSION.SDK_INT >= Build.VERSION_CODES.S &&
            context.getSystemService(SensorPrivacyManager::class.java).supportsSensorToggle(SensorPrivacyManager.Sensors.MICROPHONE)
        assertEquals(if (hasCommonSwitch) MicrophonePermission.Given else MicrophonePermission.RefusedForGood, look(page))
        switchTheMicrophone("allow")
        assertEquals(MicrophonePermission.Given, look(page))
    }
}

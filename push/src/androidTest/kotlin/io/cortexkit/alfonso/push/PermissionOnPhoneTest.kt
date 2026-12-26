package io.cortexkit.alfonso.push

import android.Manifest
import android.content.pm.PackageManager
import android.os.Build
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Test
import org.junit.runner.RunWith
import java.util.concurrent.CompletableFuture
import java.util.concurrent.TimeUnit

/**
 * Goes through all states, so it needs an app that was never asked. Android ends an app whose permission is taken away, so the test can't go
 * back by itself. Before each run: `adb shell pm clear io.cortexkit.alfonso.push.test`. `scripts/alerts-on-phone.py` does that.
 */
@RunWith(AndroidJUnit4::class)
class PermissionOnPhoneTest {
    private fun look(): AlertPermission {
        val answer = CompletableFuture<AlertPermission>()
        instrumentation.runOnMainSync { AlertPermission.look(StartPage.page!!, answer::complete) }
        return answer.get(30, TimeUnit.SECONDS)
    }

    private fun askAndPress(vararg buttons: String) {
        val answers = StartPage.answers.get()
        instrumentation.runOnMainSync { AlertPermission.ask(StartPage.page!!) }
        press(*buttons)
        waitUntil("an answer") { StartPage.answers.get() == answers + 1 }
    }

    @Test
    fun fromNeverAskedToOnlyInSettingsToAllowed() {
        assumeTrue("Android asks since version 13", Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU)
        assumeTrue("the app has it already", app.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_DENIED)
        seeEverything()
        openPage()
        assertEquals(AlertPermission.NotAsked, look())
        askAndPress("permission_deny_button")
        assertEquals(AlertPermission.NotAsked, look())

        // Nothing shows, and nothing breaks.
        prepareAlerts()
        app.alerts.arrived(question("a"))
        assertTrue(showing().isEmpty())

        askAndPress("permission_deny_and_dont_ask_again_button", "permission_deny_button")
        assertEquals(AlertPermission.OnlyInSettings, look())
        allow()
        assertEquals(AlertPermission.Allowed, look())
        leavePage()
    }
}

package io.cortexkit.alfonso.push

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assume.assumeTrue
import org.junit.Test
import org.junit.runner.RunWith

/**
 * Makes everything ready for a message that comes when the app is dead. This process ends afterwards, and `scripts/alerts-on-phone.py`, which
 * is the only one to start this, sends the message and touches the notification from outside.
 */
@RunWith(AndroidJUnit4::class)
class DeadAppPreparation {
    @Test
    fun prepares() {
        assumeTrue("only for the script", InstrumentationRegistry.getArguments().getString("dead") == "yes")
        allow()
        openPage()
        waitUntil("the core") { app.core.pages.home.value != null }
        leavePage()
        clearAll()
        prepareAlerts()
    }
}

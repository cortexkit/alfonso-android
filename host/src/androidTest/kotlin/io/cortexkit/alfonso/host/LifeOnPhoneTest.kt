package io.cortexkit.alfonso.host

import android.app.AlarmManager
import android.os.Build
import android.os.Looper
import android.view.Surface
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.util.TimeZone
import java.util.concurrent.ConcurrentLinkedQueue
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class LifeOnPhoneTest {
    private val automation = InstrumentationRegistry.getInstrumentation().uiAutomation
    private lateinit var host: TestHost

    @Before
    fun startOnTheHomeScreen() {
        requireUnlockedPhone()
        pressHome()
        host = TestHost()
    }

    @After
    fun tidyUp() {
        if (::host.isInitialized) host.stop()
        automation.setRotation(android.app.UiAutomation.ROTATION_UNFREEZE)
        pressHome()
    }

    @Test
    fun homeTellsBackOnceAndTheReturnTellsTheNetworkBeforeFront() {
        val opening = host.open()
        assertEquals(false, opening.inFront)

        openScreen()
        host.assertTold(Signal.Front)
        assertEquals(true, host.open().inFront)

        pressHome()
        host.assertTold(Signal.Back)

        openScreen()
        host.assertTold(Signal.Network(opening.network), Signal.Front)
    }

    @Test
    fun aTurnOfThePhoneTellsNothing() {
        openScreen()
        assertEquals(true, host.open().inFront)
        val made = TestScreen.made.get()

        automation.setRotation(Surface.ROTATION_90)
        waitUntil("a new activity after the turn") { TestScreen.made.get() > made }
        host.assertTold()

        automation.setRotation(Surface.ROTATION_0)
        waitUntil("a new activity after turning back") { TestScreen.made.get() > made + 1 }
        host.assertTold()
    }

    @Test
    fun aNewTimeZoneIsTold() {
        host.open()
        val alarms = application.getSystemService(AlarmManager::class.java)
        val before = TimeZone.getDefault().id
        automation.adoptShellPermissionIdentity("android.permission.SET_TIME_ZONE")
        try {
            alarms.setTimeZone(if (before == "Asia/Tokyo") "Europe/Lisbon" else "Asia/Tokyo")
            host.assertTold(Signal.TimeChanged)
        } finally {
            alarms.setTimeZone(before)
            automation.dropShellPermissionIdentity()
        }
    }

    @Test
    fun littleMemoryIsTold() {
        openScreen()
        host.open()
        shell("am send-trim-memory ${application.packageName} RUNNING_LOW")
        host.assertTold(Signal.LowMemory)
    }

    @Test
    fun thePhoneHasTheNameThatThePersonGaveIt() {
        val before = shell("settings get global device_name").trim()
        try {
            shell("settings put global device_name Testphone")
            assertEquals(GivenNames("Testphone", Build.MANUFACTURER, Build.MODEL), host.open().names)
            shell("settings delete global device_name")
            assertEquals(GivenNames(null, Build.MANUFACTURER, Build.MODEL), host.open().names)
        } finally {
            if (before == "null") shell("settings delete global device_name") else shell("settings put global device_name '$before'")
        }
    }

    @Test
    fun twoHundredQuestionsAtOnceGetTwoHundredAnswers() {
        val answers = ConcurrentLinkedQueue<Answer>()
        val threads = ConcurrentLinkedQueue<Thread>()
        val open = CountDownLatch(200)
        val questions = listOf(
            Question.ListReleaseKeys,
            Question.OpeningState,
            Question.DeleteKey("release-none"),
            Question.DeleteKey("store"),
        )
        repeat(8) {
            Thread {
                repeat(25) { number ->
                    host.ask(questions[number % questions.size]) {
                        answers += it
                        threads += Thread.currentThread()
                        open.countDown()
                    }
                }
            }.start()
        }

        assertTrue(open.await(60, TimeUnit.SECONDS))
        host.answerTo(Question.ListReleaseKeys)
        assertEquals(200, answers.size)
        // Of each 25 questions, six ask for the name that is refused.
        assertEquals(8 * 6, answers.count { it == Answer.Failed(IllegalArgumentException::class.java.name) })
        assertEquals(1, threads.toSet().size)
        assertTrue(threads.first() != Looper.getMainLooper().thread)
    }
}

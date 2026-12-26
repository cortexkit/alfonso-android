package io.cortexkit.alfonso.rooms

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.getBoundsInRoot
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Rgb
import io.cortexkit.alfonso.bridge.features.OpenThread
import io.cortexkit.alfonso.bridge.features.ThreadsPage
import io.cortexkit.alfonso.bridge.threads.Group
import io.cortexkit.alfonso.bridge.threads.Message
import io.cortexkit.alfonso.bridge.threads.OnThread
import io.cortexkit.alfonso.bridge.threads.Phase
import io.cortexkit.alfonso.bridge.threads.Reading
import io.cortexkit.alfonso.bridge.threads.Side
import io.cortexkit.alfonso.bridge.threads.ThreadPage
import io.cortexkit.alfonso.bridge.threads.Urgency
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalTestApi::class)
class ThreadTest : ScreenTest() {
    private fun message(id: String, at: Long, text: String, urgency: Urgency? = null) = Message(id, at, written(text), urgency)
    private fun group(side: Side, vararg messages: Message) = Group(side, messages.toList(), messages.last().sentAt)

    private val groups = listOf(
        group(Side.Other, message("pm_1", at(13, 20), "The printer needs the sizes by four. Do you have them from the map?", Urgency.High)),
        group(
            Side.Chat, message("pm_2", at(13, 21), "Yes: 120 by 40 centimetres for the sign at the ramp, 90 by 30 for the other two."),
            message("pm_3", at(13, 22), "Mila has decided on the wider one, so please order that."),
        ),
        group(Side.Other, message("pm_4", at(13, 31), "Ordered. The price comes this afternoon.")),
        group(Side.Chat, message("pm_5", at(13, 58), "Thank you. The map says 1.9 km now, that has to go on the sign as well.")),
    )

    private fun page(
        groups: List<Group> = this.groups, phase: Phase = Phase.Read, reading: Reading? = null, anchor: String? = null, moreOlder: Boolean = false, moreNewer: Boolean = false,
        olderFailed: Boolean = false,
    ) = ThreadsPage(
        OpenThread(FonsoId("juniper"), FonsoId("moss"), studio, anchor), "Juniper", "Moss", Face("moss.png", Rgb(0x6d6f98)), fromAlternate = false,
        ThreadPage(phase, reading, anchor, groups, moreOlder, moreNewer, olderFailed),
    )

    private fun looks(name: String, page: ThreadsPage?, on: List<Display> = listOf(Display.Light)) = looks(name, on) { ThreadScreen(page, known, {}, {}) }

    /** So many messages, one each minute, in turns of three. */
    private fun long(count: Int, first: Int = 1) = List(count) { it + first }.groupBy { it / 3 }.map { (turn, all) ->
        group(if (turn % 2 == 0) Side.Chat else Side.Other, *all.map { message("pm_$it", at(9, 0) + it * 60_000L, "Message $it about the signs.") }.toTypedArray())
    }

    @Test
    fun `two Fonsos`() = looks("252-thread", page(), Display.all)

    @Test
    fun `opened at a message in the middle`() = looks("252-marked", page(long(120), anchor = "pm_60", moreOlder = true, moreNewer = true))

    @Test
    fun `one of low priority, and the earlier ones couldn't be read`() =
        looks("252-earlier", page(listOf(group(Side.Chat, message("pm_0", at(9, 0, daysBefore = 1), "No hurry with the ladder.", Urgency.Low))) + groups.take(1), olderFailed = true, moreOlder = true))

    @Test
    fun `nothing has come`() = looks("252-reading", page(emptyList(), Phase.Loading, Reading.Opening))

    @Test
    fun `no messages`() = looks("252-empty", page(emptyList()))

    @Test
    fun `it couldn't be read`() {
        looks("252-failed", page(emptyList(), Phase.Failed))
        looks("252-failed-later", page(phase = Phase.Failed))
        looks("252-refused", page(emptyList(), Phase.Refused))
    }

    @Test
    fun `where it leads, and trying again`() {
        val led = ArrayList<ToThread>()
        val heard = ArrayList<OnThread>()
        screen({ ThreadScreen(page(groups.take(1), Phase.Failed, moreOlder = true, olderFailed = true), known, { heard += it }) { led += it } }) {
            onNodeWithContentDescription("Open Moss").performTouchInput { click() }
            onNodeWithContentDescription("Back").performTouchInput { click() }
            onNodeWithText("Try again").performTouchInput { click() }
            onNodeWithText("Load earlier messages").performTouchInput { click() }
        }
        assertEquals(listOf(ToThread.Fonso(FonsoId("moss")), ToThread.Back), led)
        assertEquals(listOf(OnThread.Retry, OnThread.RetryOlder), heard.filter { it !is OnThread.AtEnd })
    }

    /** Whose computer a path belongs to, nobody can say here, so nothing about it looks like a link. */
    @Test
    fun `a path is only words, an address on the web is a link, and all of a long piece of code is a tap away`() {
        val led = ArrayList<ToThread>()
        val messages = listOf(
            Message("pm_1", at(13, 20), naming(sizes, "sizes.md", "All sizes are in this file."), null),
            Message("pm_2", at(13, 21), naming(Target.Web("https://tides.example/harbour", null), "Tide tables", "Low water is at 15:40."), null), Message("pm_3", at(13, 22), longCode, null),
        )
        val page = page(listOf(Group(Side.Other, messages, at(13, 22))))
        looks("thread-links") { ThreadScreen(page, known, {}, {}) }
        screen({ ThreadScreen(page, known, {}) { led += it } }) {
            tapsWords("sizes.md")
            assertEquals(emptyList<ToThread>(), led)
            tapsWords("Tide tables")
            onNodeWithText("Code, log, 1240 lines", substring = true).performTouchInput { click(Offset(60.dp.toPx(), bottom - 20.dp.toPx())) }
            assertEquals(listOf(ToThread.Web(Target.Web("https://tides.example/harbour", null)), ToThread.Whole("pm_3", 2, emptyList())), led)
        }
    }

    @Test
    fun `near an end more is asked for, once`() {
        val heard = ArrayList<OnThread>()
        var now by mutableStateOf(page(moreOlder = true, moreNewer = true))
        screen({ ThreadScreen(now, known, { heard += it }) {} }) {
            waitForIdle()
            assertEquals(listOf(OnThread.Older, OnThread.Newer), heard.filter { it !is OnThread.AtEnd })
            now = page(moreOlder = true, moreNewer = true, reading = Reading.Older)
            waitForIdle()
            now = page(moreOlder = true, moreNewer = true)
            waitForIdle()
            assertEquals("the same ends are asked for once", 2, heard.count { it !is OnThread.AtEnd })
        }
    }

    @Test
    fun `it says whether the last message is in sight`() {
        val heard = ArrayList<OnThread>()
        screen({ ThreadScreen(page(long(80)), known, { heard += it }) {} }) {
            waitForIdle()
            assertTrue((heard.last { it is OnThread.AtEnd } as OnThread.AtEnd).on)
            onNodeWithText("Message 80 about the signs.").performTouchInput { down(center); moveBy(androidx.compose.ui.geometry.Offset(0f, 1200f)); advanceEventTime(500); up() }
            waitForIdle()
            assertFalse((heard.last { it is OnThread.AtEnd } as OnThread.AtEnd).on)
        }
    }

    /** The end of what was read isn't the end of the talk, so whoever reads there isn't carried along with what comes in below. */
    @Test
    fun `newer messages come in below and move nothing`() {
        var now by mutableStateOf(page(long(60), moreNewer = true))
        screen({ ThreadScreen(now, known, {}) {} }) {
            waitForIdle()
            val before = onNodeWithText("Message 58 about the signs.").getBoundsInRoot().top
            now = page(long(100), moreNewer = false)
            waitForIdle()
            assertEquals(before, onNodeWithText("Message 58 about the signs.").getBoundsInRoot().top)
        }
    }
}

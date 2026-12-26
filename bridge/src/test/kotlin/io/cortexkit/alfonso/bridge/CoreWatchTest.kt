package io.cortexkit.alfonso.bridge

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class CoreWatchTest {
    private val phone = FakePhone()

    private fun watch(restartedAt: Long? = null) = CoreWatch(phone, restartedAt).apply {
        front()
        opened()
    }

    @Test
    fun `a work loop that stands still for 40 seconds hangs, although answers come`() {
        val watch = watch()
        val hungSince = phone.awake()
        repeat(2) {
            phone.advance(20_000)
            watch.heard(hungSince)
            assertEquals(Verdict.Fine, watch.verdict())
        }
        phone.advance(1)
        watch.heard(hungSince)
        assertEquals(Verdict.Restart, watch.verdict())
    }

    @Test
    fun `an answer that has waited in the back carries an old time and means nothing`() {
        val watch = watch()
        val before = phone.awake()
        watch.back()
        assertNull("something wakes the app in the back", watch.due())
        phone.advance(3_600_000)
        assertEquals(Verdict.Fine, watch.verdict())
        watch.front()
        watch.heard(before)
        assertEquals(Verdict.Fine, watch.verdict())
        phone.advance(40_001)
        assertEquals("a hang after the return is still found", Verdict.Restart, watch.verdict())
    }

    @Test
    fun `a stopped core has two seconds to be gone, and between two cores nobody counts`() {
        val watch = watch()
        watch.stopped()
        phone.advance(2_000)
        watch.stopped()
        assertEquals(Verdict.Fine, watch.verdict())
        phone.advance(1)
        assertEquals(Verdict.Restart, watch.verdict())
        watch.closed()
        phone.advance(3_600_000)
        assertEquals(Verdict.Fine, watch.verdict())
        watch.opened()
        assertEquals(Verdict.Fine, watch.verdict())
    }

    @Test
    fun `the second time within ten minutes it gives up`() {
        fun verdict(since: Long): Verdict {
            val watch = watch(restartedAt = phone.steady() + 40_001 - since)
            phone.advance(40_001)
            return watch.verdict()
        }
        assertEquals(Verdict.GiveUp, verdict(599_999))
        assertEquals(Verdict.Restart, verdict(600_000))
    }
}

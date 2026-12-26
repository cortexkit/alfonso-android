package io.cortexkit.alfonso.chat

import io.cortexkit.alfonso.bridge.chat.Row
import io.cortexkit.alfonso.bridge.chat.Says
import java.time.Instant
import java.time.ZoneId
import java.time.ZoneOffset
import org.junit.Assert.assertEquals
import org.junit.Test

class DaysTest {
    private fun rows(vararg moments: String?): List<Row> = moments.mapIndexed { at, time -> row("r$at", Says.Now(null)).copy(at = time?.let { Instant.parse(it).toEpochMilli() }) }

    @Test
    fun `the first row of each day begins it, and none goes back to a day before`() {
        val rows = rows(null, "2026-12-21T17:18:00Z", "2026-12-21T23:59:59Z", null, "2026-12-20T09:00:00Z", "2026-12-22T00:00:00Z", null, "2026-12-21T23:00:00Z", "2026-12-22T10:00:00Z", "2026-12-24T08:00:00Z")
        assertEquals(setOf(1, 5, 9), daysOf(rows, ZoneOffset.UTC).keys)
        assertEquals(rows[5].at, daysOf(rows, ZoneOffset.UTC)[5])
        assertEquals(emptySet<Int>(), daysOf(rows(null, null), ZoneOffset.UTC).keys)
    }

    @Test
    fun `a day begins where the person is, also on the day with 25 hours`() {
        val rows = rows("2026-10-24T22:30:00Z", "2026-10-25T22:30:00Z", "2026-10-25T23:30:00Z")
        assertEquals(setOf(0, 2), daysOf(rows, ZoneId.of("Europe/Berlin")).keys)
        assertEquals(setOf(0, 1), daysOf(rows, ZoneOffset.UTC).keys)
    }

    @Test
    fun `no moment that a broken clock sends does any harm`() {
        val rows = listOf(Long.MIN_VALUE, 0, Long.MAX_VALUE, 5).map { rows(null)[0].copy(at = it) }
        assertEquals(setOf(0, 1, 2), daysOf(rows, ZoneOffset.UTC).keys)
    }
}

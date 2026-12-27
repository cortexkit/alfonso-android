package io.cortexkit.alfonso.words

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.time.Instant
import java.time.ZoneId
import java.util.Locale
import kotlin.random.Random

class AgesTest {
    private val now = Instant.parse("2026-12-23T14:06:00Z").toEpochMilli()

    private fun at(text: String) = Instant.parse(text).toEpochMilli()

    @Test
    fun `the steps are the iPhone's`() {
        val ages = listOf(
            -5 * MINUTE to "now", 0L to "now", 90 * SECOND - 1 to "now", 90 * SECOND to "1m ago", 2 * MINUTE - 1 to "1m ago", 5 * MINUTE to "5m ago",
            HOUR - 1 to "59m ago", HOUR to "1h ago", DAY - 1 to "23h ago", DAY to "1d ago", 40 * DAY to "40d ago",
        )
        for ((age, words) in ages) assertEquals(words, Finished.text(Ages.ago(now - age, now)))
        assertEquals("28m", Finished.text(Ages.short(now - 28 * MINUTE, now)))
        assertEquals("now", Finished.text(Ages.short(now, now)))
        assertEquals("just now", Finished.text(Ages.changed(now, now)))
        assertEquals("3h ago", Finished.text(Ages.changed(now - 3 * HOUR, now)))
    }

    @Test
    fun `what is left is never less than it says, and a deadline is never now`() {
        fun left(span: Long, seconds: Boolean = true) = Finished.text(Spans.countdown(now + span, now, seconds))
        assertEquals("1 s", left(1))
        assertEquals("40 s", left(40 * SECOND))
        assertEquals("1 min", left(59 * SECOND + 1))
        assertEquals("1 min", left(5 * SECOND, seconds = false))
        assertEquals("9 min", left(9 * MINUTE))
        assertEquals("1 h", left(59 * MINUTE + 1))
        assertEquals("2 h 5 min", left(2 * HOUR + 5 * MINUTE))
        assertEquals("24 h", left(24 * HOUR))
        assertNull(left(0))
        assertEquals("1m", Finished.text(Spans.until(now + 1, now)))
        assertEquals("1m", Finished.text(Spans.since(now - 1, now)))
        assertEquals("3h", Finished.text(Spans.until(now + 3 * HOUR, now)))
        assertEquals("2 hours, 5 minutes", Finished.text(Spans.inWords(now + 2 * HOUR + 5 * MINUTE + 59 * SECOND, now)))
        assertEquals("1 week", Finished.text(Spans.inWords(now + 7 * DAY + 3 * HOUR, now)))
        assertEquals("1 minute, 1 second", Finished.text(Spans.inWords(now + 61 * SECOND, now)))
    }

    @Test
    fun `a single unit inflects the complete expiration sentence without changing its next update`() {
        val endsIn = SpanForms(R.plurals.secret_ends_in_minutes, R.plurals.secret_ends_in_hours, R.plurals.secret_ends_in_days)
        val end = now + HOUR
        val exact = Spans.left(end, now, endsIn)!!
        val next = Spans.left(end, now + 1, endsIn)!!
        assertEquals("secret_ends_in_hours", Finished.keyOf(exact.words))
        assertEquals("Ends in 1 hour", Finished.text(exact))
        assertEquals(now + 1, exact.changesAt)
        assertEquals("secret_ends_in_minutes", Finished.keyOf(next.words))
        assertEquals("Ends in 59 min", Finished.text(next))
        assertEquals("Ends in 3 days", Finished.text(Spans.left(now + 3 * DAY, now, endsIn)))
    }

    @Test
    fun `clock times are as short as they can be`() {
        assertEquals("09:30", utc.point(at("2026-12-23T09:30:00Z"), now).text)
        assertEquals("Thu 09:30", utc.point(at("2026-12-17T09:30:00Z"), now).text)
        assertEquals("16 Dec", utc.point(at("2026-12-16T09:30:00Z"), now).text)
        assertEquals("28 Dec", utc.dayToCome(at("2026-12-28T09:30:00Z"), now).text)
        assertEquals("2 Jan 2027", utc.dayToCome(at("2027-01-02T09:30:00Z"), now).text)
    }

    /** The core of it: until the moment that was named, the words stay what they are, and at it they're others. */
    @Test
    fun `nothing changes before the moment that was named, and something does at it`() {
        val summer = Clock(ZoneId.of("Europe/Berlin"), Locale.UK) { if (it == "EEEjmm") "EEE HH:mm" else if (it == "jmm") "HH:mm" else "d MMM yyyy" }
        fun clock(way: (Long, Long) -> Clock.Written) = { at: Long, now: Long -> way(at, now).let { it.text to it.changesAt } }
        fun words(way: (Long, Long) -> Timed?) = { at: Long, now: Long -> way(at, now).let { Finished.text(it) to it?.changesAt } }
        val ways = mapOf(
            "ago" to words(Ages::ago), "short" to words(Ages::short), "changed" to words(Ages::changed),
            "countdown" to words { at, now -> Spans.countdown(at, now, seconds = true) },
            "countdown without seconds" to words { at, now -> Spans.countdown(at, now, seconds = false) },
            "until" to words(Spans::until), "since" to words(Spans::since), "in words" to words(Spans::inWords),
            "point" to clock(summer::point), "day to come" to clock(utc::dayToCome),
        )
        val random = Random(7)
        for ((name, way) in ways) repeat(20_000) {
            // Of any length, and often just at the edge of a step.
            val unit = listOf(1, SECOND, MINUTE, HOUR, DAY).random(random)
            val span = unit * random.nextLong(-100, 100) + random.nextLong(-2, 3)
            val (words, changesAt) = way(now + span, now)
            if (changesAt == null) return@repeat
            val case = "$name, $span ms from now: $words"
            assertTrue(case, changesAt > now)
            assertEquals(case, words, way(now + span, changesAt - 1).first)
            assertEquals(case, words, way(now + span, random.nextLong(now, changesAt)).first)
            assertNotEquals(case, words, way(now + span, changesAt).first)
        }
    }

    /** The cases of `rows/running.rs`, in which the words of all apps are decided. */
    @Test
    fun `a running call counts from its third second on`() {
        fun after(ran: Long) = Running.soFar(now, now + ran)
        val cases = listOf(
            -5_000L to null, 0L to null, 2_999L to null, 3_000L to "3 s", 12_900L to "12 s", 59_999L to "59 s", 60_000L to "1 m 00 s", 200_000L to "3 m 20 s", 3_599_999L to "59 m 59 s",
            3_600_000L to "1 h 00 m", 3_900_000L to "1 h 05 m", 90_000_000L to "25 h 00 m",
        )
        for ((ran, words) in cases) assertEquals("after $ran ms", words, after(ran).words?.let(Finished::text))
        assertEquals("nobody knows when it began", Running.SoFar(null, null), Running.soFar(0, now))
        for (ran in listOf(-5_000L, 0, 2_999, 3_000, 12_345, 59_999, 61_001, 3_599_500, 3_600_000, 3_723_456)) {
            val (words, changesAt) = after(ran)
            assertEquals("until then", words, after(changesAt!! - now - 1).words)
            assertNotEquals("and at it", words, after(changesAt - now).words)
        }
        for (began in listOf(Long.MIN_VALUE, 1L, Long.MAX_VALUE)) for (at in listOf(Long.MIN_VALUE, 0L, Long.MAX_VALUE)) Running.soFar(began, at)
    }

    @Test
    fun `one alarm is enough for a whole list`() {
        val moments = listOf(now - 3 * DAY, now - 10 * MINUTE - 20 * SECOND, now - 30 * SECOND)
        assertEquals("the second one is eleven minutes old first", now + 40 * SECOND, Ages.nextChange(moments, now))
        assertNull(Ages.nextChange(emptyList(), now))
        assertEquals(5L, earliest(null, 7, 5))
        assertNull(earliest(null, null))
    }

    @Test
    fun `no number that a broken clock sends does any harm`() {
        for (at in listOf(Long.MIN_VALUE, Long.MAX_VALUE, -1L, 0L)) for (now in listOf(Long.MIN_VALUE, Long.MAX_VALUE, now)) {
            for (timed in listOf(Ages.ago(at, now), Spans.countdown(at, now, true), Spans.until(at, now), Spans.since(at, now), Spans.inWords(at, now))) {
                Finished.text(timed)
            }
            utc.point(at, now)
            utc.dayToCome(at, now)
            utc.exactly(at, now)
        }
    }
}

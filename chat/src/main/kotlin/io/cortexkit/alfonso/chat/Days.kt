package io.cortexkit.alfonso.chat

import io.cortexkit.alfonso.bridge.chat.Row
import java.time.Instant
import java.time.ZoneId

/**
 * The rows above which the line of a day stands: the first one with a moment, and each one of a later day than all above it. A row of an earlier day
 * begins none, because the clocks of two computers never agree. One without a moment belongs to the day of what stands above it.
 *
 * A date is made once for each day and not for each row: a long chat has thousands of rows, and this is asked with each new one.
 *
 * @return the moment of each of these rows, by its place.
 */
internal fun daysOf(rows: List<Row>, zone: ZoneId): Map<Int, Long> {
    val begins = HashMap<Int, Long>()
    var nextDay = Long.MIN_VALUE
    for ((place, row) in rows.withIndex()) {
        val at = row.at ?: continue
        if (at < nextDay) continue
        begins[place] = at
        // A broken clock can name a day that has no next one.
        nextDay = Instant.ofEpochMilli(at).atZone(zone).toLocalDate().plusDays(1).atStartOfDay(zone).toInstant().takeIf { it <= LAST }?.toEpochMilli() ?: return begins
    }
    return begins
}

private val LAST: Instant = Instant.ofEpochMilli(Long.MAX_VALUE)

package io.cortexkit.alfonso.call

import org.webrtc.RTCStatsReport

/** How loud both sides were in the last tenth of a second. 1 is the loudest. */
internal data class Levels(val person: Double, val fonso: Double)

/**
 * Reads the levels out of WebRTC's own numbers, as the app on the iPhone does. So a side counts as heard at the same loudness
 * on both phones, and the person's level is that of the sound after the gate.
 */
internal fun levelsOf(report: RTCStatsReport): Levels {
    fun level(type: String) = report.statsMap.values
        .firstOrNull { it.type == type && it.members["kind"] == "audio" }
        ?.members?.get("audioLevel") as? Double ?: 0.0
    return Levels(person = level("media-source"), fonso = level("inbound-rtp"))
}

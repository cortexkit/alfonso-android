package io.cortexkit.alfonso.call

import android.content.pm.ServiceInfo
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test
import org.webrtc.RTCStats
import org.webrtc.RTCStatsReport

class SmallThingsTest {
    @Test
    fun theServiceSaysOnlyWhatThePhoneKnows() {
        val phone = ServiceInfo.FOREGROUND_SERVICE_TYPE_PHONE_CALL
        val microphone = ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE
        assertEquals("Android 10 refuses the other one", phone, serviceTypes(29))
        for (sdk in listOf(30, 34, 37)) assertEquals(phone or microphone, serviceTypes(sdk))
    }

    @Test
    fun levelsAreThoseOfTheSound() {
        fun stats(type: String, kind: String, level: Double?) =
            RTCStats(0, type, "$type-$kind", mapOf("kind" to kind) + if (level == null) emptyMap() else mapOf("audioLevel" to level))

        fun report(vararg stats: RTCStats) = RTCStatsReport(0, stats.associateBy { it.id })
        val both = report(
            stats("media-source", "video", null),
            stats("media-source", "audio", 0.25),
            stats("inbound-rtp", "video", 0.9),
            stats("inbound-rtp", "audio", 0.5),
            stats("outbound-rtp", "audio", 0.9),
        )
        assertEquals(Levels(person = 0.25, fonso = 0.5), levelsOf(both))
        assertEquals("before anybody is connected", Levels(0.0, 0.0), levelsOf(report()))
        assertEquals(Levels(0.0, 0.0), levelsOf(report(stats("inbound-rtp", "audio", null))))
    }

    @Test
    fun whatIsPrintedHoldsNoAddressAndNoWord() {
        val secret = "203.0.113.7 the upper path"
        val printed = listOf(
            Sdp(secret),
            Order.Connect(ONE, Sdp(secret)),
            Report.Offer(ONE, Sdp(secret)),
            Report.Provider(ONE, secret.toByteArray()),
        ).map(Any::toString)
        for (text in printed) {
            assertFalse(text, "203.0" in text)
            assertFalse(text, "upper" in text)
            assertFalse(text, secret.toByteArray().first().toString() + "," in text)
        }
    }
}

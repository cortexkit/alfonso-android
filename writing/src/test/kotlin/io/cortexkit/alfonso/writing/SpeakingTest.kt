package io.cortexkit.alfonso.writing

import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.Field
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnVoice
import io.cortexkit.alfonso.bridge.Refused
import io.cortexkit.alfonso.bridge.WritingField
import io.cortexkit.alfonso.bridge.voice.NotBegun
import io.cortexkit.alfonso.bridge.voice.RecordingId
import io.cortexkit.alfonso.voice.Hold
import io.cortexkit.alfonso.voice.HoldState
import io.cortexkit.alfonso.voice.RecordingEnd
import io.cortexkit.alfonso.voice.Why
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class SpeakingTest {
    private val core = PlayedCore()
    private val time = PlayedTime()
    private var isAllowed = true
    private val heard = ArrayList<String>()
    private val field = WritingField.Message(Field.Fonso(FonsoId("juniper")))
    private val its = Speaking(field, core, time, Hold(1f, 400) { isAllowed }) { heard += "saves" }.apply {
        screen = object : ForSpeaking {
            override fun tapped() = heard.plusAssign("tap")
            override fun asksForMicrophone() = heard.plusAssign("asks")
            override fun ticks() = heard.plusAssign("tick")
        }
    }

    private fun said() = core.all.map { ((it.kind as Kind.Voice).what)::class.simpleName }
    private fun down() = its.down(44, 44, time.now())
    private fun up() = its.up(20f, 20f, time.now())

    @Test
    fun `a tap is a tap, and holding records until the finger goes`() {
        down()
        time.goes(100)
        up()
        assertEquals(listOf("tap"), heard)
        heard.clear()
        down()
        time.goes(400)
        assertEquals("the words are with the core before it begins, because it needs the cursor", listOf("tick", "saves"), heard)
        time.goes(2_000)
        up()
        assertEquals(listOf("Begin", "LetGo"), said())
        assertEquals(HoldState.Idle, its.state)
    }

    @Test
    fun `away from the button letting go throws it away, and back on it it doesn't`() {
        down()
        time.goes(1_500)
        its.move(20f, -200f, time.now())
        assertEquals(true, (its.state as HoldState.Recording).letGoCancels)
        its.move(20f, 20f, time.now())
        assertEquals(false, (its.state as HoldState.Recording).letGoCancels)
        its.up(20f, -200f, time.now())
        assertEquals(listOf("Begin", "Discard"), said())
    }

    @Test
    fun `without the right to the microphone the first hold asks`() {
        isAllowed = false
        down()
        time.goes(400)
        assertEquals(listOf("asks"), heard)
        assertEquals(emptyList<String>(), said())
    }

    @Test
    fun `a strip that still stands makes the button shake`() {
        down()
        time.goes(400)
        val end = End.Refused(Refused.Voice(NotBegun.StripStands(RecordingId("before"))))
        core.answers<Kind.Voice>(end)
        assertEquals(1, its.shakes)
        assertEquals(HoldState.Idle, its.state)
        assertEquals(NotSpoken.Core(end), its.notSpoken)
        time.goes(Speaking.SAID_FOR)
        assertNull(its.notSpoken)
    }

    @Test
    fun `without a finger the two buttons end it, also when the app was made anew meanwhile`() {
        its.starts()
        time.goes(2_000)
        its.stops(its.recording!!)
        its.starts()
        its.cancels(its.recording!!)
        its.stops(RecordingId("of the app before"))
        its.cancels(RecordingId("of the app before"))
        assertEquals(listOf("Begin", "LetGo", "Begin", "Discard", "LetGo", "Discard"), said())
    }

    @Test
    fun `what ends it from outside ends the hold, and a call is said`() {
        down()
        time.goes(1_000)
        its.ended(RecordingEnd.NotBegun(Why.Call))
        assertEquals(HoldState.Idle, its.state)
        assertEquals(NotSpoken.Phone(Why.Call), its.notSpoken)
        up()
        assertEquals("the finger means nothing any more", listOf("Begin"), said())
    }

    @Test
    fun `Android takes the finger away, and what was said stays`() {
        down()
        time.goes(2_000)
        its.takenAway(time.now())
        assertEquals(listOf("Begin", "CutOff"), said())
    }
}

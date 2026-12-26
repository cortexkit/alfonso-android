package io.cortexkit.alfonso.call

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class MessagesTest {
    private class FakeChannel(override val name: String) : Channel {
        override var isOver = false
        var hasRoom = true
        val taken = mutableListOf<String>()
        var listener: Channel.Listener? = null
        var lettings = 0

        override fun listen(listener: Channel.Listener) {
            this.listener = listener
        }

        override fun send(message: ByteArray): Boolean {
            check(lettings == 0) { "it's let go of" }
            if (hasRoom) taken += String(message)
            return hasRoom
        }

        override fun letGo() {
            lettings++
        }

        fun says(message: String) = listener?.message(message.toByteArray())
    }

    private val heard = mutableListOf<String>()
    private var losses = 0
    private val told = mutableListOf<String>()

    private fun messages(kind: Kind) = Messages(kind, post = { it() }, hear = { heard += String(it) }, lost = { losses++ })

    private fun Messages.say(message: String) = say(message.toByteArray()) { told += message }

    /** The phone's own channel has the same name. It's only there for the offer. */
    @Test
    fun onlyTheChannelThatGoogleOpensCounts() {
        val messages = messages(Kind.Google)
        val ours = FakeChannel("events").also(messages::made)
        messages.say("before it's there")
        val another = FakeChannel("something").also(messages::opened)
        val googles = FakeChannel("events").also(messages::opened)
        val second = FakeChannel("events").also(messages::opened)
        googles.says("a")
        for (channel in listOf(ours, another, second)) {
            channel.says("not this")
            channel.isOver = true
            channel.listener?.changed()
        }
        messages.say("answer")
        assertEquals(listOf("a"), heard)
        assertEquals(listOf("before it's there", "answer"), googles.taken)
        assertEquals("nobody else gets a word", emptyList<String>(), ours.taken + another.taken + second.taken)
        assertEquals("only that one can lose the call", 0, losses)
        googles.isOver = true
        googles.listener!!.changed()
        assertEquals(1, losses)
    }

    @Test
    fun withOpenAiItIsTheOneThatThePhoneHasMade() {
        val messages = messages(Kind.OpenAi)
        val ours = FakeChannel("oai-events").also(messages::made)
        FakeChannel("oai-events").also(messages::opened).says("not this")
        ours.says("a")
        assertEquals(listOf("a"), heard)
    }

    @Test
    fun aChannelWithoutRoomGetsItsMessagesLaterAndInTheirOrder() {
        val messages = messages(Kind.Google)
        val googles = FakeChannel("events").also(messages::opened)
        messages.say("a")
        googles.hasRoom = false
        messages.say("b")
        messages.say("c")
        assertEquals("only what it has taken is told", listOf("a"), told)
        googles.listener!!.changed()
        assertEquals("still no room", listOf("a"), told)
        googles.hasRoom = true
        googles.listener!!.changed()
        assertEquals(listOf("a", "b", "c"), googles.taken)
        assertEquals(listOf("a", "b", "c"), told)
        googles.listener!!.changed()
        assertEquals("each one once", 3, googles.taken.size)
    }

    @Test
    fun oneThatIsOverWhenItComesIsLostAtOnce() {
        val messages = messages(Kind.Google)
        FakeChannel("events").apply { isOver = true }.also(messages::opened)
        assertEquals(1, losses)
    }

    @Test
    fun afterTheEndEachChannelIsLetGoOfOnce() {
        val messages = messages(Kind.Google)
        val channels = listOf(FakeChannel("events").also(messages::made), FakeChannel("events").also(messages::opened))
        channels.last().hasRoom = false
        messages.say("a")
        messages.letGo()
        messages.letGo()
        // WebRTC's own thread can be a little behind.
        val late = FakeChannel("events").also(messages::opened)
        channels.last().hasRoom = true
        channels.last().listener!!.changed()
        messages.say("b")
        assertTrue((channels + late).all { it.lettings == 1 && it.taken.isEmpty() })
        assertEquals(emptyList<String>(), told)
    }
}

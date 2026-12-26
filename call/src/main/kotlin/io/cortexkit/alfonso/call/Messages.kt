package io.cortexkit.alfonso.call

/** A channel for messages, as far as a call needs one. WebRTC calls the functions of [Listener] on a thread of its own. */
internal interface Channel {
    interface Listener {
        fun message(message: ByteArray)

        /** It has opened or closed, or it has room again. */
        fun changed()
    }

    val name: String

    /** It's closed, or about to be. */
    val isOver: Boolean

    /** Nothing that has come before is lost by listening late. */
    fun listen(listener: Listener)

    /** Whether it has taken the message. If not, the same one can go later. */
    fun send(message: ByteArray): Boolean

    fun letGo()
}

/** The name that the channel for messages has at each provider. */
internal val Kind.channel
    get() = when (this) {
        Kind.OpenAi -> "oai-events"
        Kind.Google -> "events"
    }

/**
 * The messages between the phone and a provider, over the one channel that counts.
 *
 * With OpenAI's voices that is the one that the phone has made. **Google opens one of its own with the same name,** and only that
 * one counts: the phone's is there because an offer without any channel would leave out channels altogether, and nobody reads it.
 *
 * @param post runs something on the thread of the calls. [made] belongs there, and so do [say] and [letGo]. [opened] and the
 *   channels' own calls come on WebRTC's threads.
 * @param hear and [lost] are called on WebRTC's threads.
 */
internal class Messages(
    private val kind: Kind,
    private val post: (() -> Unit) -> Unit,
    private val hear: (ByteArray) -> Unit,
    private val lost: () -> Unit,
) {
    private class Waiting(val message: ByteArray, val taken: () -> Unit)

    /** For the three below. **No channel is called while it's held:** WebRTC waits there for its other thread. */
    private val lock = Any()
    private val all = mutableListOf<Channel>()
    private var isGone = false
    private var ours: Channel? = null

    /** What no channel has taken yet, in its order. */
    private val waiting = ArrayDeque<Waiting>()

    /** The phone has made this one for its offer. */
    fun made(channel: Channel) = holds(channel, counts = kind == Kind.OpenAi)

    /** The provider has opened this one. */
    fun opened(channel: Channel) = holds(channel, counts = kind == Kind.Google && channel.name == kind.channel)

    private fun holds(channel: Channel, counts: Boolean) {
        val isOurs = synchronized(lock) {
            if (isGone) {
                null
            } else {
                all += channel
                val isFirst = counts && ours == null
                if (isFirst) ours = channel
                isFirst
            }
        }
        when (isOurs) {
            null -> quietly { channel.letGo() }
            true -> listenTo(channel)
            false -> Unit
        }
    }

    private fun listenTo(channel: Channel) {
        channel.listen(object : Channel.Listener {
            override fun message(message: ByteArray) = hear(message)

            override fun changed() = look(channel)
        })
        // It may have changed before anybody listened.
        look(channel)
    }

    /** It throws once the channel is let go of, and on WebRTC's thread that would end the app. */
    private fun look(channel: Channel) = quietly { if (channel.isOver) lost() else post(::goOn) }

    fun say(message: ByteArray, taken: () -> Unit) {
        waiting += Waiting(message, taken)
        goOn()
    }

    /** One that isn't taken stops all behind it. Otherwise the provider would hear them in another order. */
    private fun goOn() {
        val channel = synchronized(lock) { ours.takeUnless { isGone } } ?: return
        while (true) {
            val first = waiting.firstOrNull() ?: return
            var isTaken = false
            quietly { isTaken = channel.send(first.message) }
            if (!isTaken) return
            waiting.removeFirst()
            first.taken()
        }
    }

    fun letGo() {
        val left = synchronized(lock) {
            isGone = true
            all.toList().also { all.clear() }
        }
        waiting.clear()
        for (channel in left) quietly { channel.letGo() }
    }
}

package io.cortexkit.alfonso.call

import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.util.concurrent.CompletableFuture
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.sin
import org.webrtc.AudioTrack
import org.webrtc.DataChannel
import org.webrtc.DefaultVideoDecoderFactory
import org.webrtc.DefaultVideoEncoderFactory
import org.webrtc.IceCandidate
import org.webrtc.MediaConstraints
import org.webrtc.MediaStream
import org.webrtc.MediaStreamTrack
import org.webrtc.PeerConnection
import org.webrtc.PeerConnectionFactory
import org.webrtc.RtpTransceiver
import org.webrtc.SdpObserver
import org.webrtc.SessionDescription
import org.webrtc.VideoTrack
import org.webrtc.audio.JavaAudioDeviceModule

/** Both connections are in one phone. With this they also find each other when it has no network. */
internal fun everyNetwork() = PeerConnectionFactory.Options().apply { networkIgnoreMask = 0 }

/**
 * Something that sounds like talking: a tone that comes and goes and changes its height. WebRTC takes an even tone for the
 * humming of a machine and removes it.
 */
internal class Talk {
    private var at = 0L

    fun fill(buffer: ByteBuffer, rate: Int = 48_000) {
        val samples = buffer.duplicate().order(ByteOrder.nativeOrder()).apply { clear() }.asShortBuffer()
        while (samples.hasRemaining()) {
            val syllable = at * 5 / rate
            val height = 180 + 60 * (syllable % 4)
            val strength = if (syllable % 3 == 2L) 0.0 else 0.6
            samples.put((strength * Short.MAX_VALUE * sin(2 * PI * height * at / rate)).toInt().toShort())
            at++
        }
    }
}

/**
 * The provider of a voice, made of the same library in the same process. As Google, it opens a channel of its own and beside it some
 * that nobody may listen to. It answers an offer, can talk, send messages, hang up and
 * go away, and measures what it hears and sees. So no test needs a network or costs money.
 */
internal class MadeUpProvider(private val takesPictures: Boolean = true, private val kind: Kind = Kind.OpenAi) {
    @Volatile var isTalking = false
    @Volatile private var loudest = 0
    val pictures = AtomicInteger()
    @Volatile var pictureSize = 0 to 0

    private val sounds: JavaAudioDeviceModule
    private val factory: PeerConnectionFactory
    private val peer: PeerConnection

    /** The one that the phone has made. */
    private val phones = CompletableFuture<DataChannel>()

    /** The ones that Google opens. Only the first with the right name counts. */
    private val googles = mutableListOf<DataChannel>()
    private val channel get() = if (kind == Kind.Google) googles[1] else phones.get(30, TimeUnit.SECONDS)

    /** What the phone has said, over whichever channel. */
    val heard = CopyOnWriteArrayList<Pair<DataChannel, String>>()
    private val isGathered = CompletableFuture<Unit>()

    init {
        WebRtcConnection.loadLibrary(context)
        val talk = Talk()
        sounds = JavaAudioDeviceModule.builder(context)
            .setAudioBufferCallback { buffer, _, _, rate, _, at ->
                if (isTalking) talk.fill(buffer, rate)
                at
            }
            .createAudioDeviceModule()
        // The provider has no microphone of its own. What the callback writes takes its place.
        sounds.setAudioRecordEnabled(false)
        factory = PeerConnectionFactory.builder()
            .setOptions(everyNetwork())
            .setAudioDeviceModule(sounds)
            .setVideoEncoderFactory(DefaultVideoEncoderFactory(null, true, true))
            .setVideoDecoderFactory(DefaultVideoDecoderFactory(null))
            .createPeerConnectionFactory()
        val configuration = PeerConnection.RTCConfiguration(emptyList()).apply {
            sdpSemantics = PeerConnection.SdpSemantics.UNIFIED_PLAN
        }
        peer = factory.createPeerConnection(configuration, Events())!!
        // It listens without a loudspeaker: WebRTC then takes the sound out of the connection by itself.
        peer.setAudioPlayout(false)
    }

    /** Answers the offer, with all addresses. */
    fun answer(offer: Sdp): Sdp {
        wait { peer.setRemoteDescription(it, SessionDescription(SessionDescription.Type.OFFER, offer.text)) }
        peer.addTrack(factory.createAudioTrack("voice", factory.createAudioSource(MediaConstraints())), listOf("voice"))
        if (!takesPictures) {
            peer.transceivers.single { it.mediaType == MediaStreamTrack.MediaType.MEDIA_TYPE_VIDEO }
                .setDirection(RtpTransceiver.RtpTransceiverDirection.INACTIVE)
        }
        if (kind == Kind.Google) {
            for (name in listOf("something", "events", "events")) {
                googles += peer.createDataChannel(name, DataChannel.Init()).also { it.registerObserver(Ears(it)) }
            }
        }
        val answer = wait { peer.createAnswer(it, MediaConstraints()) }!!
        wait { peer.setLocalDescription(it, answer) }
        isGathered.get(30, TimeUnit.SECONDS)
        return Sdp(peer.localDescription.description)
    }

    fun say(message: String) = say(message, channel)

    /** Says it on every channel except the one that counts. */
    fun saysElsewhere(message: String) =
        (googles + phones.get(30, TimeUnit.SECONDS)).filter { it !== channel }.forEach { say(message, it) }

    /** What the phone has said over the channel that counts. The other ones must not have got anything. */
    fun heardOnlyThere(): List<String> {
        check(heard.all { it.first === channel }) { "it was said somewhere else" }
        return heard.map { it.second }
    }

    private fun say(message: String, channel: DataChannel) {
        waitUntil("the channel is open") { channel.state() == DataChannel.State.OPEN }
        channel.send(DataChannel.Buffer(ByteBuffer.wrap(message.toByteArray()), false))
    }

    /** Forgets what it has heard so far, listens for a while, and says how loud the loudest moment was. 1 is the loudest. */
    fun listen(milliseconds: Long = 1_500): Double {
        loudest = 0
        Thread.sleep(milliseconds)
        return loudest.toDouble() / Short.MAX_VALUE
    }

    /** How many pictures come in this time. */
    fun look(milliseconds: Long = 3_000): Int {
        val before = pictures.get()
        Thread.sleep(milliseconds)
        return pictures.get() - before
    }

    fun hangUp() = channel.close()

    fun goAway() {
        peer.dispose()
        factory.dispose()
        sounds.release()
    }

    private fun wait(begin: (SdpObserver) -> Unit): SessionDescription? {
        val done = CompletableFuture<SessionDescription?>()
        begin(object : SdpObserver {
            override fun onCreateSuccess(description: SessionDescription) { done.complete(description) }
            override fun onSetSuccess() { done.complete(null) }
            override fun onCreateFailure(reason: String?) { done.completeExceptionally(AssertionError(reason)) }
            override fun onSetFailure(reason: String?) { done.completeExceptionally(AssertionError(reason)) }
        })
        return done.get(30, TimeUnit.SECONDS)
    }

    private inner class Ears(private val channel: DataChannel) : DataChannel.Observer {
        override fun onMessage(buffer: DataChannel.Buffer) {
            heard += channel to Charsets.UTF_8.decode(buffer.data).toString()
        }

        override fun onStateChange() = Unit
        override fun onBufferedAmountChange(before: Long) = Unit
    }

    private inner class Events : PeerConnection.Observer {
        override fun onTrack(transceiver: RtpTransceiver) {
            when (val track = transceiver.receiver.track()) {
                is AudioTrack -> track.addSink { data, _, _, _, _, _ ->
                    val samples = data.duplicate().order(ByteOrder.nativeOrder()).apply { rewind() }.asShortBuffer()
                    while (samples.hasRemaining()) loudest = maxOf(loudest, abs(samples.get().toInt()))
                }
                is VideoTrack -> track.addSink { frame ->
                    pictureSize = frame.rotatedWidth to frame.rotatedHeight
                    pictures.incrementAndGet()
                }
            }
        }

        override fun onDataChannel(channel: DataChannel) {
            channel.registerObserver(Ears(channel))
            phones.complete(channel)
        }

        override fun onIceGatheringChange(state: PeerConnection.IceGatheringState) {
            if (state == PeerConnection.IceGatheringState.COMPLETE) isGathered.complete(Unit)
        }

        override fun onSignalingChange(state: PeerConnection.SignalingState) = Unit
        override fun onIceConnectionChange(state: PeerConnection.IceConnectionState) = Unit
        override fun onIceConnectionReceivingChange(isReceiving: Boolean) = Unit
        override fun onIceCandidate(candidate: IceCandidate) = Unit
        override fun onIceCandidatesRemoved(candidates: Array<out IceCandidate>) = Unit
        override fun onAddStream(stream: MediaStream) = Unit
        override fun onRemoveStream(stream: MediaStream) = Unit
        override fun onRenegotiationNeeded() = Unit
    }
}

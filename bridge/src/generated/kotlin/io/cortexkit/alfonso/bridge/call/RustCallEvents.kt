// Made by rust/phone-mirror from rust/phone-call/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.call

import io.cortexkit.alfonso.bridge.Bytes

/**
 * One start of a camera, from `Action::StartCamera` to its end. Turning to the other camera is a start of its own. Only
 * this crate gives out numbers; whoever does the action keeps the number and says it in the answer. The same holds for
 * [CloseId] and [SayId].
 */
@JvmInline
value class CameraId(val number: Long)

/** One `Action::Close`, from there to `Event::Closed`. */
@JvmInline
value class CloseId(val number: Long)

/** One `Action::Say`, from there to `Event::Told`. A message that goes again over a new connection has a new number. */
@JvmInline
value class SayId(val number: Long)

/** Whose voices speak. Both kinds of calls are the same for the person, and very different for the phone. */
enum class Kind {
    /** OpenAI's (`openai_live`). The computer listens in, so the phone carries sound and pictures and nothing else. */
    OpenAi,

    /**
     * Google's (`gemini_live`). The phone alone is connected, so it also carries what the voice asks, what it's told,
     * what was said and what it costs.
     */
    Google,
}

/**
 * WebRTC's description of one side: an offer or an answer. It holds network addresses, so `Debug` only says how long it
 * is.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class Sdp(val text: String) {
    override fun toString() = "Sdp(..)"
}

/**
 * Something that the provider or a watch has said, or that the phone says to the provider, as it is on the line. It can
 * hold words of the call, so `Debug` only says how long it is.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class Message(val bytes: Bytes) {
    override fun toString() = "Message(..)"
}

/** The two who talk. */
enum class Side {
    /** The person. */
    Person,

    /** The voice that speaks for the Fonso. */
    Fonso,
}

/** One of the phone's two cameras. */
enum class Lens {
    /** The one at the back. A call begins with it. */
    Back,

    /** The one beside the screen. */
    Front,
}

/** Why Android doesn't let a call begin. */
enum class Hindrance {
    /** The person hasn't allowed the microphone. */
    Microphone,

    /** Android itself has refused the call or its service in the foreground. */
    System,
}

/** Why there's no picture although the person has tapped the camera. */
enum class CameraTrouble {
    /** The person hasn't allowed the camera. */
    Denied,

    /** It couldn't start, or it has stopped by itself. */
    Failed,
}

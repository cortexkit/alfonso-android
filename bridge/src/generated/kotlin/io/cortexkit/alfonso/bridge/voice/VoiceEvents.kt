// Made by rust/phone-mirror from rust/phone-voice/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.voice

/** A recording, and the name of its file in the app's folder. A new UUID for each one fits. */
@JvmInline
value class RecordingId(val text: String)

/** Why nothing is recorded. */
sealed interface NotBegun {
    /** The microphone is used by this recording, in another field. */
    data class Records(val recording: RecordingId) : NotBegun

    /**
     * A strip stands in this field for this recording. What was said there isn't thrown away for a new one, so the
     * person decides about it first.
     */
    data class StripStands(val recording: RecordingId) : NotBegun

    /** There is a recording with this id already. */
    data object IdInUse : NotBegun
}

/** What stands in place of a field. */
sealed interface Strip {
    /**
     * It's being recorded. The line that moves and the time belong to this recording alone, so with another id both
     * begin with nothing.
     */
    data class Recording(
        /** The recording. */
        val id: RecordingId,
        /** Since this moment of the steady clock. */
        val since: Long,
    ) : Strip

    /** It's being turned into text, with "Cancel". */
    data class Working(val recording: RecordingId) : Strip

    /** The recording has stopped before anybody let go, with "Discard" and "Use it". */
    data class Stopped(
        /** The recording. */
        val id: RecordingId,
        /** Why. */
        val why: io.cortexkit.alfonso.bridge.voice.Stopped,
    ) : Strip

    /** It couldn't be turned into text, with "Discard" and what `Failure::offers` says. */
    data class Failed(
        /** The recording. */
        val id: RecordingId,
        /** Why. */
        val failure: Failure,
    ) : Strip
}

/** Why a recording waits for the person. */
enum class Stopped {
    /** Something came in between. */
    CutOff,

    /** The app has ended. */
    AppEnded,
}

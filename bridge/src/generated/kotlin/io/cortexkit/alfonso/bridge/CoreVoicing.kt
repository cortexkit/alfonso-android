// Made by rust/phone-mirror from rust/phone-core/src/voicing/mod.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.voice.RecordingId

/**
 * What the person does with a voice message, and what the recorder says about it. Each one gets a reply at once, and
 * what comes of it stands in [View.Fields].
 */
sealed interface OnVoice {
    /**
     * The person holds the button, or has chosen its action with TalkBack. The app has the microphone's permission, and
     * no call is on.
     *
     * With [End.Done], the order to record is on its way. [Refused.Voice] says why nothing is recorded, and
     * [Refused.NotNow] that the field has no button now.
     */
    data class Begin(
        /** The new recording, and the name of its file: a new UUID. */
        val recording: RecordingId,
        /** The field, one of [FieldsFacts.fields]. */
        val field: WritingField,
        /**
         * Where the cursor is, in UTF-16 units, for a field of a question or a note. `null` for the end. A message has
         * it from the last [Kind.Draft], so save that one first.
         */
        val cursor: Long?,
    ) : OnVoice

    /**
     * The finger has let go on the button, or the person has tapped "Stop". The same after ten minutes with the finger
     * on the button; with the finger away from it, those end it as [OnVoice.CutOff]. The recorder counts them by the
     * sound. If it says nothing, the core ends the recording two seconds later, and offers it.
     */
    data class LetGo(val recording: RecordingId) : OnVoice

    /**
     * Something came in between: a call, a sheet, another app that wants the microphone, a full storage, or the app has
     * left the screen.
     */
    data class CutOff(val recording: RecordingId) : OnVoice

    /** The microphone couldn't begin, and nothing is in the file. */
    data class NoMicrophone(val recording: RecordingId) : OnVoice

    /**
     * The recorder is off, and the file is closed with everything in it. **To be said for each recording that has
     * begun,** however it has ended: before that, nobody reads the file.
     */
    data class IsOff(val recording: RecordingId) : OnVoice

    /** The finger has let go away from the button, or the person has tapped "Cancel" or "Discard". */
    data class Discard(val recording: RecordingId) : OnVoice

    /** The person has tapped "Use it" or "Try again". */
    data class Use(val recording: RecordingId) : OnVoice
}

/** What Android's recorder has to do. */
sealed interface RecorderOrder {
    /**
     * Record into this new file, as WAV with 16,000 samples a second, 16 bits and one channel. The 44 bytes of the
     * header come first, whatever is in their numbers, and the sound is written while it runs.
     */
    data class Record(
        /** The recording. */
        val recording: RecordingId,
        /** Where the file lies. Nobody but the core deletes it. */
        val file: String,
    ) : RecorderOrder

    /** The microphone goes off, if it's still on. The answer is [OnVoice.IsOff]. */
    data class Stop(val recording: RecordingId) : RecorderOrder
}

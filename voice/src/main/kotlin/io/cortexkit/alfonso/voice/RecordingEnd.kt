package io.cortexkit.alfonso.voice

/** What has become of a recording. It names neither the file nor anything that was said, so it may stand in a record. */
sealed interface RecordingEnd {
    /** The file is finished and stays. After [Why.Asked] it can be without any sound, when the microphone was slower than the person. */
    data class Kept(val why: Why) : RecordingEnd

    /** Nothing was recorded, and there is no new file. */
    data class NotBegun(val why: Why) : RecordingEnd

    /** Somebody called [Running.discard]. The file is deleted. */
    data object Discarded : RecordingEnd
}

/** Why a recording has ended, or why none has begun. */
sealed interface Why {
    /** Somebody called [Running.stop]. */
    data object Asked : Why

    /** It has the [longest length][LONGEST]. */
    data object TimeIsUp : Why

    /** The phone rings, or somebody is in a call. */
    data object Call : Why

    /** Something else has the microphone, and Android gives us only silence. */
    data object MicrophoneTaken : Why

    /** Another app wants to be the only one that is heard. */
    data object SoundTaken : Why

    /** The app isn't on the screen any more. */
    data object LeftScreen : Why

    /** The phone's storage is full, but for the little that the app needs for itself. */
    data object StorageFull : Why

    /** The microphone doesn't go on, or gives nothing any more. */
    data object MicrophoneFails : Why

    /** The permission is missing. [MicrophonePermission] says what helps. */
    data object NotAllowed : Why

    /** This device has no microphone. */
    data object NoMicrophone : Why

    /** Another recording is running. It goes on. */
    data object AnotherRuns : Why

    /** There is a file with this name already. It stays as it is. */
    data object FileExists : Why

    /** Anything else. [exception] is the name of a class, for the record. Its message is left out, because it can contain names. */
    data class Other(val exception: String) : Why
}

/** Thrown inside of this module by whatever knows why it can't go on. */
internal class Hindrance(val why: Why) : Exception()

internal fun whyOf(e: Throwable): Why = (e as? Hindrance)?.why ?: Why.Other(e.javaClass.name)

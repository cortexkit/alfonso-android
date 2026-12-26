package io.cortexkit.alfonso.viewer.video

/** How a [VideoView] stands. */
sealed interface VideoState {
    /** No video is open. */
    data object Closed : VideoState

    /** The first picture and the length aren't known yet. The bytes for it may still be on their way. */
    data object Loading : VideoState

    data object Playing : VideoState

    /** It stands at a picture until the person taps. */
    data object Standing : VideoState

    /** It should play, but has stood still for want of bytes for five seconds. It goes on by itself when they come. */
    data object Waiting : VideoState

    /** It has come to its end. A tap plays it from the start. */
    data object Ended : VideoState

    data class NotPlayable(val why: Why) : VideoState

    /** The bytes won't come, or they are the wrong ones. */
    data object StoppedLoading : VideoState

    enum class Why {
        /** This phone doesn't know this kind of file, or can't decode its picture. Another app may be able to. */
        UnknownKind,

        /** It has sound and nothing to look at. Android's player also hides a picture of a kind that it has never heard of. */
        NoPicture,

        /** The file is damaged. */
        Broken,
    }
}

/** Where a person is in a video, to be written down by the page around. */
data class VideoPlace(
    /** In milliseconds from the start. */
    val at: Long = 0,
    /** Whether it plays from there by itself. */
    val plays: Boolean = true,
) {
    /** For the page around to keep. [read] understands it. */
    fun written(): String = "$at $plays"

    companion object {
        /** What [written] has made, or null when it's anything else. */
        fun read(written: String?): VideoPlace? {
            val parts = written?.split(' ')?.takeIf { it.size == 2 } ?: return null
            val at = parts[0].toLongOrNull()?.takeIf { it >= 0 } ?: return null
            return VideoPlace(at, parts[1].toBooleanStrictOrNull() ?: return null)
        }
    }
}

/** Everything that decides the state, put together in one place. */
internal data class VideoFacts(
    /** The player knows the video, now or before it was taken away while nobody looked. */
    val isKnown: Boolean = false,
    /** The person wants it to play. */
    val wanted: Boolean = false,
    val hasEnded: Boolean = false,
    /** It stands still for want of bytes. */
    val isStarved: Boolean = false,
    /** One of the two last states. Nothing leads out of it. */
    val trouble: VideoState? = null,
) {
    val state: VideoState
        get() = when {
            trouble != null -> trouble
            !isKnown -> VideoState.Loading
            hasEnded -> VideoState.Ended
            !wanted -> VideoState.Standing
            isStarved -> VideoState.Waiting
            else -> VideoState.Playing
        }
}

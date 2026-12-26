package io.cortexkit.alfonso.scan

/** What the camera of a [Scanner] is doing. */
sealed interface ScannerState {
    /** The camera is off, because the page hasn't started the scanner or isn't in front. */
    data object Off : ScannerState

    /** The camera is being opened. On a cheap phone that takes a second or two. */
    data object Opening : ScannerState

    /** The camera is on and every picture is searched for a code. */
    data class Looking(
        /** Whether the phone has a light for [Scanner.light]. */
        val hasLight: Boolean,
    ) : ScannerState

    /** The permission is missing. [CameraPermission] says what helps. After it was given, start the scanner again. */
    data object NotAllowed : ScannerState

    /**
     * The phone has no camera, or its owner has forbidden all apps to use it. The page says: "This device has no
     * camera. Paste the code instead."
     */
    data object NoCamera : ScannerState

    /**
     * Something else holds the camera, or it doesn't answer. The page says: "The camera isn't free. Close the app that
     * uses it." As soon as it's free, the scanner goes on by itself.
     */
    data object NotFree : ScannerState
}

/** For trying out a phone: one picture that was searched. */
data class SearchedPicture(val width: Int, val height: Int, val milliseconds: Long)

package io.cortexkit.alfonso.files

/**
 * A file in the app's own folder. When it's a photo that a person has picked, it can still say where it was taken,
 * so it can't be sent like this: only a [ReadyFile] can.
 */
data class KeptFile(
    /** Our name for it, below `files/outgoing/`. It says nothing about the content. */
    val name: String,
    /** The name that the person knows. */
    val shownName: String,
    /** The type, for example `image/jpeg`. */
    val type: String,
    val size: Long,
    /** SHA-256 in small hexadecimal letters. */
    val sha256: String,
    /** In points, as a person sees the picture. Null when the file isn't a picture that Android can read. */
    val width: Int?,
    val height: Int?,
    /** False when the other app has given no name, and [shownName] is one of ours. */
    val isNamed: Boolean = true,
) {
    /** For a file that goes to the computer exactly as it is. A photo has to go through [OutgoingFiles.makeAnew] instead. */
    fun asItIs() = ReadyFile(this)
}

/** A file that may be sent. Only its name may ever be given to an upload. */
@ConsistentCopyVisibility
data class ReadyFile internal constructor(val file: KeptFile)

/** What became of one file that a person has picked. */
sealed interface KeepResult {
    data class Kept(val file: KeptFile) : KeepResult

    /** Nothing of it was kept. */
    data class NotKept(val why: Trouble) : KeepResult
}

/** What became of a photo. */
sealed interface PhotoResult {
    /** A new file beside the old one, which stays until [OutgoingFiles.delete]. */
    data class MadeAnew(
        val photo: ReadyFile,
        /**
         * The picture moved, and the chat doesn't take it like that, or it had said where it was taken. The page says so: "Only the
         * first picture is sent."
         */
        val onlyFirstPicture: Boolean,
    ) : PhotoResult

    /** The picture moves, and the chat takes it as it is. So it's still the old file. It doesn't say where it was taken. */
    data class AsItIs(val picture: ReadyFile) : PhotoResult

    /** Android can't read it, or the chat takes neither JPEG nor PNG. So the old file goes as a file. It doesn't say where it was taken. */
    data class NotAsPhoto(val file: ReadyFile) : PhotoResult

    data class NotMade(val why: Trouble) : PhotoResult
}

/** Why something didn't work. */
sealed interface Trouble {
    /** The file is gone, or its app has stopped giving it. */
    data object Gone : Trouble

    /** Android or the other app doesn't let us read it. */
    data object NotAllowed : Trouble

    data object TooLarge : Trouble

    /** The phone's storage is full. */
    data object NoSpace : Trouble

    /** The photo doesn't fit into the memory, at half its size either. */
    data object NoMemory : Trouble

    /** The picture says where it was taken, or may say it, and it can't be made anew without that. So it isn't given away. */
    data object SaysPlace : Trouble

    /** Anything else. [exception] is the name of a class, for the record. Its message is left out, because it can contain names. */
    data class Other(val exception: String) : Trouble
}

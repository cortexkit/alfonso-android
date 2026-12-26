package io.cortexkit.alfonso.exchange

/** At most so many files go with one share. */
private const val MOST_FILES = 4

/**
 * What another app has put into its [android.content.Intent], before anybody has thought about it. Any app can fill it with anything.
 *
 * @property type what the app calls all of it, for example `image/jpeg`. It can be wrong.
 * @property title `EXTRA_SUBJECT`.
 * @property texts `EXTRA_TEXT`: one text, or several from some apps.
 * @property files `EXTRA_STREAM`.
 * @property textsOfClip the texts in its `ClipData`. That has all of it once more, and some apps write it only there.
 * @property filesOfClip the same for [files].
 * @property target the Fonso that was tapped in Android's own sheet. An app can make that up, too, so it only chooses it.
 */
internal class GivenByApp(
    val type: String?,
    val title: String?,
    val texts: List<String>,
    val files: List<Address>,
    val textsOfClip: List<String> = emptyList(),
    val filesOfClip: List<Address> = emptyList(),
    val target: String? = null,
)

/** What is to be shared. */
internal sealed interface ToSend {
    /** @property files those that may not be read are among them, because a share never goes with less than was given. */
    data class Things(val words: SharedWords, val files: List<Address>) : ToSend
    data class TooMany(val arePhotos: Boolean) : ToSend
    data object Nothing : ToSend
}

internal fun GivenByApp.toSend(): ToSend {
    // Android itself writes everything into the clip, too, and an app can name one file twice.
    val files = this.files.ifEmpty { filesOfClip }.distinct()
    val words = SharedWords(title, texts.ifEmpty { textsOfClip })
    return when {
        files.size > MOST_FILES -> ToSend.TooMany(arePhotos = type?.startsWith("image/", ignoreCase = true) == true)
        files.isEmpty() && words.isEmpty -> ToSend.Nothing
        else -> ToSend.Things(words, files)
    }
}

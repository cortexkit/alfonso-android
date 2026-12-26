// Made by rust/phone-mirror from rust/phone-wire/src/pages.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/**
 * A file that a page names and that isn't in its bundle. Its path is only for the person: it can be an address on the
 * web or lead out of the page's folder, and that's often why it was left out.
 */
data class PageOmission(
    /** What the page has named. */
    val path: String,
    /** Why it was left out. */
    val reason: OmissionReason,
)

/** Why a file isn't in a bundle. */
sealed interface OmissionReason {
    /** The Fonso may not read it. */
    data object Denied : OmissionReason

    /** It isn't there. */
    data object Missing : OmissionReason

    /** It doesn't hang on the question. */
    data object NotInAttachment : OmissionReason

    /** It's no file in the page's folder. */
    data object NotRelative : OmissionReason

    /** It's too large. */
    data object OverFileLimit : OmissionReason

    /** The page was already too large. */
    data object OverTotalLimit : OmissionReason

    /** The page already had too many files. */
    data object OverCountLimit : OmissionReason

    /** It's named by a file that is itself named by another. */
    data object DepthLimit : OmissionReason

    /** Reading it took too long. */
    data object Deadline : OmissionReason

    /** It's on the web. The page itself can load it if it may use the network. */
    data object Remote : OmissionReason

    /** The file from which the page was made can't be found any more, so nothing beside it was read. */
    data object SourceMissing : OmissionReason

    /** That file has changed since. */
    data object SourceChanged : OmissionReason

    /** Nobody can read the files of the page's Fonso just now. */
    data object SourceUnavailable : OmissionReason

    /** A word that this app doesn't know, as it came. */
    data class Other(val word: String) : OmissionReason
}

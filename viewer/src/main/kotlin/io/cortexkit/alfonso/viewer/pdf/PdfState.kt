package io.cortexkit.alfonso.viewer.pdf

/** How a [PdfView] stands. After every state from [NeedsPassword] on, the view is empty and stays so until the next `open`. */
sealed interface PdfState {
    /** No PDF is open. */
    data object Closed : PdfState

    /** The PDF is being opened. */
    data object Opening : PdfState

    /** The pages are there. */
    data class Open(
        val pages: Int,
        /** How many pages the reading has met that can't be read. Their sheets stay white, so the page around has to say it. */
        val unreadable: Int,
    ) : PdfState

    /** It's locked with a password. */
    data object NeedsPassword : PdfState

    /** It isn't a PDF, whatever its name says, or it's too damaged to find any page. */
    data object NotAPdf : PdfState

    /** It's a PDF without a single page. */
    data object NoPages : PdfState

    /** The process that reads it has ended while it worked, and a second one, too. */
    data object Died : PdfState

    /** The process that reads it took longer than ten seconds for one piece of work, and so did a second one. */
    data object Hung : PdfState
}

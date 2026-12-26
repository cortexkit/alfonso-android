package io.cortexkit.alfonso.viewer.pdf

/**
 * Whether a new process may have a try after one has ended or hung: one, and not more.
 *
 * The try is there again as soon as the very work that failed has been done. Only that shows that the file wasn't the
 * reason. If any other success counted, a page that kills each process would be tried forever, because the page before
 * it can always be drawn.
 */
internal class Tries {
    private var failed: Any? = null

    /** Measuring pages that nobody looks at isn't worth a try. After its first failure it's left alone. */
    var mayMeasureAhead = true
        private set

    fun mayTryAgain(work: PdfWork): Boolean {
        if (work is PdfWork.Measure && work.isAhead) {
            mayMeasureAhead = false
            return true
        }
        if (failed != null) return false
        failed = work
        return true
    }

    fun done(work: PdfWork) {
        if (work == failed) failed = null
    }
}

/** What the other process is asked for. */
internal sealed interface PdfWork {
    data object Open : PdfWork

    /** [isAhead]: nobody looks at these pages yet. */
    data class Measure(val from: Int, val isAhead: Boolean) : PdfWork

    data class Draw(val piece: Piece) : PdfWork
}

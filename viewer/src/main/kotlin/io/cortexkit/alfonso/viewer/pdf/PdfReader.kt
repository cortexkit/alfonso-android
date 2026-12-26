package io.cortexkit.alfonso.viewer.pdf

import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.os.ParcelFileDescriptor

/** Has one PDF read by one process after the other: when one ends or hangs, a second one gets the same work once more. */
internal class PdfReader(
    private val context: Context,
    private val file: ParcelFileDescriptor,
    private val service: () -> Intent,
    private val listener: Listener,
) {
    interface Listener {
        /** The PDF is open. Said once. */
        fun onPages(pages: Int)
        fun onMeasured(from: Int, sizes: IntArray)

        /** Null when the page can't be read. */
        fun onDrawn(piece: Piece, picture: Bitmap?, milliseconds: Long)

        /** The work before is done, or it was lost. What is needed now can be asked for. */
        fun onFree()

        /** It has ended for good with one of the states from [PdfState.NeedsPassword] on. */
        fun onGivenUp(state: PdfState)
    }

    private val tries = Tries()
    private var process: PdfProcess? = null
    private var work: PdfWork? = null
    private var pages = -1

    val isFree get() = work == null
    val mayMeasureAhead get() = tries.mayMeasureAhead

    // For work that is given while no process is there, because Android has ended it while there was nothing to do.
    private var next: (() -> Unit)? = null

    fun open() {
        work = PdfWork.Open
        startProcess()
    }

    fun measure(from: Int, isAhead: Boolean) = ask(PdfWork.Measure(from, isAhead)) { it.measure(from) }

    fun draw(piece: Piece, part: Part) = ask(PdfWork.Draw(piece)) { it.draw(piece, part) }

    private fun ask(new: PdfWork, how: (PdfProcess) -> Unit) {
        val running = process
        if (running == null) {
            work = PdfWork.Open
            next = { ask(new, how) }
            startProcess()
        } else {
            work = new
            how(running)
        }
    }

    fun close() {
        process?.end()
        process = null
    }

    private fun startProcess() {
        process = PdfProcess(context, service(), file, answers()).also { it.start() }
    }

    private fun answers() = object : PdfProcess.Listener {
        override fun onOpened(pages: Int) {
            val isFirst = this@PdfReader.pages < 0
            when {
                pages == NEEDS_PASSWORD -> giveUp(PdfState.NeedsPassword)
                // The same file has the same number of pages, unless somebody writes into it.
                pages < 0 || !isFirst && pages != this@PdfReader.pages -> giveUp(PdfState.NotAPdf)
                pages == 0 -> giveUp(PdfState.NoPages)
                else -> {
                    this@PdfReader.pages = pages
                    finished()
                    if (isFirst) listener.onPages(pages)
                    val waiting = next
                    next = null
                    if (waiting != null) waiting() else listener.onFree()
                }
            }
        }

        override fun onMeasured(from: Int, sizes: IntArray) {
            // An empty answer would be asked for again without an end.
            if (sizes.size < 2) {
                close()
                return onEnd(hung = false)
            }
            finished()
            listener.onMeasured(from, sizes)
            listener.onFree()
        }

        override fun onDrawn(piece: Piece, picture: Bitmap?, milliseconds: Long) {
            finished()
            listener.onDrawn(piece, picture, milliseconds)
            listener.onFree()
        }

        override fun onEnd(hung: Boolean) {
            process = null
            next = null
            // Without work it's no failure of the file. The next work starts a new process.
            val lost = work ?: return
            if (!tries.mayTryAgain(lost)) return giveUp(if (hung) PdfState.Hung else PdfState.Died)
            work = null
            if (pages < 0) open() else listener.onFree()
        }
    }

    private fun finished() {
        work?.let(tries::done)
        work = null
    }

    private fun giveUp(state: PdfState) {
        close()
        work = null
        listener.onGivenUp(state)
    }
}

package io.cortexkit.alfonso.viewer

import android.app.Activity
import android.graphics.Color
import android.os.Bundle
import android.view.View
import android.widget.FrameLayout
import io.cortexkit.alfonso.viewer.pdf.PdfPlace
import io.cortexkit.alfonso.viewer.pdf.PdfState
import io.cortexkit.alfonso.viewer.pdf.PdfView
import io.cortexkit.alfonso.viewer.video.VideoBytes
import io.cortexkit.alfonso.viewer.video.VideoPlace
import io.cortexkit.alfonso.viewer.video.VideoState
import io.cortexkit.alfonso.viewer.video.VideoView
import java.io.File
import java.util.concurrent.CopyOnWriteArrayList

/**
 * A page around one of the two views. Like a real page it writes the place down when it goes, opens the file again when
 * it's made anew, and forgets to close anything.
 */
class ViewerPage : Activity() {
    lateinit var around: FrameLayout
    var pdf: PdfView? = null
    var video: VideoView? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        around = FrameLayout(this).apply { setBackgroundColor(Color.GRAY) }
        setContentView(around)
        savedInstanceState?.getString("place")?.let { place ->
            openPdf?.let { showPdf(it, PdfPlace.read(place)!!) }
            openVideo?.let { (bytes, length) -> showVideo(bytes, length, VideoPlace.read(place)!!) }
        }
        // Only when all of it is there, because the tests wait for it on another thread.
        page = this
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putString("place", pdf?.place?.written() ?: video?.place?.written())
    }

    private fun show(view: View) {
        around.removeAllViews()
        around.addView(view)
    }

    internal fun showPdf(file: File, place: PdfPlace = PdfPlace(), prepare: PdfView.() -> Unit = {}): PdfView {
        video = null
        openVideo = null
        openPdf = file
        pdfStates.clear()
        return PdfView(this).also {
            pdf = it
            it.listener = object : PdfView.Listener {
                override fun onState(state: PdfState) {
                    pdfStates += state
                }
            }
            it.prepare()
            show(it)
            it.open(file.readOnly(), place)
        }
    }

    fun showVideo(bytes: VideoBytes, length: Long, place: VideoPlace = VideoPlace()): VideoView {
        pdf = null
        openPdf = null
        openVideo = bytes to length
        videoStates.clear()
        return VideoView(this).also {
            video = it
            it.listener = VideoView.Listener(videoStates::add)
            show(it)
            it.open(bytes, length, place)
        }
    }

    companion object {
        @Volatile var page: ViewerPage? = null
        private var openPdf: File? = null
        private var openVideo: Pair<VideoBytes, Long>? = null
        val pdfStates = CopyOnWriteArrayList<PdfState>()
        val videoStates = CopyOnWriteArrayList<VideoState>()
    }
}

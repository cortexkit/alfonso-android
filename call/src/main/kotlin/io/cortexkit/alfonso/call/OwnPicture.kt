package io.cortexkit.alfonso.call

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.SurfaceTexture
import android.os.Handler
import android.os.Looper
import android.view.TextureView
import java.util.concurrent.CopyOnWriteArraySet
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import org.webrtc.EglBase
import org.webrtc.EglRenderer
import org.webrtc.GlRectDrawer
import org.webrtc.VideoFrame

/** Where the pictures of the camera go on their way to the views that show them to the person. */
internal class OwnPicture {
    /** The camera that is on: its place in the graphics memory, and whether it looks at the person. */
    class Source(val graphics: EglBase.Context, val isMirrored: Boolean)

    private val main = Handler(Looper.getMainLooper())
    private val renderers = CopyOnWriteArraySet<EglRenderer>()

    /** Both belong to the main thread. */
    private val views = mutableSetOf<OwnPictureView>()
    private var source: Source? = null

    fun begin(source: Source) {
        main.post {
            this.source = source
            views.forEach { it.show(source) }
        }
    }

    /**
     * Returns when no view uses the camera's place in the graphics memory any more. False says that the main thread had no
     * time. The place must stay then, because a view that begins without it would crash the app.
     */
    fun end(): Boolean {
        val isDone = CountDownLatch(1)
        main.post {
            source = null
            views.forEach { it.show(null) }
            isDone.countDown()
        }
        return isDone.await(2, TimeUnit.SECONDS)
    }

    fun frame(frame: VideoFrame) {
        for (renderer in renderers) renderer.onFrame(frame)
    }

    fun add(view: OwnPictureView) {
        views += view
        view.show(source)
    }

    fun remove(view: OwnPictureView) {
        views -= view
        view.show(null)
    }

    fun add(renderer: EglRenderer) {
        renderers += renderer
    }

    fun remove(renderer: EglRenderer) {
        renderers -= renderer
    }
}

/**
 * Shows the picture of the camera while it's on, filling its place. The camera that looks at the person is shown as in a mirror,
 * and sent as it is. It's a texture, so that the page can round its corners.
 */
@SuppressLint("ViewConstructor") // Only [Calls.ownPicture] makes one, never a layout file.
internal class OwnPictureView(context: Context, private val pictures: OwnPicture) : TextureView(context), TextureView.SurfaceTextureListener {
    private var source: OwnPicture.Source? = null
    private var renderer: EglRenderer? = null

    init {
        isOpaque = false
        surfaceTextureListener = this
    }

    override fun onAttachedToWindow() {
        super.onAttachedToWindow()
        pictures.add(this)
    }

    override fun onDetachedFromWindow() {
        pictures.remove(this)
        super.onDetachedFromWindow()
    }

    fun show(source: OwnPicture.Source?) {
        if (source === this.source) return
        this.source = source
        stop()
        start()
    }

    private fun start() {
        val source = source ?: return
        val surface = surfaceTexture ?: return
        val renderer = EglRenderer("call-own-picture")
        renderer.init(source.graphics, EglBase.CONFIG_RGBA, GlRectDrawer())
        renderer.setMirror(source.isMirrored)
        if (height > 0) renderer.setLayoutAspectRatio(width.toFloat() / height)
        renderer.createEglSurface(surface)
        this.renderer = renderer
        pictures.add(renderer)
    }

    private fun stop() {
        val renderer = renderer ?: return
        this.renderer = null
        pictures.remove(renderer)
        renderer.release()
    }

    override fun onSurfaceTextureAvailable(surface: SurfaceTexture, width: Int, height: Int) {
        stop()
        start()
    }

    override fun onSurfaceTextureSizeChanged(surface: SurfaceTexture, width: Int, height: Int) {
        if (height > 0) renderer?.setLayoutAspectRatio(width.toFloat() / height)
    }

    override fun onSurfaceTextureDestroyed(surface: SurfaceTexture): Boolean {
        stop()
        return true
    }

    override fun onSurfaceTextureUpdated(surface: SurfaceTexture) = Unit
}

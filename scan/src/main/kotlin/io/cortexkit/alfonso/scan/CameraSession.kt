package io.cortexkit.alfonso.scan

import android.annotation.SuppressLint
import android.content.Context
import android.content.pm.PackageManager
import android.os.Handler
import android.os.Looper
import android.util.Log
import android.util.Size
import androidx.annotation.OptIn
import androidx.camera.camera2.Camera2Config
import androidx.camera.core.Camera
import androidx.camera.core.CameraSelector
import androidx.camera.core.CameraState
import androidx.camera.core.CameraXConfig
import androidx.camera.core.FocusMeteringAction
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.ImageProxy
import androidx.camera.core.Preview
import androidx.camera.core.resolutionselector.AspectRatioStrategy
import androidx.camera.core.resolutionselector.ResolutionSelector
import androidx.camera.core.resolutionselector.ResolutionStrategy
import androidx.camera.lifecycle.ExperimentalCameraProviderConfiguration
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.view.PreviewView
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.LifecycleRegistry
import java.util.concurrent.ExecutionException

/** Enough for each square of a large code, and a tenth of what the camera could give. */
private val PICTURE = Size(1280, 720)

/** The wait before the next try, in milliseconds, when the camera doesn't come back by itself. */
private const val NEXT_TRY = 2_000L

/**
 * The camera from one opening to its closing. It is a "lifecycle owner" of its own, because CameraX ties the camera
 * to one, and because the page can then be built with anything.
 *
 * [open], [close], [light], [focus] and all callbacks belong to the main thread. After [close] no callback comes.
 */
internal class CameraSession(
    private val application: Context,
    private val picture: PreviewView,
    private val onState: (ScannerState) -> Unit,
    private val onText: (String) -> Unit,
    private val onPicture: (SearchedPicture) -> Unit,
) : LifecycleOwner {
    private val life = LifecycleRegistry(this).apply { currentState = Lifecycle.State.RESUMED }
    override val lifecycle: Lifecycle get() = life

    private val main = Handler(Looper.getMainLooper())
    private var closed = false
    private var provider: ProcessCameraProvider? = null
    private var camera: Camera? = null

    fun open() {
        // Loading CameraX and asking it for the first time takes a while on a cheap phone, so it doesn't happen here.
        scanThread.execute {
            CameraX.configure(application)
            val coming = ProcessCameraProvider.getInstance(application)
            coming.addListener({
                if (closed) return@addListener
                try {
                    provider = coming.get()
                } catch (_: ExecutionException) {
                    // The camera service of the phone doesn't answer. CameraX has tried for some seconds already.
                    onState(ScannerState.NotFree)
                    main.postDelayed({ if (!closed) open() }, NEXT_TRY)
                    return@addListener
                }
                bind()
            }, main::post)
        }
    }

    /** Lets go of the camera. CameraX closes it within a second, and another app that wants it before gets it at once. */
    fun close() {
        closed = true
        life.currentState = Lifecycle.State.DESTROYED
        provider?.unbindAll()
    }

    fun light(on: Boolean) {
        camera?.cameraControl?.enableTorch(on)
    }

    /** Focuses on a point of the shown picture. After five seconds the camera focuses by itself again. */
    fun focus(x: Float, y: Float) {
        val point = picture.meteringPointFactory.createPoint(x, y)
        camera?.cameraControl?.startFocusAndMetering(FocusMeteringAction.Builder(point).build())
    }

    private fun bind() {
        val provider = provider ?: return
        val size = ResolutionSelector.Builder()
            .setAspectRatioStrategy(AspectRatioStrategy.RATIO_16_9_FALLBACK_AUTO_STRATEGY)
            .setResolutionStrategy(ResolutionStrategy(PICTURE, ResolutionStrategy.FALLBACK_RULE_CLOSEST_HIGHER_THEN_LOWER))
            .build()
        val shown = Preview.Builder().setResolutionSelector(size).build()
        val searched = ImageAnalysis.Builder()
            .setResolutionSelector(size)
            .setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST)
            .build()
        searched.setAnalyzer(scanThread, Search())
        val opened = try {
            provider.unbindAll()
            provider.bindToLifecycle(this, CameraX.cameraOf(application), shown, searched)
        } catch (_: IllegalArgumentException) {
            // The phone said that it has a camera, but none of them can be used.
            return onState(ScannerState.NoCamera)
        }
        camera = opened
        shown.surfaceProvider = picture.surfaceProvider
        opened.cameraInfo.cameraState.observe(this) { state ->
            onState(stateOf(state, opened.cameraInfo.hasFlashUnit()))
            // CameraX waits by itself for a camera that another app holds, but gives up after a worse error.
            if (state.error?.type == CameraState.ErrorType.CRITICAL) main.postDelayed({ if (!closed) bind() }, NEXT_TRY)
        }
    }

    /** Searches the pictures, one after the other, on the thread of the scanner. */
    private inner class Search : ImageAnalysis.Analyzer {
        private val reader = CodeReader()
        private val once = OnceEach()

        // The picture is given back only after the search. CameraX then hands over the newest one that came meanwhile.
        override fun analyze(image: ImageProxy) = image.use {
            val start = System.nanoTime()
            // The first of the three planes is the brightness, one byte for each point. The others are the colors.
            val brightness = image.planes[0]
            val text = reader.read(brightness.buffer, brightness.rowStride, image.width, image.height)
            val end = System.nanoTime()
            val new = text?.takeIf { once.isNew(it, end / 1_000_000) }
            val searched = SearchedPicture(image.width, image.height, (end - start) / 1_000_000)
            main.post {
                if (closed) return@post
                onPicture(searched)
                // onPicture may have stopped the scanner, and after that no text may come.
                if (new != null && !closed) onText(new)
            }
            Unit
        }
    }
}

/** What CameraX says about the camera, in the words of the page. */
internal fun stateOf(camera: CameraState, hasLight: Boolean): ScannerState {
    val error = camera.error?.code
    return when {
        error == CameraState.ERROR_CAMERA_DISABLED || error == CameraState.ERROR_CAMERA_REMOVED -> ScannerState.NoCamera
        error != null || camera.type == CameraState.Type.PENDING_OPEN -> ScannerState.NotFree
        camera.type == CameraState.Type.OPEN -> ScannerState.Looking(hasLight)
        else -> ScannerState.Opening
    }
}

/** The one instance of CameraX that a process has. */
private object CameraX {
    private var configured = false

    /** The camera on the back. A phone or tablet without one shows its codes to whatever camera it has. */
    @SuppressLint("UnsupportedChromeOsCameraSystemFeature") // Lint fears that a device without this one is given up. It isn't.
    fun cameraOf(context: Context): CameraSelector =
        if (context.packageManager.hasSystemFeature(PackageManager.FEATURE_CAMERA)) CameraSelector.DEFAULT_BACK_CAMERA
        else CameraSelector.Builder().build()

    /** Tells CameraX to look only at the camera that is used. Asking each one of a cheap phone takes noticeably longer. */
    @OptIn(ExperimentalCameraProviderConfiguration::class)
    @Synchronized
    fun configure(context: Context) {
        if (configured) return
        configured = true
        ProcessCameraProvider.configureInstance(
            CameraXConfig.Builder.fromConfig(Camera2Config.defaultConfig())
                .setAvailableCamerasLimiter(cameraOf(context))
                .setMinimumLoggingLevel(Log.WARN)
                .build(),
        )
    }
}

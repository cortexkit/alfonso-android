package io.cortexkit.alfonso.pairing

import android.Manifest
import android.app.Activity
import androidx.activity.compose.LocalActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.viewinterop.AndroidView
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import io.cortexkit.alfonso.bridge.join.Secret
import io.cortexkit.alfonso.scan.CameraPermission
import io.cortexkit.alfonso.scan.Scanner
import io.cortexkit.alfonso.scan.ScannerState
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.FullPage
import io.cortexkit.alfonso.ui.FullWords
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.Viewfinder
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R

/**
 * What can come out of the page with the camera.
 *
 * @property reads the text of a code, unchanged. The core decides whether it's one of ours.
 */
class Scanning(val reads: (Secret) -> Unit, val pastes: () -> Unit, val opensSettings: () -> Unit)

/** How the page with the camera looks. It's the same page while the camera is still opening. */
internal enum class CameraIs { Looking, NotFree, NotAllowed, None }

/** The page as it's drawn, without a camera of its own. */
@Composable
internal fun ScanPage(camera: CameraIs, scanning: Scanning, picture: @Composable () -> Unit) = FullPage(say(R.string.scan_title)) {
    val isThere = camera == CameraIs.Looking || camera == CameraIs.NotFree
    when (camera) {
        CameraIs.Looking -> Unit
        CameraIs.NotFree -> FullWords(say(R.string.scan_not_free))
        CameraIs.NotAllowed -> FullWords(say(R.string.scan_not_allowed))
        CameraIs.None -> FullWords(say(R.string.scan_no_camera))
    }
    if (isThere) Viewfinder(picture)
    Note(say(R.string.scan_text))
    if (camera == CameraIs.NotAllowed) MainButton(say(R.string.open_settings), scanning.opensSettings)
    MainButton(say(R.string.scan_paste), scanning.pastes, look = ButtonLook.Plain)
}

/**
 * The page with the real camera. It asks for the permission as soon as it's open: the page itself says what the camera is for, and stands
 * behind Android's question.
 */
@Composable
fun CodeCamera(scanning: Scanning) {
    val activity = LocalActivity.current ?: return
    var right by remember { mutableStateOf<CameraPermission?>(null) }
    val (state, setState) = remember { mutableStateOf<ScannerState>(ScannerState.Off) }
    var isDrawn by remember { mutableStateOf(false) }
    val reads by rememberUpdatedState(scanning.reads)
    val asks = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { CameraPermission.look(activity) { right = it } }

    LaunchedEffect(Unit) {
        // The camera's own view takes a cheap phone a moment to make, so the page is drawn first.
        withFrameNanos {}
        isDrawn = true
        CameraPermission.look(activity) {
            right = it
            if (it != CameraPermission.Given && it != CameraPermission.RefusedForGood) asks.launch(Manifest.permission.CAMERA)
        }
    }
    LooksAgain(activity) { right = it }

    val scanner = if (isDrawn) remember(activity) {
        Scanner(
            activity,
            object : Scanner.Listener {
                override fun onText(text: String) = reads(Secret(text))
                override fun onState(state: ScannerState) = setState(state)
            },
        )
    } else null
    if (scanner != null) DisposableEffect(scanner, right) {
        if (right == CameraPermission.Given) scanner.start()
        onDispose { scanner.stop() }
    }
    val camera = when {
        state == ScannerState.NoCamera -> CameraIs.None
        state == ScannerState.NotFree -> CameraIs.NotFree
        right == CameraPermission.Refused || right == CameraPermission.RefusedForGood -> CameraIs.NotAllowed
        else -> CameraIs.Looking
    }
    ScanPage(camera, scanning) { if (scanner != null) AndroidView({ scanner.view }) }
}

/** Somebody may have allowed it in Android's settings, and comes back. */
@Composable
private fun LooksAgain(activity: Activity, then: (CameraPermission) -> Unit) {
    val life = LocalLifecycleOwner.current.lifecycle
    DisposableEffect(life) {
        val watches = LifecycleEventObserver { _, event ->
            if (event == Lifecycle.Event.ON_RESUME) CameraPermission.look(activity) { if (it == CameraPermission.Given) then(it) }
        }
        life.addObserver(watches)
        onDispose { life.removeObserver(watches) }
    }
}

package io.cortexkit.alfonso.scan

import androidx.camera.core.CameraState
import org.junit.Assert.assertEquals
import org.junit.Test

class ScannerStateTest {
    private fun state(type: CameraState.Type, error: Int? = null) =
        stateOf(CameraState.create(type, error?.let(CameraState.StateError::create)), hasLight = true)

    @Test
    fun aCameraThatOpensIsLooking() {
        assertEquals(ScannerState.Opening, state(CameraState.Type.OPENING))
        assertEquals(ScannerState.Looking(hasLight = true), state(CameraState.Type.OPEN))
    }

    @Test
    fun aCameraThatAnotherAppHoldsIsNotFree() {
        assertEquals(ScannerState.NotFree, state(CameraState.Type.PENDING_OPEN))
        assertEquals(ScannerState.NotFree, state(CameraState.Type.CLOSING, CameraState.ERROR_CAMERA_IN_USE))
        assertEquals(ScannerState.NotFree, state(CameraState.Type.OPENING, CameraState.ERROR_MAX_CAMERAS_IN_USE))
        assertEquals(ScannerState.NotFree, state(CameraState.Type.CLOSED, CameraState.ERROR_CAMERA_FATAL_ERROR))
    }

    @Test
    fun aForbiddenCameraIsNoCamera() {
        assertEquals(ScannerState.NoCamera, state(CameraState.Type.CLOSED, CameraState.ERROR_CAMERA_DISABLED))
    }
}

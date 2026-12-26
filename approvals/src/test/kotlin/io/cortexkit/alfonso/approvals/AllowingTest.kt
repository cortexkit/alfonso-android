package io.cortexkit.alfonso.approvals

import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Before
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf

/** The app has the permission to hide the windows of others over its own in its manifest, and the app of these tests doesn't. */
abstract class AllowingTest : ScreenTest() {
    @Before
    fun mayHideOtherWindows() = shadowOf(RuntimeEnvironment.getApplication()).grantPermissions("android.permission.HIDE_OVERLAY_WINDOWS")
}

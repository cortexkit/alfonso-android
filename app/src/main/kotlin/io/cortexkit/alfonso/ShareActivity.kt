package io.cortexkit.alfonso

import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.view.View
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.exchange.OnShare
import io.cortexkit.alfonso.exchange.ShareScreen
import io.cortexkit.alfonso.exchange.ShareSheet
import io.cortexkit.alfonso.exchange.Stands
import io.cortexkit.alfonso.ui.AlfonsoOver
import io.cortexkit.alfonso.bridge.View as CoreView

/**
 * The window over another app that shares something. All that is seen of it is the sheet of `exchange/` ([ShareScreen]), and around that the other
 * app stays visible. This class only joins the sheet with the core and with what Android tells the window.
 */
class ShareActivity : ComponentActivity() {
    private lateinit var sheet: ShareSheet

    /** What is searched for now. The core has to hear it again when another page was shown in between. */
    private var query = ""

    /** With false the sheet goes down, and the window goes after it. */
    private var isOpen by mutableStateOf(true)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) window.setHideOverlayWindows(true)
        drawsBehindSystemBars()
        val app = application as AlfonsoApplication
        val before = savedInstanceState?.getLong(NUMBER)?.takeIf { it != 0L }
        query = savedInstanceState?.getString(QUERY).orEmpty()
        sheet = app.exchange.share(intent, before)
        val screens = app.screens
        setContent {
            val share by sheet.state.collectAsStateWithLifecycle()
            val page by app.core.pages.share.collectAsStateWithLifecycle()
            // Somebody has signed out meanwhile, and nothing of the account may stay on the screen, not even while the sheet goes down.
            if (share.stands == Stands.Over && isOpen) LaunchedEffect(Unit) { finish() }
            AlfonsoOver(screens.moments, screens.faces, isOpen, ::finish) { ShareScreen(share, page?.facts, ::does) }
        }
        // Before Android 12 nobody hides the windows of other apps, so a touch that came through one of them doesn't count.
        findViewById<View>(android.R.id.content).filterTouchesWhenObscured = true
    }

    private fun does(what: OnShare) {
        when (what) {
            is OnShare.Searches -> {
                query = what.text
                looks()
            }
            is OnShare.Sends -> sheet.send(what.note, what.to)
            OnShare.TriesAgain -> sheet.tryAgain()
            OnShare.OpensApp -> {
                startActivity(Intent(this, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
                isOpen = false
            }
            OnShare.Closes -> isOpen = false
        }
    }

    private fun looks() {
        (application as AlfonsoApplication).screens.open.lends(Kind.Show(CoreView.Share(query)))
    }

    override fun onStart() {
        super.onStart()
        looks()
    }

    override fun onStop() {
        super.onStop()
        // When only the phone was turned, this window is back at once.
        if (!isChangingConfigurations) (application as AlfonsoApplication).screens.open.takesBack()
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putLong(NUMBER, sheet.number)
        outState.putString(QUERY, query)
    }

    override fun onDestroy() {
        super.onDestroy()
        if (isFinishing) sheet.close()
    }

    private companion object {
        const val NUMBER = "number"
        const val QUERY = "query"
    }
}

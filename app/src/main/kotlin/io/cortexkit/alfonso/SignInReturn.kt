package io.cortexkit.alfonso

import android.app.Activity
import android.content.Intent
import android.os.Bundle

/**
 * The way back from a sign-in in the browser. It has no look: it gives the address to the core and opens the app. That works also when
 * Android has ended the app meanwhile.
 *
 * Any app can start it with anything in it. So nothing here believes the address.
 */
class SignInReturn : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        (application as AlfonsoApplication).androidPages.returned(intent.dataString)
        // There's only one main screen. Bringing it back also closes the browser, if that lies over it in our own task.
        startActivity(Intent(this, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        // Android wants a screen without a look to end here.
        finish()
    }
}

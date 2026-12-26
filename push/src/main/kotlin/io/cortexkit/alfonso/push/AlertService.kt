package io.cortexkit.alfonso.push

import android.annotation.SuppressLint
import android.content.Intent
import com.google.firebase.messaging.FirebaseMessagingService
import com.google.firebase.messaging.RemoteMessage
import io.cortexkit.alfonso.bridge.Came

/**
 * What Google's services call, mostly in a process that they have just started for it. They give a message ten seconds, on a thread that
 * takes one after the other. Nothing here waits for a network. The longest waits are for an old process that still has the file, twice two
 * seconds, and for Android's key store, another two.
 */
@SuppressLint("MissingFirebaseInstanceTokenRefresh") // It asks for `onNewToken`. The manifest chooses the newer way, which is `onRegistered`.
class AlertService : FirebaseMessagingService() {
    /**
     * Takes everything out of a message with which Firebase would show a notification by itself. Our services never send that, and its words
     * wouldn't be sealed.
     */
    override fun handleIntent(intent: Intent) {
        val extras = intent.extras
        extras?.keySet().orEmpty().filter { it.startsWith("gcm.n.") || it.startsWith("gcm.notification.") }.forEach(intent::removeExtra)
        super.handleIntent(intent)
    }

    override fun onMessageReceived(message: RemoteMessage) {
        PhoneAlerts.ofThisProcess?.arrived(Came.Message(message.data.toList()))
    }

    /** More than a hundred have waited for this phone, and Google has thrown all of them away. */
    override fun onDeletedMessages() {
        PhoneAlerts.ofThisProcess?.arrived(Came.Dropped)
    }

    /** Google finds this app here from now on. */
    override fun onRegistered(installationId: String) {
        PhoneAlerts.ofThisProcess?.isAt(installationId)
    }
}

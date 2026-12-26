package io.cortexkit.alfonso.push

import android.content.Context
import com.google.android.gms.common.ConnectionResult
import com.google.android.gms.common.GoogleApiAvailabilityLight
import com.google.firebase.FirebaseApp
import com.google.firebase.FirebaseOptions
import com.google.firebase.messaging.FirebaseMessaging

/**
 * What a build has to know of the app's Firebase project. The values come from a file outside of the repository, see app/build.gradle.kts.
 * Without them, an app has no alerts.
 */
class GoogleProject(val number: String, val id: String, val app: String, val key: String)

/** Google's way to this app. */
internal interface Google {
    /** Whether there's one at all. */
    fun isThere(): Boolean

    /** Asks Google where it finds this app. The answer comes to [AlertService.onRegistered], or not at all without a network. */
    fun register()
}

/**
 * Since this version, Google's services find an app by its Firebase Installation ID. CortexKit's service, which hands the alerts to Google,
 * takes no other kind of address.
 */
private const val OLDEST_SERVICES = 261_200_000

internal class Firebase(private val context: Context, private val project: GoogleProject?, private val note: (String) -> Unit) : Google {
    override fun isThere() = project != null &&
        GoogleApiAvailabilityLight.getInstance().isGooglePlayServicesAvailable(context, OLDEST_SERVICES) == ConnectionResult.SUCCESS

    override fun register() {
        val project = project ?: return
        // Only here. A message that wakes the process needs nothing of it.
        if (FirebaseApp.getApps(context).isEmpty()) {
            val options = FirebaseOptions.Builder()
                .setGcmSenderId(project.number).setProjectId(project.id).setApplicationId(project.app).setApiKey(project.key)
            FirebaseApp.initializeApp(context, options.build())
        }
        FirebaseMessaging.getInstance().register().addOnCompleteListener { done ->
            // The next return to the front tries again.
            done.exception?.let { note("Google gives no address: ${it.javaClass.name}") }
        }
    }
}

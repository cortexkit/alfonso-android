// Made by rust/phone-mirror from rust/phone-all/src/signins/links.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.connections.LinkedService
import io.cortexkit.alfonso.bridge.connections.LinkedStatus

/** The service rows and the one status line that can accompany them. */
data class LinkedServices(
    /** Connections named by the lists of the sign-in's computers. */
    val rows: List<LinkedService>,
    /** Whether an empty list really means there are no services. */
    val status: LinkedStatus,
)

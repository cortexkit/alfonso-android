// Made by rust/phone-mirror from rust/phone-all/src/faces.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId

/** How a Fonso looks. */
data class FaceOf(
    /** Who. */
    val fonso: FonsoId,
    /** Its picture. */
    val face: Face,
)

// Made by rust/phone-mirror from rust/phone-panel/src/models.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.panel

import io.cortexkit.alfonso.bridge.WhyEmpty

/** Why there's nothing to choose, with the program that the sentence about it names. */
data class Empty(
    /** Why. */
    val why: WhyEmpty,
    /** What people call the program that runs the Fonso. */
    val program: String,
)

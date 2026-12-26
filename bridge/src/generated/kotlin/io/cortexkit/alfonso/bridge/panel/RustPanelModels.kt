// Made by rust/phone-mirror from rust/phone-panel/src/models.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.panel

import io.cortexkit.alfonso.bridge.programs.ModelsWhy

/** Why there's nothing to choose, with the program that the sentence about it names. */
data class Empty(
    /** Why. */
    val why: ModelsWhy,
    /** What people call the program that runs the Fonso. */
    val program: String,
)

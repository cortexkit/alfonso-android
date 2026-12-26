// Made by rust/phone-mirror from rust/phone-all/src/models.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

/** What a model is called. */
data class NameOfModel(
    /** Who offers it and its word there, as `provider/model`. */
    val id: String,
    /** Its name. */
    val name: String,
)

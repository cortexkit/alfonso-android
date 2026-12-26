// Made by rust/phone-mirror from rust/phone-details/src/model.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.details

/** A model as a person reads it. */
data class ModelName(
    /** Who offers it, such as "Anthropic". `null` if the id doesn't say it. */
    val provider: String?,
    /** Its name, such as "Claude Opus 5.5" or "GPT-6.1 Sol". */
    val name: String,
)

// Made by rust/phone-mirror from rust/phone-makeup/src/draft/choice.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.makeup

/** What has to be chosen before it can be saved. */
data class Missing(
    /** At least so many. */
    val least: Long,
    /** What a single thing is called, for example "calendar". */
    val noun: String,
)

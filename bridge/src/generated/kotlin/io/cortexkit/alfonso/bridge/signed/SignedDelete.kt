// Made by rust/phone-mirror from alfonso-rules/crates/phone-signed/src/delete.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.signed

/** One saved version of a secret that all computers have. */
data class SyncedVersion(
    /** The id under which the computers pass it on: 32 hex digits. */
    val itemId: String,
    /** Its number, from 1 on. */
    val version: Long,
)

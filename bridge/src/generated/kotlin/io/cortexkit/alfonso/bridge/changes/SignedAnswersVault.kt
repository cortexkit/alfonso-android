// Made by rust/phone-mirror from alfonso-rules/crates/signed-answers/src/vault.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.changes

import io.cortexkit.alfonso.bridge.VaultCode

/** A request that a vault hasn't granted. */
data class NotGranted(
    /** The request. */
    val request: String,
    /** The vault's code for it. */
    val code: VaultCode,
)

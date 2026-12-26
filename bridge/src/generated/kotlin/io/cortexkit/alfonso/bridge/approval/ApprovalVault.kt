// Made by rust/phone-mirror from alfonso-rules/crates/phone-approval/src/vault.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approval

import io.cortexkit.alfonso.bridge.VaultCode

/** A request that the vault hasn't allowed. */
data class LeftOut(
    /** Its id. */
    val request: String,
    /** The vault's code. */
    val code: VaultCode,
)

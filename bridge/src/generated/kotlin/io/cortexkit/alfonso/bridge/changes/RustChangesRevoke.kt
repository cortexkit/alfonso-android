// Made by rust/phone-mirror from rust/phone-changes/src/revoke.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.changes

import io.cortexkit.alfonso.bridge.Json

/**
 * Ends a permission on one computer, as its page wants it.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Revoke(
    /** The parameters of the call: a JSON object. */
    val params: Json,
) {
    override fun toString() = "Revoke(..)"
}
